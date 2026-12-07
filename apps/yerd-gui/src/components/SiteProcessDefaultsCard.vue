<script setup lang="ts">
import { RotateCcw } from "lucide-vue-next";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";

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

/** Label and hint keys under `processDefaults.fields`, translated at render time. */
const FIELDS: readonly { key: NumericField; label: string; unit: string; hint: string }[] = [
  { key: "idle_minutes", label: "processDefaults.fields.idleLabel", unit: "min", hint: "processDefaults.fields.idleHint" },
  { key: "hold_secs", label: "processDefaults.fields.holdLabel", unit: "s", hint: "processDefaults.fields.holdHint" },
  { key: "failure_cooldown_secs", label: "processDefaults.fields.cooldownLabel", unit: "s", hint: "processDefaults.fields.cooldownHint" },
  { key: "run_timeout_secs", label: "processDefaults.fields.runTimeoutLabel", unit: "s", hint: "processDefaults.fields.runTimeoutHint" },
  { key: "alive_secs", label: "processDefaults.fields.aliveLabel", unit: "s", hint: "processDefaults.fields.aliveHint" },
  { key: "stop_grace_secs", label: "processDefaults.fields.stopGraceLabel", unit: "s", hint: "processDefaults.fields.stopGraceHint" },
  { key: "log_max_mb", label: "processDefaults.fields.logLabel", unit: "MB", hint: "processDefaults.fields.logHint" },
];

const { t } = useI18n();

function hintFor(f: (typeof FIELDS)[number]): string {
  return f.key === "log_max_mb" ? t(f.hint, { file: "<name>.log.1" }) : t(f.hint);
}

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
  <SettingsGroup :label="$t('processDefaults.title')" :note="$t('processDefaults.note')">
    <div class="grid grid-cols-2 gap-x-4 gap-y-3 px-[18px] pb-4 pt-4 sm:grid-cols-3">
      <div v-for="f in FIELDS" :key="f.key" class="min-w-0 space-y-1.5">
        <div class="flex items-center gap-1">
          <label :for="`spd-${f.key}`" class="block min-w-0 flex-1 truncate text-[12.5px] text-muted-foreground" :title="hintFor(f)">
            {{ $t(f.label) }} ({{ f.unit }})
          </label>
          <button
            v-if="inputs[f.key] !== ''"
            type="button"
            class="shrink-0 rounded p-0.5 text-faint transition-colors hover:text-foreground disabled:opacity-50"
            :disabled="busy !== null"
            :aria-label="$t('processDefaults.resetFieldLabel', { field: $t(f.label) })"
            :title="$t('processDefaults.resetFieldTitle', { value: state?.built_in[f.key] ?? '' })"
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
          :placeholder="state ? $t('processDefaults.defaultPlaceholder', { value: state.built_in[f.key] }) : ''"
          :disabled="busy !== null"
          :class="['h-[34px] font-mono', invalid.includes(f) && 'border-destructive']"
          :data-testid="`spd-${f.key}`"
        />
      </div>
    </div>

    <SettingRow :label="$t('processDefaults.wakeLabel')" description-id="spd-wake-desc">
      <template #description>
        {{ state?.defaults.wake_on_shared
          ? $t("processDefaults.wakeOn")
          : $t("processDefaults.wakeOff") }}
        <template v-if="state && state.defaults.wake_on_shared !== state.built_in.wake_on_shared">
          {{ $t("processDefaults.changedFromDefault") }}
        </template>
      </template>
      <template #control>
        <Switch
          :model-value="state?.defaults.wake_on_shared ?? true"
          :disabled="busy !== null || state === null"
          :aria-label="$t('processDefaults.wakeAriaLabel')"
          aria-describedby="spd-wake-desc"
          @update:model-value="setWake"
        />
      </template>
    </SettingRow>

    <div class="flex flex-wrap items-center gap-2 px-[18px] py-2.5">
      <p v-if="error" class="min-w-0 text-[12.5px] text-destructive" data-testid="spd-error">{{ error }}</p>
      <p v-else-if="invalid.length" class="min-w-0 text-[12.5px] text-destructive" data-testid="spd-invalid">
        {{ $t("processDefaults.invalid") }}
      </p>
      <p v-else class="min-w-0 text-[12.5px] text-faint">
        {{ $t("processDefaults.footer") }}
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
          {{ $t("processDefaults.resetAll") }}
        </Button>
        <Button
          v-if="state === null && busy === null"
          size="sm"
          variant="outline"
          data-testid="spd-retry"
          @click="load"
        >
          {{ $t("common.retry") }}
        </Button>
        <Button size="sm" :disabled="busy !== null || changes === null" data-testid="spd-save" @click="save">
          <Spinner v-if="busy === 'save'" class="size-4" />
          {{ $t("common.save") }}
        </Button>
      </div>
    </div>
  </SettingsGroup>
</template>
