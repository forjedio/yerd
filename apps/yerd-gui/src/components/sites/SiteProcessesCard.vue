<script setup lang="ts">
import { FileText, Pencil, Play, Plus, RotateCcw, Square, Trash2 } from "lucide-vue-next";
import { computed, ref, watch } from "vue";

import StatusPill from "@/components/StatusPill.vue";
import ProcessDialog from "@/components/sites/ProcessDialog.vue";
import ProcessLogsDialog from "@/components/sites/ProcessLogsDialog.vue";
import Button from "@/components/ui/Button.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { CARD, SECTION_LABEL } from "@/components/ui/styles";
import { usePoll } from "@/composables/usePoll";
import { useToast } from "@/composables/useToast";
import {
  addSiteProcess,
  IpcError,
  listSiteProcesses,
  removeSiteProcess,
  setSiteProcessSettings,
  startSiteProcesses,
  stopSiteProcesses,
  updateSiteProcess,
  type SiteProcessSettingsPatch,
} from "@/ipc/client";
import type { SiteProcessSpec, SiteProcessStatus } from "@/ipc/types";
import {
  isLive,
  KIND_LABELS,
  MODE_LABELS,
  PHASE_DISPLAY,
  readinessLabel,
  STATE_DISPLAY,
  wholeNumber,
} from "@/lib/siteProcesses";

/**
 * The PROCESSES card of the site inspector: the site's on-demand processes
 * with their live state (polled every 4s while mounted), Start all and Stop
 * all for the whole site, per-process Start or Stop, Logs, Edit and Remove,
 * and the site's idle timeout and "wake from shares and LAN" overrides, each
 * showing the global default when unset. A start waits for the processes to
 * become ready (up to two minutes) and a stop for them to exit, so each
 * action keeps its own pending key and a slow start never blocks Stop.
 */
const props = defineProps<{
  /** The site; entries are matched by name, as the daemon keys them. */
  site: { name: string };
}>();

const toast = useToast();
const poll = usePoll(listSiteProcesses);

const entry = computed(() => poll.data.value?.find((e) => e.site === props.site.name) ?? null);
const processes = computed<SiteProcessStatus[]>(() => entry.value?.processes ?? []);
const phase = computed(() => (entry.value ? PHASE_DISPLAY[entry.value.phase] : null));

/** Keys of the IPC actions in flight, each scoped to its site (see `scoped`):
 *  `start:*`, `stop:<name>`, `remove:<name>`, `save`, `settings`. An action
 *  still running for one site never disables the buttons of another. */
const pending = ref<string[]>([]);

function scoped(site: string, key: string): string {
  return `${site}|${key}`;
}

const dialogOpen = ref(false);
const editing = ref<SiteProcessSpec | null>(null);
const logsOpen = ref(false);
const logsFor = ref<string | null>(null);

const idleText = ref("");

function syncIdle(): void {
  const override = entry.value?.idle_timeout_override;
  idleText.value = override === undefined ? "" : String(override);
}

watch(() => entry.value?.idle_timeout_override, syncIdle, { immediate: true });

watch(
  () => props.site.name,
  () => {
    dialogOpen.value = false;
    editing.value = null;
    logsOpen.value = false;
    syncIdle();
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
  void run(site, "start:*", () => startSiteProcesses(site), `Started processes for ${site}`, "Couldn't start processes");
}

function stopAll(): void {
  const site = props.site.name;
  void run(site, "stop:*", () => stopSiteProcesses(site), `Stopped processes for ${site}`, "Couldn't stop processes");
}

function start(name: string): void {
  const site = props.site.name;
  void run(site, `start:${name}`, () => startSiteProcesses(site, name), `Started ${name}`, `Couldn't start ${name}`);
}

function stop(name: string): void {
  const site = props.site.name;
  void run(site, `stop:${name}`, () => stopSiteProcesses(site, name), `Stopped ${name}`, `Couldn't stop ${name}`);
}

function remove(name: string): void {
  const site = props.site.name;
  void run(site, `remove:${name}`, () => removeSiteProcess(site, name), `Removed ${name}`, "Couldn't remove process");
}

function rowBusy(name: string): boolean {
  return isPending(`start:${name}`, `stop:${name}`, `remove:${name}`);
}

function openAdd(): void {
  editing.value = null;
  dialogOpen.value = true;
}

function openEdit(p: SiteProcessStatus): void {
  editing.value = p.spec;
  dialogOpen.value = true;
}

function openLogs(name: string): void {
  logsFor.value = name;
  logsOpen.value = true;
}

async function submit(spec: SiteProcessSpec): Promise<void> {
  const site = props.site.name;
  const old = editing.value;
  const done = await run(
    site,
    "save",
    () => (old ? updateSiteProcess(site, old.name, spec) : addSiteProcess(site, spec)),
    old ? `Updated ${spec.name}` : `Added ${spec.name}`,
    "Couldn't save process",
  );
  if (done) dialogOpen.value = false;
}

function saveSettings(patch: SiteProcessSettingsPatch, ok: string): void {
  const site = props.site.name;
  void run(site, "settings", () => setSiteProcessSettings(site, patch), ok, "Couldn't save settings");
}

function commitIdle(): void {
  const current = entry.value?.idle_timeout_override;
  const text = idleText.value.trim();
  if (text === "") {
    if (current !== undefined) saveSettings({ resetIdleTimeout: true }, "Idle timeout uses the default");
    return;
  }
  const minutes = wholeNumber(text);
  if (minutes === null) {
    toast.error("Invalid idle timeout", "Enter a whole number of minutes greater than zero.");
    syncIdle();
    return;
  }
  if (minutes !== current) saveSettings({ idleTimeoutMinutes: minutes }, `Idle timeout set to ${minutes} min`);
}

function resetIdle(): void {
  idleText.value = "";
  saveSettings({ resetIdleTimeout: true }, "Idle timeout uses the default");
}

function setWake(on: boolean): void {
  saveSettings({ wakeOnShared: on }, on ? "Shares and LAN can start processes" : "Shares and LAN no longer start processes");
}

function resetWake(): void {
  saveSettings({ resetWakeOnShared: true }, "Wake from shares and LAN uses the default");
}

/** The global stop grace, read off any process that does not override it. */
const defaultStopGrace = computed(
  () => processes.value.find((p) => p.spec.stop_grace_secs === undefined)?.stop_grace_secs,
);

const idlePlaceholder = computed(() => {
  const e = entry.value;
  if (!e) return "";
  return e.idle_timeout_override === undefined ? `${e.idle_timeout_minutes} (default)` : "";
});
</script>

<template>
  <section>
    <div class="mb-2 flex items-center gap-3 px-1">
      <h3 :class="SECTION_LABEL">Processes</h3>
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
          :disabled="isPending('start:*', 'stop:*')"
          data-testid="processes-start-all"
          @click="startAll"
        >
          <Spinner v-if="isPending('start:*')" class="size-3" />
          <Play v-else class="size-3" aria-hidden="true" />
          {{ isPending("start:*") ? "Starting…" : "Start all" }}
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
          {{ isPending("stop:*") ? "Stopping…" : "Stop all" }}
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
              {{ KIND_LABELS[p.spec.kind] }}
            </span>
            <span class="shrink-0 rounded bg-muted px-1.5 text-[10.5px] text-muted-foreground">
              {{ MODE_LABELS[p.spec.mode] }}
            </span>
            <StatusPill
              :tone="STATE_DISPLAY[p.state].tone"
              :label="
                p.state === 'exited' && p.exit_code !== undefined
                  ? `${STATE_DISPLAY[p.state].label} ${p.exit_code}`
                  : STATE_DISPLAY[p.state].label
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
              · ready on {{ readinessLabel(p.spec.readiness) }}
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
          <Button
            v-if="isLive(p.state)"
            variant="ghost"
            size="icon"
            class="h-7 w-7"
            :disabled="isPending(`stop:${p.spec.name}`, 'stop:*', `remove:${p.spec.name}`)"
            :aria-label="`Stop ${p.spec.name}`"
            title="Stop"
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
            :aria-label="`Start ${p.spec.name}`"
            title="Start"
            @click="start(p.spec.name)"
          >
            <Play class="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="h-7 w-7"
            :aria-label="`Logs for ${p.spec.name}`"
            title="Logs"
            @click="openLogs(p.spec.name)"
          >
            <FileText class="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="h-7 w-7"
            :disabled="rowBusy(p.spec.name) || isPending('save')"
            :aria-label="`Edit ${p.spec.name}`"
            title="Edit"
            @click="openEdit(p)"
          >
            <Pencil class="size-3.5" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            class="h-7 w-7 hover:text-destructive"
            :disabled="rowBusy(p.spec.name) || isPending('save')"
            :aria-label="`Remove ${p.spec.name}`"
            title="Remove"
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
        <Plus class="size-3.5" aria-hidden="true" /> Add process
      </button>
      <template v-if="entry">
        <div class="flex items-center gap-3 px-4 py-2" data-testid="processes-idle">
          <label for="processes-idle-input" class="min-w-0 flex-1 text-[13px]">
            Stop when idle for
            <span class="block text-[11.5px] text-faint">Minutes without requests before on request processes stop.</span>
          </label>
          <button
            v-if="entry.idle_timeout_override !== undefined"
            type="button"
            class="flex shrink-0 items-center gap-1 text-[11px] font-medium text-faint transition-colors hover:text-foreground disabled:opacity-50"
            :disabled="isPending('settings')"
            data-testid="processes-idle-reset"
            @click="resetIdle"
          >
            <RotateCcw class="size-3" aria-hidden="true" /> Use default
          </button>
          <Input
            id="processes-idle-input"
            v-model="idleText"
            inputmode="numeric"
            class="h-8 w-[130px] shrink-0 font-mono"
            :placeholder="idlePlaceholder"
            :disabled="isPending('settings')"
            @keydown.enter="commitIdle"
            @blur="commitIdle"
          />
        </div>
        <div class="flex items-center gap-3 px-4 py-2" data-testid="processes-wake">
          <div class="min-w-0 flex-1 text-[13px]">
            Wake from shares and LAN
            <span class="block text-[11.5px] text-faint">
              {{
                entry.wake_on_shared_override === undefined
                  ? `Using the default (${entry.wake_on_shared ? "on" : "off"}).`
                  : "Whether tunnel and LAN requests can start stopped processes."
              }}
            </span>
          </div>
          <button
            v-if="entry.wake_on_shared_override !== undefined"
            type="button"
            class="flex shrink-0 items-center gap-1 text-[11px] font-medium text-faint transition-colors hover:text-foreground disabled:opacity-50"
            :disabled="isPending('settings')"
            data-testid="processes-wake-reset"
            @click="resetWake"
          >
            <RotateCcw class="size-3" aria-hidden="true" /> Use default
          </button>
          <Switch
            :model-value="entry.wake_on_shared"
            :disabled="isPending('settings')"
            aria-label="Wake from shares and LAN"
            @update:model-value="setWake"
          />
        </div>
      </template>
    </div>

    <ProcessDialog
      v-model:open="dialogOpen"
      :editing="editing"
      :busy="isPending('save')"
      :default-stop-grace="defaultStopGrace"
      @submit="submit"
    />
    <ProcessLogsDialog v-model:open="logsOpen" :site="site.name" :name="logsFor" />
  </section>
</template>
