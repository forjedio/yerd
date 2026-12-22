<script lang="ts">
import { ref } from "vue";

/** Module scope so a remounted view still sees a running Update all and keeps tiles locked. */
const updatingAll = ref(false);
</script>

<script setup lang="ts">
import { computed, onUnmounted, watch } from "vue";
import { useI18n } from "vue-i18n";
import { ArrowUpCircle, CheckCircle2, Download, Folder, RefreshCw, Search, Trash2, Wrench, X } from "lucide-vue-next";

import PageHeader from "@/components/PageHeader.vue";
import AvailableToolCard from "@/components/tooling/AvailableToolCard.vue";
import InstalledToolTile from "@/components/tooling/InstalledToolTile.vue";
import ToolInstallLogDialog from "@/components/tooling/ToolInstallLogDialog.vue";
import Button from "@/components/ui/Button.vue";
import ConfirmDialog from "@/components/ui/ConfirmDialog.vue";
import EmptyState from "@/components/ui/EmptyState.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { SECTION_LABEL } from "@/components/ui/styles";
import { registerViewActions } from "@/lib/shortcuts/useViewActions";
import { useDaemon } from "@/composables/useDaemon";
import { useOperations } from "@/composables/useOperations";
import { invalidate, useResource } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import {
  checkToolUpdates,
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
  categoryLabel,
  commandList,
  inTab,
  installedNote,
  isSelfManaged,
  isToolTab,
  needsComposer,
  pinnedDefault,
  updatedVersion,
  statusText,
  tabCounts,
  toolSections,
  type ToolTab,
} from "@/lib/tooling";
import { humaniseAgo } from "@/lib/utils";

const { t } = useI18n();
const toast = useToast();
const { report, refresh: refreshDaemon } = useDaemon();
const operations = useOperations();

const { data, loading, error, refresh: reload, mutate } = useResource("tools", listTools);

watch(error, (e) => {
  if (e && !data.value) toast.error(t("tooling.view.loadFailed"), e.message);
});

const all = computed<ToolStatus[]>(() => data.value ?? []);

/** Not persisted: every visit opens on Installed. */
const tab = ref<ToolTab>("installed");
const query = ref("");
const counts = computed(() => tabCounts(all.value));
const sections = computed(() => toolSections(all.value, tab.value, query.value));
const tabOptions = computed(() => [
  { value: "installed", label: t("tooling.tabs.installed"), count: counts.value.installed },
  {
    value: "updates",
    label: t("tooling.tabs.updates"),
    count: counts.value.updates,
    countTone: "warning" as const,
  },
  { value: "available", label: t("tooling.tabs.available"), count: counts.value.available },
  { value: "all", label: t("tooling.tabs.all"), count: counts.value.all },
]);

function onTab(v: string): void {
  if (isToolTab(v)) tab.value = v;
}

function showAvailable(): void {
  tab.value = "available";
}

const checkedAt = computed(() => report.value?.tools_checked_at ?? null);
const checking = ref(false);

/** Poll every installed tool's upstream now; the reply replaces the shared list.
 *  An unmoved check time means no upstream was reached, so say so. */
async function checkUpdates(): Promise<void> {
  if (checking.value) return;
  checking.value = true;
  const before = checkedAt.value;
  try {
    const tools = await checkToolUpdates();
    mutate(tools);
    await refreshDaemon();
    if (checkedAt.value === before) toast.info(t("tooling.view.checkOffline"));
  } catch (e) {
    toast.error(t("tooling.view.checkFailed"), e instanceof Error ? e.message : String(e));
  } finally {
    checking.value = false;
  }
}

/** The 12-hour tick (or another client) moved the check time: re-list so the
 *  tiles match the sidebar badge. A manual check already wrote the fresh list. */
watch(checkedAt, () => {
  if (!checking.value) void reload({ force: true });
});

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

/**
 * Install (or, for an installed tool with a known update, update) `t` as a
 * streamed job tracked in the global operations registry. The poll runs to the
 * job's end even after the log closes or the view unmounts, so the toast and
 * the shared list refresh still happen. `openLog` opens the log dialog, which
 * an update does by default. Resolves false when another action holds the
 * lock and nothing started.
 */
async function install(tool: ToolStatus, update: boolean, openLog = update): Promise<boolean> {
  if (locked.value) return false;
  const id = tool.id;
  const opId = OP_PREFIX + id;
  const rustUpdate = update && isSelfManaged(tool);
  const rustBefore = rustUpdate ? updatedVersion(tool) : undefined;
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
  if (openLog) logOpen.value = true;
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
      if (fresh && rust && (pinnedDefault(fresh) || (rust === rustBefore && fresh.update_available))) {
        toast.success(t("tooling.view.updatedRustStable"), t("tooling.view.rustStillDefault", { version: rust }));
      } else if (rust && rust !== rustBefore) {
        toast.success(t("tooling.view.updatedRustTo", { version: rust }));
      } else {
        toast.success(t("tooling.view.updatedRustStable"));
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
  return true;
}

/** Tools Update all acts on, in tile order: an available update whose tile is not blocked on Composer. */
const updatable = computed(() =>
  toolSections(all.value, "updates", "")
    .flatMap((s) => s.tools)
    .filter((tool) => !needsComposer(tool, all.value)),
);

/**
 * Update every tool in `updatable` one at a time through `install`, which
 * refuses to start while another install runs. The list is taken at the click,
 * so a tool whose update is gone (or is now blocked) by its turn is skipped.
 * Only the first tool started opens the log.
 */
async function updateAll(): Promise<void> {
  if (locked.value || updatingAll.value) return;
  updatingAll.value = true;
  const ids = updatable.value.map((tool) => tool.id);
  let first = true;
  try {
    for (const id of ids) {
      const fresh = all.value.find((tool) => tool.id === id);
      if (!fresh || !inTab(fresh, "updates") || needsComposer(fresh, all.value)) continue;
      if (await install(fresh, true, first)) first = false;
    }
  } finally {
    updatingAll.value = false;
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

onUnmounted(registerViewActions({ refresh: () => void reload({ force: true }) }));
</script>

<template>
  <div class="flex h-full flex-col">
    <PageHeader :title="$t('nav.tooling')" docs="/guide/tooling">
      <template #actions>
        <Button size="sm" data-testid="tooling-install-open" @click="showAvailable">
          <Download class="!size-3.5" /> {{ $t("tooling.view.installTooling") }}
        </Button>
      </template>
    </PageHeader>

    <div class="flex-1 overflow-y-auto p-6">
      <div class="mb-5 flex flex-wrap items-center gap-2" data-testid="tooling-toolbar">
        <SegmentedControl
          :model-value="tab"
          :options="tabOptions"
          variant="plain"
          size="md"
          :aria-label="$t('tooling.tabs.label')"
          @update:model-value="onTab"
        />
        <div
          class="flex h-8 w-48 shrink-0 items-center gap-1.5 rounded-md border bg-background px-2.5 focus-within:border-brand/60"
          data-testid="tooling-filter"
        >
          <Search class="size-3.5 shrink-0 text-faint" aria-hidden="true" />
          <input
            v-model="query"
            type="text"
            :placeholder="$t('tooling.filter.placeholder')"
            :aria-label="$t('tooling.filter.label')"
            spellcheck="false"
            class="min-w-0 flex-1 bg-transparent text-[13px] outline-none placeholder:text-faint"
            @keydown.esc="query = ''"
          />
          <button
            v-if="query"
            type="button"
            class="shrink-0 text-faint hover:text-foreground"
            :aria-label="$t('tooling.filter.clear')"
            @click="query = ''"
          >
            <X class="size-3.5" />
          </button>
        </div>
        <div class="ml-auto flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            :disabled="checking"
            data-testid="tooling-check-updates"
            @click="checkUpdates"
          >
            <Spinner v-if="checking" class="size-3.5" />
            <RefreshCw v-else class="!size-3.5" />
            {{ $t("tooling.view.checkUpdates") }}
          </Button>
          <Button
            v-if="updatable.length"
            variant="outline"
            size="sm"
            class="border-warning/50 text-warning hover:text-warning"
            :disabled="locked || updatingAll"
            data-testid="tooling-update-all"
            @click="updateAll"
          >
            <Spinner v-if="updatingAll" class="size-3.5" />
            <ArrowUpCircle v-else class="!size-3.5" />
            {{ $t("tooling.view.updateAll") }}
          </Button>
        </div>
      </div>

      <div v-if="loading" class="flex justify-center py-12">
        <Spinner class="size-6" />
      </div>

      <template v-else-if="counts[tab] === 0">
        <EmptyState
          v-if="tab === 'updates'"
          :icon="CheckCircle2"
          :title="$t('tooling.view.upToDateTitle')"
          :description="$t('tooling.view.updatesInterval')"
          data-testid="tooling-empty-updates"
        >
          <div class="flex flex-col items-center gap-3">
            <p
              v-if="checkedAt"
              class="-mt-2 text-sm text-muted-foreground"
              data-testid="tooling-updates-last-checked"
            >
              {{ $t("updates.lastChecked", { ago: humaniseAgo(checkedAt) }) }}
            </p>
            <Button variant="outline" size="sm" :disabled="checking" @click="checkUpdates">
              <Spinner v-if="checking" class="size-3.5" />
              <RefreshCw v-else class="!size-3.5" />
              {{ $t("tooling.view.checkUpdates") }}
            </Button>
          </div>
        </EmptyState>
        <EmptyState
          v-else-if="tab === 'available'"
          :icon="CheckCircle2"
          :title="$t('tooling.view.allInstalledTitle')"
          :description="$t('tooling.view.allInstalledDescription')"
          data-testid="tooling-empty-available"
        />
        <EmptyState
          v-else
          :icon="Wrench"
          :title="$t('tooling.view.emptyTitle')"
          :description="$t('tooling.view.emptyDescription')"
          data-testid="tooling-empty-installed"
        >
          <Button size="sm" @click="showAvailable">
            <Download class="!size-3.5" /> {{ $t("tooling.view.installTooling") }}
          </Button>
        </EmptyState>
      </template>

      <EmptyState
        v-else-if="!sections.length"
        :icon="Search"
        :title="$t('tooling.view.noMatch', { query: query.trim() })"
        data-testid="tooling-no-match"
      >
        <Button variant="ghost" size="sm" @click="query = ''">{{ $t("tooling.filter.clear") }}</Button>
      </EmptyState>

      <div v-else class="flex flex-col gap-6">
        <section
          v-for="s in sections"
          :key="s.category"
          :data-testid="`tooling-section-${s.category}`"
        >
          <h2 :class="[SECTION_LABEL, 'mb-2.5 flex gap-2']">
            <span>{{ categoryLabel(s.category) }}</span>
            <span class="text-faint" :data-testid="`tooling-section-count-${s.category}`">{{ s.tools.length }}</span>
          </h2>
          <div class="grid grid-cols-[repeat(auto-fill,minmax(250px,1fr))] items-stretch gap-3">
            <template v-for="t in s.tools" :key="t.id">
              <InstalledToolTile
                v-if="t.installed"
                :tool="t"
                :locked="locked || updatingAll"
                :blocked="needsComposer(t, all)"
                :updating="installingIds.includes(t.id)"
                :uninstalling="busy === `uninstall:${t.id}`"
                @update="install(t, true)"
                @uninstall="openUninstall(t)"
                @changed="reload({ force: true })"
              />
              <AvailableToolCard
                v-else
                :tool="t"
                :state="cardState(t.id)"
                :blocked="needsComposer(t, all)"
                :locked="locked || updatingAll"
                :detail="detailFor(t.id)"
                :error="failures[t.id]"
                @install="install(t, false)"
                @install-composer="installComposer"
                @show-log="showLog(t.id)"
                @reveal="reveal"
              />
            </template>
          </div>
        </section>
      </div>

      <p v-if="!loading" class="mt-6 flex items-center gap-2 text-xs text-faint">
        <Folder class="size-3.5 shrink-0" aria-hidden="true" />
        {{ $t("tooling.view.footnote") }}
      </p>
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
