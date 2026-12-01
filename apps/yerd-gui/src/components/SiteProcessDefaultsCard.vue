<script setup lang="ts">
import { RotateCcw } from "lucide-vue-next";
import { computed, onMounted, ref } from "vue";

import SettingRow from "@/components/settings/SettingRow.vue";
import SettingsGroup from "@/components/settings/SettingsGroup.vue";
import Button from "@/components/ui/Button.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { getSiteProcessDefaults, IpcError, setSiteProcessDefaults } from "@/ipc/client";
import type { SiteProcessDefaultField, SiteProcessDefaults, SiteProcessDefaultsState } from "@/ipc/types";
import { wholeNumber } from "@/lib/siteProcesses";

/**
 * The global defaults for on-demand site processes. Each number field shows
 * the built-in value as its placeholder when it is not customised; clearing
 * a field (or its reset button) restores the built-in value on Save. "Reset
 * all" and the wake switch save straight away. A site's own idle timeout and
 * wake setting override these.
 */
type NumericField = Exclude<SiteProcessDefaultField, "wake_on_shared">;

const FIELDS: readonly { key: NumericField; label: string; unit: string; hint: string }[] = [
  { key: "idle_minutes", label: "Idle timeout", unit: "min", hint: "Stop on request processes after this long without requests." },
  { key: "hold_secs", label: "Request hold", unit: "s", hint: "How long an API request waits for a warm-up." },
  { key: "failure_cooldown_secs", label: "Failure cooldown", unit: "s", hint: "How long a failed start shows its error before retrying." },
  { key: "run_timeout_secs", label: "Run timeout", unit: "s", hint: "How long a run once step may take." },
  { key: "alive_secs", label: "Alive check", unit: "s", hint: "A process with no readiness check is ready after staying up this long." },
  { key: "stop_grace_secs", label: "Stop grace", unit: "s", hint: "Time between the stop signal and a forced kill." },
  { key: "log_max_mb", label: "Log rotation", unit: "MB", hint: "Rotate a process log to <name>.log.1 once it grows past this size." },
];

const state = ref<SiteProcessDefaultsState | null>(null);
const inputs = ref<Record<NumericField, string>>(emptyInputs());
const busy = ref<"load" | "save" | "reset" | "wake" | null>("load");
const error = ref<string | null>(null);

function emptyInputs(): Record<NumericField, string> {
  return {
    idle_minutes: "",
    hold_secs: "",
    failure_cooldown_secs: "",
    run_timeout_secs: "",
    alive_secs: "",
    stop_grace_secs: "",
    log_max_mb: "",
  };
}

function inputsFor(s: SiteProcessDefaultsState): Record<NumericField, string> {
  const next = emptyInputs();
  for (const f of FIELDS) {
    next[f.key] = s.defaults[f.key] === s.built_in[f.key] ? "" : String(s.defaults[f.key]);
  }
  return next;
}

/** The inputs as last loaded, to tell a field the user edited from one they
 *  left alone. */
let loaded = emptyInputs();

/** Show `s`. With `keepEdits`, a field the user has edited since the last
 *  load keeps its text and every other field takes the new value, so a value
 *  another client changed is never read as an untouched blank to reset. */
function apply(s: SiteProcessDefaultsState, keepEdits = false): void {
  state.value = s;
  const fresh = inputsFor(s);
  const next = { ...fresh };
  if (keepEdits) {
    for (const f of FIELDS) {
      if (inputs.value[f.key] !== loaded[f.key]) next[f.key] = inputs.value[f.key];
    }
  }
  loaded = fresh;
  inputs.value = next;
}

const invalid = computed(() => FIELDS.filter((f) => inputs.value[f.key].trim() !== "" && wholeNumber(inputs.value[f.key]) === null));

/** The patch and resets Save would send, or null when nothing changed. */
const changes = computed<{ patch: Partial<SiteProcessDefaults>; reset: SiteProcessDefaultField[] } | null>(() => {
  const s = state.value;
  if (!s || invalid.value.length > 0) return null;
  const patch: Partial<SiteProcessDefaults> = {};
  const reset: SiteProcessDefaultField[] = [];
  for (const f of FIELDS) {
    const text = inputs.value[f.key].trim();
    const customised = s.defaults[f.key] !== s.built_in[f.key];
    if (text === "") {
      if (customised) reset.push(f.key);
      continue;
    }
    const value = wholeNumber(text);
    if (value !== null && value !== s.defaults[f.key]) patch[f.key] = value;
  }
  return Object.keys(patch).length > 0 || reset.length > 0 ? { patch, reset } : null;
});

const anyCustomised = computed(() => {
  const s = state.value;
  if (!s) return false;
  return (Object.keys(s.defaults) as SiteProcessDefaultField[]).some((k) => s.defaults[k] !== s.built_in[k]);
});

async function load(): Promise<void> {
  busy.value = "load";
  error.value = null;
  try {
    apply(await getSiteProcessDefaults());
  } catch (e) {
    error.value = (e as IpcError).message;
  } finally {
    busy.value = null;
  }
}

async function send(
  kind: "save" | "reset" | "wake",
  patch: Partial<SiteProcessDefaults>,
  reset: SiteProcessDefaultField[],
): Promise<void> {
  busy.value = kind;
  error.value = null;
  try {
    apply(await setSiteProcessDefaults(patch, reset), kind === "wake");
  } catch (e) {
    error.value = (e as IpcError).message;
  } finally {
    busy.value = null;
  }
}

function save(): void {
  const c = changes.value;
  if (c) void send("save", c.patch, c.reset);
}

function resetAll(): void {
  void send("reset", {}, [
    "idle_minutes",
    "hold_secs",
    "failure_cooldown_secs",
    "run_timeout_secs",
    "alive_secs",
    "stop_grace_secs",
    "wake_on_shared",
    "log_max_mb",
  ]);
}

function setWake(on: boolean): void {
  void send("wake", { wake_on_shared: on }, []);
}

function clearField(key: NumericField): void {
  inputs.value = { ...inputs.value, [key]: "" };
}

onMounted(load);
</script>

<template>
  <SettingsGroup label="Site processes" note="Commands a site starts on its first request">
    <div class="grid grid-cols-2 gap-x-4 gap-y-3 px-[18px] pb-4 pt-4 sm:grid-cols-3">
      <div v-for="f in FIELDS" :key="f.key" class="min-w-0 space-y-1.5">
        <div class="flex items-center gap-1">
          <label :for="`spd-${f.key}`" class="block min-w-0 flex-1 truncate text-[12.5px] text-muted-foreground" :title="f.hint">
            {{ f.label }} ({{ f.unit }})
          </label>
          <button
            v-if="inputs[f.key] !== ''"
            type="button"
            class="shrink-0 rounded p-0.5 text-faint transition-colors hover:text-foreground disabled:opacity-50"
            :disabled="busy !== null"
            :aria-label="`Reset ${f.label} to the default`"
            :title="`Reset to the default (${state?.built_in[f.key]})`"
            :data-testid="`spd-reset-${f.key}`"
            @click="clearField(f.key)"
          >
            <RotateCcw class="size-3" aria-hidden="true" />
          </button>
        </div>
        <Input
          :id="`spd-${f.key}`"
          v-model="inputs[f.key]"
          inputmode="numeric"
          :placeholder="state ? `${state.built_in[f.key]} (default)` : ''"
          :disabled="busy !== null"
          :class="['h-[34px] font-mono', invalid.includes(f) && 'border-destructive']"
          :data-testid="`spd-${f.key}`"
        />
      </div>
    </div>

    <SettingRow label="Wake from shares and LAN" description-id="spd-wake-desc">
      <template #description>
        {{ state?.defaults.wake_on_shared
          ? "Tunnel and LAN requests can start a site's stopped processes."
          : "Only requests from this computer start processes; shares and LAN still keep running ones alive." }}
        <template v-if="state && state.defaults.wake_on_shared !== state.built_in.wake_on_shared">
          (Changed from the default.)
        </template>
      </template>
      <template #control>
        <Switch
          :model-value="state?.defaults.wake_on_shared ?? true"
          :disabled="busy !== null || state === null"
          aria-label="Wake from shares and LAN by default"
          aria-describedby="spd-wake-desc"
          @update:model-value="setWake"
        />
      </template>
    </SettingRow>

    <div class="flex flex-wrap items-center gap-2 px-[18px] py-2.5">
      <p v-if="error" class="min-w-0 text-[12.5px] text-destructive" data-testid="spd-error">{{ error }}</p>
      <p v-else-if="invalid.length" class="min-w-0 text-[12.5px] text-destructive" data-testid="spd-invalid">
        Use whole numbers greater than zero.
      </p>
      <p v-else class="min-w-0 text-[12.5px] text-faint">
        Sites can override the idle timeout and wake setting. Changes apply from the next start or stop.
      </p>
      <div class="ml-auto flex items-center gap-2">
        <Button
          v-if="anyCustomised"
          size="sm"
          variant="outline"
          :disabled="busy !== null"
          data-testid="spd-reset-all"
          @click="resetAll"
        >
          <Spinner v-if="busy === 'reset'" class="size-4" />
          <RotateCcw v-else />
          Reset all
        </Button>
        <Button
          v-if="state === null && busy === null"
          size="sm"
          variant="outline"
          data-testid="spd-retry"
          @click="load"
        >
          Retry
        </Button>
        <Button size="sm" :disabled="busy !== null || changes === null" data-testid="spd-save" @click="save">
          <Spinner v-if="busy === 'save'" class="size-4" />
          Save
        </Button>
      </div>
    </div>
  </SettingsGroup>
</template>
