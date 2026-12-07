<script setup lang="ts">
import { FileText, Pencil, Play, Plus, RotateCw, Settings2, Square, Trash2 } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import StatusPill from "@/components/StatusPill.vue";
import ProcessDialog from "@/components/sites/ProcessDialog.vue";
import ProcessLogsDialog from "@/components/sites/ProcessLogsDialog.vue";
import ProcessSettingsDialog from "@/components/sites/ProcessSettingsDialog.vue";
import Button from "@/components/ui/Button.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { CARD, SECTION_LABEL } from "@/components/ui/styles";
import { usePoll } from "@/composables/usePoll";
import { useToast } from "@/composables/useToast";
import {
  addSiteProcess,
  IpcError,
  listSiteProcesses,
  removeSiteProcess,
  restartSiteProcess,
  setSiteProcessSettings,
  startSiteProcesses,
  stopSiteProcesses,
  updateSiteProcess,
  type SiteProcessSettingsPatch,
} from "@/ipc/client";
import type { ProcessMode, SiteProcessSpec, SiteProcessStatus } from "@/ipc/types";
import {
  isLive,
  kindLabel,
  modeLabel,
  phaseDisplay,
  readinessLabel,
  stateDisplay,
} from "@/lib/siteProcesses";

/**
 * The PROCESSES card of the site inspector: the site's processes with their
 * live state (polled every 4s while mounted), Start all and Stop all for the
 * whole site, and Restart, Logs, Edit and Remove per process. On request
 * processes start and stop together, so only `always` and `manual` rows get
 * their own Start or Stop; Restart replaces one running daemon on its own,
 * for a worker such as Horizon that must reload changed code. The idle timeout and "wake from shares and LAN" overrides
 * live in a settings dialog opened from the header. A start waits for the
 * processes to become ready (up to two minutes) and a stop for them to exit,
 * so each action keeps its own pending key and a slow start never blocks Stop.
 */
const props = defineProps<{
  /** The site; entries are matched by name, as the daemon keys them. */
  site: { name: string };
}>();

const emit = defineEmits<{
  /** A process definition was added, edited or removed. */
  processesChanged: [];
}>();

const { t } = useI18n();
const toast = useToast();
const poll = usePoll(listSiteProcesses);

const entry = computed(() => poll.data.value?.find((e) => e.site === props.site.name) ?? null);
const processes = computed<SiteProcessStatus[]>(() => entry.value?.processes ?? []);
const phase = computed(() => (entry.value ? phaseDisplay(entry.value.phase) : null));

/** Keys of the IPC actions in flight, each scoped to its site (see `scoped`):
 *  `start:*`, `stop:<name>`, `restart:<name>`, `remove:<name>`, `save`,
 *  `settings`. An action
 *  still running for one site never disables the buttons of another. */
const pending = ref<string[]>([]);

function scoped(site: string, key: string): string {
  return `${site}|${key}`;
}

const dialogOpen = ref(false);
const editing = ref<SiteProcessSpec | null>(null);
const logsOpen = ref(false);
const logsFor = ref<string | null>(null);
const settingsOpen = ref(false);
/** Bumped each time a dialog opens, so a save that finishes after the user
 *  has moved on (another site, another dialog) does not close the new one. */
let dialogGen = 0;
let settingsGen = 0;

watch(
  () => props.site.name,
  () => {
    dialogOpen.value = false;
    editing.value = null;
    logsOpen.value = false;
    settingsOpen.value = false;
    void poll.refresh();
  },
);

/** Whether any of `keys` is in flight for the site shown now. */
function isPending(...keys: string[]): boolean {
  return keys.some((k) => pending.value.includes(scoped(props.site.name, k)));
}

/** Run one IPC action for `site` under `key`, toasting the outcome and
 *  refetching either way. Returns whether it succeeded. */
async function run(
  site: string,
  key: string,
  fn: () => Promise<void>,
  ok: string,
  failTitle: string,
): Promise<boolean> {
  const id = scoped(site, key);
  if (pending.value.includes(id)) return false;
  pending.value = [...pending.value, id];
  try {
    await fn();
    toast.success(ok);
    return true;
  } catch (e) {
    toast.error(failTitle, (e as IpcError).message);
    return false;
  } finally {
    pending.value = pending.value.filter((k) => k !== id);
    void poll.refresh();
  }
}

function startAll(): void {
  const site = props.site.name;
  void run(site, "start:*", () => startSiteProcesses(site), t("sites.processes.toast.startedAll", { site }), t("sites.processes.toast.startAllFailed"));
}

function stopAll(): void {
  const site = props.site.name;
  void run(site, "stop:*", () => stopSiteProcesses(site), t("sites.processes.toast.stoppedAll", { site }), t("sites.processes.toast.stopAllFailed"));
}

function start(name: string): void {
  const site = props.site.name;
  void run(site, `start:${name}`, () => startSiteProcesses(site, name), t("sites.processes.toast.started", { name }), t("sites.processes.toast.startFailed", { name }));
}

function stop(name: string): void {
  const site = props.site.name;
  void run(site, `stop:${name}`, () => stopSiteProcesses(site, name), t("sites.processes.toast.stopped", { name }), t("sites.processes.toast.stopFailed", { name }));
}

function restart(name: string): void {
  const site = props.site.name;
  void run(site, `restart:${name}`, () => restartSiteProcess(site, name), t("sites.processes.toast.restarted", { name }), t("sites.processes.toast.restartFailed", { name }));
}

async function remove(name: string): Promise<void> {
  const site = props.site.name;
  const done = await run(site, `remove:${name}`, () => removeSiteProcess(site, name), t("sites.processes.toast.removed", { name }), t("sites.processes.toast.removeFailed"));
  if (done) emit("processesChanged");
}

function rowBusy(name: string): boolean {
  return isPending(`start:${name}`, `stop:${name}`, `restart:${name}`, `remove:${name}`);
}

function openAdd(): void {
  editing.value = null;
  dialogGen += 1;
  dialogOpen.value = true;
}

function openEdit(p: SiteProcessStatus): void {
  editing.value = p.spec;
  dialogGen += 1;
  dialogOpen.value = true;
}

function openSettings(): void {
  settingsGen += 1;
  settingsOpen.value = true;
}

function openLogs(name: string): void {
  logsFor.value = name;
  logsOpen.value = true;
}

async function submit(spec: SiteProcessSpec): Promise<void> {
  const site = props.site.name;
  const old = editing.value;
  const gen = dialogGen;
  const done = await run(
    site,
    "save",
    () => (old ? updateSiteProcess(site, old.name, spec) : addSiteProcess(site, spec)),
    old ? t("sites.processes.toast.updated", { name: spec.name }) : t("sites.processes.toast.added", { name: spec.name }),
    t("sites.processes.toast.saveFailed"),
  );
  if (done) emit("processesChanged");
  if (done && gen === dialogGen) dialogOpen.value = false;
}

async function saveSettings(patch: SiteProcessSettingsPatch): Promise<void> {
  const site = props.site.name;
  const gen = settingsGen;
  const done = await run(
    site,
    "settings",
    () => setSiteProcessSettings(site, patch),
    t("sites.processes.toast.settingsSaved", { site }),
    t("sites.processes.toast.settingsFailed"),
  );
  if (done && gen === settingsGen) settingsOpen.value = false;
}

/** `always` and `manual` processes start and stop on their own; `on_request`
 *  ones only as a set, through Start all and Stop all. */
function individuallyControlled(mode: ProcessMode): boolean {
  return mode !== "on_request";
}

/** The global stop grace, read off any process that does not override it. */
const defaultStopGrace = computed(
  () => processes.value.find((p) => p.spec.stop_grace_secs === undefined)?.stop_grace_secs,
);

defineExpose({ refresh: poll.refresh });

</script>

<template>
  <section>
    <div class="mb-2 flex items-center gap-3 px-1">
      <h3 :class="SECTION_LABEL">{{ $t("sites.processes.title") }}</h3>
      <StatusPill
        v-if="phase && processes.length"
        :tone="phase.tone"
        :label="phase.label"
        data-testid="processes-phase"
      />
      <div v-if="processes.length" class="ml-auto flex items-center gap-3">
        <button
          type="button"
          class="flex items-center gap-1 text-[11px] font-medium text-faint transition-colors hover:text-foreground disabled:opacity-50"
          :disabled="isPending('settings')"
          data-testid="processes-settings"
          @click="openSettings"
        >
          <Settings2 class="size-3" aria-hidden="true" /> {{ $t("sites.processes.settings") }}
        </button>
        <button
          type="button"
          class="flex items-center gap-1 text-[11px] font-medium text-faint transition-colors hover:text-foreground disabled:opacity-50"
          :disabled="isPending('start:*', 'stop:*')"
          data-testid="processes-start-all"
          @click="startAll"
        >
          <Spinner v-if="isPending('start:*')" class="size-3" />
          <Play v-else class="size-3" aria-hidden="true" />
          {{ isPending("start:*") ? $t("sites.processes.starting") : $t("sites.processes.startAll") }}
        </button>
        <button
          type="button"
          class="flex items-center gap-1 text-[11px] font-medium text-faint transition-colors hover:text-foreground disabled:opacity-50"
          :disabled="isPending('stop:*')"
          data-testid="processes-stop-all"
          @click="stopAll"
        >
          <Spinner v-if="isPending('stop:*')" class="size-3" />
          <Square v-else class="size-3" aria-hidden="true" />
          {{ isPending("stop:*") ? $t("sites.processes.stopping") : $t("sites.processes.stopAll") }}
        </button>
      </div>
    </div>
    <div :class="['divide-y overflow-hidden', CARD]" data-testid="processes-card">
      <div v-if="poll.data.value === null && poll.loading.value" class="flex h-11 items-center justify-center">
        <Spinner class="size-4" />
      </div>
      <p
        v-if="entry?.phase === 'failed' && entry.last_error"
        class="truncate px-4 py-2.5 text-[12.5px] text-destructive"
        :title="entry.last_error"
        data-testid="processes-site-error"
      >
        {{ entry.last_error }}
      </p>
      <div
        v-for="p in processes"
        :key="p.spec.name"
        class="group flex items-center gap-3 px-4 py-2.5"
        data-testid="process-row"
      >
        <div class="min-w-0 flex-1">
          <div class="flex min-w-0 items-center gap-2">
            <span class="shrink-0 font-mono text-[13px]">{{ p.spec.name }}</span>
            <span class="shrink-0 rounded bg-muted px-1.5 text-[10.5px] text-muted-foreground">
              {{ kindLabel(p.spec.kind) }}
            </span>
            <span class="shrink-0 rounded bg-muted px-1.5 text-[10.5px] text-muted-foreground">
              {{ modeLabel(p.spec.mode) }}
            </span>
            <StatusPill
              :tone="stateDisplay(p.state).tone"
              :label="
                p.state === 'exited' && p.exit_code !== undefined
                  ? `${stateDisplay(p.state).label} ${p.exit_code}`
                  : stateDisplay(p.state).label
              "
              class="shrink-0"
            />
            <span v-if="p.pid !== undefined" class="shrink-0 font-mono text-[11px] text-faint">
              pid {{ p.pid }}
            </span>
          </div>
          <p class="mt-0.5 truncate font-mono text-[11.5px] text-muted-foreground" :title="p.spec.command">
            {{ p.spec.command }}
            <span v-if="readinessLabel(p.spec.readiness)" class="text-faint">
              · {{ $t("sites.processes.readyOn", { check: readinessLabel(p.spec.readiness) }) }}
            </span>
          </p>
          <p
            v-if="p.last_error"
            class="mt-0.5 truncate text-[11.5px] text-destructive"
            :title="p.last_error"
            data-testid="process-error"
          >
            {{ p.last_error }}
          </p>
        </div>
        <div
          class="flex shrink-0 items-center gap-0.5 opacity-60 transition-opacity focus-within:opacity-100 group-hover:opacity-100"
        >
          <Spinner v-if="rowBusy(p.spec.name)" class="mx-1 size-3.5" />
          <template v-if="individuallyControlled(p.spec.mode)">
            <Button
              v-if="isLive(p.state)"
              variant="ghost"
              size="icon"
              class="h-7 w-7"
              :disabled="isPending(`stop:${p.spec.name}`, 'stop:*', `remove:${p.spec.name}`)"
              :aria-label="$t('sites.processes.stopLabel', { name: p.spec.name })"
              :title="$t('common.stop')"
              @click="stop(p.spec.name)"
            >
              <Square class="size-3.5" />
            </Button>
            <Button
              v-else
              variant="ghost"
              size="icon"
              class="h-7 w-7"
              :disabled="isPending(`start:${p.spec.name}`, 'start:*', `stop:${p.spec.name}`, `remove:${p.spec.name}`)"
              :aria-label="$t('sites.processes.startLabel', { name: p.spec.name })"
              :title="$t('common.start')"
              @click="start(p.spec.name)"
            >
              <Play class="size-3.5" />
            </Button>
          </template>
          <Button
            v-if="p.spec.kind === 'daemon' && isLive(p.state)"
            variant="ghost"
            size="icon"
            class="h-7 w-7"
            :disabled="rowBusy(p.spec.name) || isPending('start:*', 'stop:*')"
            :aria-label="$t('sites.processes.restartLabel', { name: p.spec.name })"
            :title="$t('common.restart')"
            @click="restart(p.spec.name)"
          >
            <RotateCw class="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="h-7 w-7"
            :aria-label="$t('sites.processes.logsLabel', { name: p.spec.name })"
            :title="$t('sites.processes.logs')"
            @click="openLogs(p.spec.name)"
          >
            <FileText class="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="h-7 w-7"
            :disabled="rowBusy(p.spec.name) || isPending('save')"
            :aria-label="$t('sites.processes.editLabel', { name: p.spec.name })"
            :title="$t('common.edit')"
            @click="openEdit(p)"
          >
            <Pencil class="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="h-7 w-7 hover:text-destructive"
            :disabled="rowBusy(p.spec.name) || isPending('save')"
            :aria-label="$t('sites.processes.removeLabel', { name: p.spec.name })"
            :title="$t('common.remove')"
            @click="remove(p.spec.name)"
          >
            <Trash2 class="size-3.5" />
          </Button>
        </div>
      </div>
      <button
        type="button"
        class="flex h-11 w-full items-center gap-2 px-4 text-left text-[13px] font-medium text-brand transition-colors hover:bg-accent/50 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-inset focus-visible:ring-ring disabled:opacity-50"
        :disabled="isPending('save')"
        @click="openAdd"
      >
        <Plus class="size-3.5" aria-hidden="true" /> {{ $t("sites.processes.add") }}
      </button>
    </div>

    <ProcessDialog
      v-model:open="dialogOpen"
      :editing="editing"
      :busy="isPending('save')"
      :default-stop-grace="defaultStopGrace"
      :taken-names="processes.map((p) => p.spec.name)"
      @submit="submit"
    />
    <ProcessLogsDialog v-model:open="logsOpen" :site="site.name" :name="logsFor" />
    <ProcessSettingsDialog
      v-model:open="settingsOpen"
      :entry="entry"
      :busy="isPending('settings')"
      @submit="saveSettings"
    />
  </section>
</template>
