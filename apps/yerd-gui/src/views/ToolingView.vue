<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { CheckCircle2, Folder, RefreshCw, Trash2, Wrench } from "lucide-vue-next";

import PageHeader from "@/components/PageHeader.vue";
import AvailableToolCard from "@/components/tooling/AvailableToolCard.vue";
import ToolInstallLogDialog from "@/components/tooling/ToolInstallLogDialog.vue";
import WebToolDomain from "@/components/tooling/WebToolDomain.vue";
import Button from "@/components/ui/Button.vue";
import ConfirmDialog from "@/components/ui/ConfirmDialog.vue";
import EmptyState from "@/components/ui/EmptyState.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { SECTION_LABEL } from "@/components/ui/styles";
import { registerViewActions } from "@/lib/shortcuts/useViewActions";
import { useDaemon } from "@/composables/useDaemon";
import { useOperations } from "@/composables/useOperations";
import { invalidate, useResource } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import {
  installToolStreamed,
  IpcError,
  listTools,
  openPath,
  pollJobToEnd,
  uninstallTool,
} from "@/ipc/client";
import type { ToolStatus } from "@/ipc/types";
import { toastOnError } from "@/lib/toastActions";
import {
  commandList,
  componentLabel,
  installedNote,
  isSelfManaged,
  needsComposer,
  updatedVersion,
  splitTools,
  statusText,
  toolDescription,
} from "@/lib/tooling";
import { CHIP_TONE } from "@/lib/utils";

const { t } = useI18n();
const toast = useToast();
const { refresh: refreshDaemon } = useDaemon();
const operations = useOperations();

const { data, loading, error, refresh: reload } = useResource("tools", listTools);

watch(error, (e) => {
  if (e && !data.value) toast.error(t("tooling.view.loadFailed"), e.message);
});

const all = computed<ToolStatus[]>(() => data.value ?? []);
const split = computed(() => splitTools(all.value));

const OP_PREFIX = "tool-install:";

const installingIds = computed(() =>
  operations.active.value
    .filter((o) => o.id.startsWith(OP_PREFIX))
    .map((o) => o.id.slice(OP_PREFIX.length)),
);

/** `uninstall:<id>` while an uninstall is in flight. */
const busy = ref<string | null>(null);

/** Every mutating action waits for a running install and for an uninstall. */
const locked = computed(() => installingIds.value.length > 0 || busy.value !== null);

const logs = ref<Record<string, string[]>>({});
const failures = ref<Record<string, string>>({});
const titles = ref<Record<string, string>>({});

const logOpen = ref(false);
const logToolId = ref<string | null>(null);

const logTool = computed(() => all.value.find((tool) => tool.id === logToolId.value));

const logPhase = computed<"running" | "done" | "error">(() => {
  const id = logToolId.value;
  if (id && installingIds.value.includes(id)) return "running";
  if (id && failures.value[id] !== undefined) return "error";
  return "done";
});

const logTitle = computed(() => {
  const id = logToolId.value;
  if (!id) return "";
  return titles.value[id] ?? t("tooling.card.installingName", { name: logTool.value?.display_name ?? id });
});

const logLines = computed<string[]>(() => {
  const id = logToolId.value;
  if (!id) return [];
  const lines = logs.value[id] ?? [];
  if (lines.length) return lines;
  const detail = operations.get(OP_PREFIX + id)?.detail;
  return detail ? [detail] : [];
});

/** The latest streamed line for a card, falling back to the operation's detail after a remount. */
function detailFor(id: string): string | undefined {
  const lines = logs.value[id] ?? [];
  return lines[lines.length - 1] ?? operations.get(OP_PREFIX + id)?.detail;
}

function cardState(id: string): "idle" | "installing" | "failed" {
  if (installingIds.value.includes(id)) return "installing";
  if (failures.value[id] !== undefined) return "failed";
  return "idle";
}

function updateTitle(tool: ToolStatus): string {
  if (needsComposer(tool, all.value)) return t("tooling.view.composerRequired");
  if (tool.update_available) return t("tooling.view.updateTo", { version: tool.update_available });
  return isSelfManaged(tool) ? t("tooling.view.updateRust") : t("tooling.view.upToDate");
}

/**
 * Install (or, for an installed tool with a known update, update) `t` as a
 * streamed job tracked in the global operations registry. The poll runs to the
 * job's end even after the log closes or the view unmounts, so the toast and
 * the shared list refresh still happen.
 */
async function install(tool: ToolStatus, update: boolean): Promise<void> {
  if (locked.value) return;
  const id = tool.id;
  const opId = OP_PREFIX + id;
  const rustUpdate = update && isSelfManaged(tool);
  const label = rustUpdate
    ? t("tooling.view.updatingRust")
    : update
      ? t("tooling.view.updatingName", { name: tool.display_name })
      : t("tooling.card.installingName", { name: tool.display_name });
  operations.begin({ id: opId, kind: "tool-install", label });
  failures.value = Object.fromEntries(
    Object.entries(failures.value).filter(([k]) => k !== id),
  );
  logs.value = { ...logs.value, [id]: [] };
  titles.value = { ...titles.value, [id]: label };
  logToolId.value = id;
  if (update) logOpen.value = true;
  try {
    const jobId = await installToolStreamed(id);
    const final = await pollJobToEnd(
      jobId,
      (lines) => {
        logs.value = { ...logs.value, [id]: [...(logs.value[id] ?? []), ...lines] };
        const latest = lines
          .map(statusText)
          .filter((l): l is string => l !== null)
          .pop();
        if (latest) operations.update(opId, { detail: latest });
      },
      undefined,
      500,
      5,
    );
    if (final.state !== "succeeded") {
      throw new IpcError(final.error || `install ${final.state}`);
    }
    await reload({ force: true });
    const fresh = all.value.find((x) => x.id === id);
    if (rustUpdate) {
      const rust = fresh ? updatedVersion(fresh) : undefined;
      if (rust && fresh?.update_available) {
        toast.success(t("tooling.view.updatedRustStable"), t("tooling.view.rustStillDefault", { version: rust }));
      } else {
        toast.success(rust ? t("tooling.view.updatedRustTo", { version: rust }) : t("tooling.view.updatedRust"));
      }
    } else {
      const version = fresh?.version;
      const name = version ? `${tool.display_name} ${version}` : tool.display_name;
      toast.success(
        update ? t("tooling.view.updated", { name }) : t("tooling.view.installed", { name }),
        installedNote(tool),
      );
    }
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    failures.value = { ...failures.value, [id]: message };
    toast.error(
      rustUpdate ? t("tooling.view.updateRustFailed") : t("tooling.view.installFailed", { name: tool.display_name }),
      message,
    );
  } finally {
    operations.end(opId);
    await Promise.all([reload({ force: true }), refreshDaemon(), refreshShare(id)]);
  }
}

/** Share keeps cloudflared's status in its own cache and only re-polls while
 *  tunnels exist, so a cloudflared install that finishes after the user went
 *  back to Share refreshes it here. */
function refreshShare(id: string): Promise<void> {
  return id === "cloudflared" ? invalidate("share-page") : Promise.resolve();
}

function installComposer(): void {
  const composer = all.value.find((tool) => tool.id === "composer");
  if (composer) void install(composer, false);
}

function showLog(id: string): void {
  logToolId.value = id;
  logOpen.value = true;
}

async function reveal(path: string): Promise<void> {
  await toastOnError(t("tooling.view.revealFailed", { path }), () => openPath(path));
}

const uninstallOpen = ref(false);
const uninstallTarget = ref<ToolStatus | null>(null);

function openUninstall(tool: ToolStatus): void {
  if (locked.value) return;
  uninstallTarget.value = tool;
  uninstallOpen.value = true;
}

async function confirmUninstall(): Promise<void> {
  const tool = uninstallTarget.value;
  if (!tool || locked.value) return;
  busy.value = `uninstall:${tool.id}`;
  try {
    await uninstallTool(tool.id);
    failures.value = Object.fromEntries(
      Object.entries(failures.value).filter(([k]) => k !== tool.id),
    );
    toast.success(
      t("tooling.view.removed", { name: tool.display_name }),
      tool.binaries.length ? t("tooling.view.commandsOffPath") : t("tooling.view.removedFromData"),
    );
    await Promise.all([reload({ force: true }), refreshDaemon()]);
  } catch (e) {
    toast.error(t("tooling.view.uninstallFailed", { name: tool.display_name }), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

const CHIP = "inline-flex h-5 shrink-0 items-center gap-1.5 rounded px-1.5 font-mono text-[11px] font-medium";
const UPDATE_CHIP =
  "inline-flex h-5 shrink-0 items-center rounded border border-warning/40 bg-warning/15 px-1.5 font-mono text-[11px] font-medium text-warning";
const CMD =
  "inline-flex h-[18px] items-center rounded bg-background px-1.5 font-mono text-[11px] text-muted-foreground";

onUnmounted(registerViewActions({ refresh: () => void reload({ force: true }) }));
</script>

<template>
  <div class="flex h-full flex-col">
    <PageHeader :title="$t('nav.tooling')" docs="/guide/tooling" />

    <div class="flex-1 overflow-y-auto p-6">
      <div v-if="loading" class="flex justify-center py-12">
        <Spinner class="size-6" />
      </div>

      <div
        v-else
        class="grid gap-7 xl:grid-cols-[minmax(0,1fr)_286px] xl:items-start xl:gap-5"
      >
        <section data-testid="tooling-installed">
          <h2 :class="[SECTION_LABEL, 'mb-3 flex gap-2']">
            <span>{{ $t("tooling.view.installedHeading") }}</span>
            <span data-testid="tooling-installed-count">{{ split.installed.length }}</span>
          </h2>

          <div
            v-if="split.installed.length"
            class="divide-y overflow-hidden rounded-[10px] border bg-card"
          >
            <div
              v-for="t in split.installed"
              :key="t.id"
              class="flex min-h-[88px] items-center gap-5 px-5 py-3"
              :data-testid="`tool-row-${t.id}`"
            >
              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-2">
                  <span class="text-sm font-semibold">{{ t.display_name }}</span>
                  <span :class="[CHIP, CHIP_TONE.success]">
                    <span class="size-1.5 rounded-full bg-success" aria-hidden="true" />
                    {{ t.version ?? $t("tooling.view.installedChip") }}
                  </span>
                  <span
                    v-if="t.update_available"
                    :class="UPDATE_CHIP"
                    :title="$t('tooling.view.versionAvailable', { version: t.update_available })"
                    :data-testid="`tool-update-${t.id}`"
                  >
                    ↑ {{ t.update_available }}
                  </span>
                  <span
                    v-for="c in t.components ?? []"
                    :key="c.name"
                    :class="[CHIP, CHIP_TONE.neutral]"
                    :data-testid="`tool-component-${t.id}-${c.name}`"
                  >
                    {{ componentLabel(c) }}
                  </span>
                </div>
                <p class="mt-1.5 text-xs text-muted-foreground">{{ toolDescription(t.id) }}</p>
                <div v-if="t.binaries.length" class="mt-1.5 flex flex-wrap gap-1.5">
                  <code v-for="b in t.binaries" :key="b" :class="CMD">{{ b }}</code>
                </div>
                <WebToolDomain v-if="t.web_tool" :tool="t" :locked="locked" @changed="reload({ force: true })" />
              </div>
              <div class="flex shrink-0 items-center gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  :disabled="locked || needsComposer(t, all) || (!t.update_available && !isSelfManaged(t))"
                  :title="updateTitle(t)"
                  @click="install(t, true)"
                >
                  <Spinner v-if="installingIds.includes(t.id)" class="size-4" />
                  <RefreshCw v-else /> {{ $t("common.update") }}
                </Button>
                <Button
                  v-if="!isSelfManaged(t)"
                  variant="outline"
                  size="icon"
                  class="size-8"
                  :disabled="locked"
                  :aria-label="$t('tooling.view.uninstallName', { name: t.display_name })"
                  :title="$t('common.uninstall')"
                  @click="openUninstall(t)"
                >
                  <Spinner v-if="busy === `uninstall:${t.id}`" class="size-4" />
                  <Trash2 v-else class="!size-3.5" />
                </Button>
              </div>
            </div>
          </div>

          <EmptyState
            v-else
            :icon="Wrench"
            :title="$t('tooling.view.emptyTitle')"
            :description="$t('tooling.view.emptyDescription')"
          />

          <p class="mt-3 flex items-center gap-2 text-xs text-faint">
            <Folder class="size-3.5 shrink-0" aria-hidden="true" />
            {{ $t("tooling.view.footnote") }}
          </p>
        </section>

        <section data-testid="tooling-available">
          <h2 :class="[SECTION_LABEL, 'mb-3 flex gap-2']">
            <span>{{ $t("tooling.view.available") }}</span>
            <span data-testid="tooling-available-count">{{ split.available.length }}</span>
          </h2>

          <div
            v-if="split.available.length"
            class="grid gap-3 md:grid-cols-2 md:items-start xl:grid-cols-1"
          >
            <AvailableToolCard
              v-for="t in split.available"
              :key="t.id"
              :tool="t"
              :state="cardState(t.id)"
              :blocked="needsComposer(t, all)"
              :locked="locked"
              :detail="detailFor(t.id)"
              :error="failures[t.id]"
              @install="install(t, false)"
              @install-composer="installComposer"
              @show-log="showLog(t.id)"
              @reveal="reveal"
            />
          </div>

          <EmptyState
            v-else
            :icon="CheckCircle2"
            :title="$t('tooling.view.allInstalledTitle')"
            :description="$t('tooling.view.allInstalledDescription')"
          />
        </section>
      </div>
    </div>

    <ToolInstallLogDialog
      v-model:open="logOpen"
      :title="logTitle"
      :phase="logPhase"
      :lines="logLines"
    />

    <ConfirmDialog
      v-model:open="uninstallOpen"
      :title="$t('tooling.view.uninstallTitle', { name: uninstallTarget?.display_name ?? $t('tooling.view.tool') })"
      :confirm-label="$t('common.uninstall')"
      tone="danger"
      :icon="Trash2"
      @confirm="confirmUninstall"
    >
      <i18n-t
        v-if="uninstallTarget?.binaries.length"
        scope="global"
        keypath="tooling.view.leavesPath"
        tag="span"
        :plural="uninstallTarget?.binaries.length ?? 0"
        data-testid="tool-uninstall-body"
      >
        <template #commands>
          <code class="font-mono text-foreground">{{ commandList(uninstallTarget?.binaries ?? []) }}</code>
        </template>
      </i18n-t>
      <span v-else data-testid="tool-uninstall-body">
        {{ $t("tooling.view.removesFromData", { name: uninstallTarget?.display_name ?? $t("tooling.view.tool") }) }}
      </span>
    </ConfirmDialog>
  </div>
</template>
