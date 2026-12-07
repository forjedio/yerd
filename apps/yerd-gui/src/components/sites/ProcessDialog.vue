<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Select from "@/components/ui/Select.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { ProcessKind, ProcessMode, SiteProcessSpec, StopSignal } from "@/ipc/types";
import {
  kindLabel,
  modeLabel,
  PROCESS_PRESETS,
  presetLabel,
  readinessFrom,
  readinessParts,
  SIGNAL_LABELS,
  wholeNumber,
  type ProcessPreset,
  type ReadinessKind,
} from "@/lib/siteProcesses";
import { cn } from "@/lib/utils";

/**
 * Add a process to a site, or edit one (`editing` set). The fields reset each
 * time the dialog opens. The daemon validates the definition, so the only
 * client-side gates are required fields and numbers that parse. A `run`
 * process has no readiness check, so the picker is hidden and the spec omits
 * it. When adding, a row of presets fills the form with a common process;
 * presets whose name the site already uses are disabled.
 */
const props = defineProps<{
  open: boolean;
  /** The definition being edited, or null to add a new one. */
  editing: SiteProcessSpec | null;
  busy?: boolean;
  /** The global stop grace in seconds, shown as the field's placeholder. */
  defaultStopGrace?: number;
  /** Process names the site already has, so their presets are disabled. */
  takenNames?: readonly string[];
}>();

const emit = defineEmits<{ "update:open": [boolean]; submit: [spec: SiteProcessSpec] }>();

const { t } = useI18n();

const kindOptions = computed(() =>
  (["daemon", "run"] as const).map((value) => ({ value, label: kindLabel(value) })),
);
const modeOptions = computed(() =>
  (["on_request", "always", "manual"] as const).map((value) => ({ value, label: modeLabel(value) })),
);
const signalOptions = (["term", "int", "quit"] as const).map((value) => ({
  value,
  label: SIGNAL_LABELS[value],
}));
const readinessOptions = computed(() => [
  { value: "default", label: t("sites.processes.dialog.readyDefault") },
  { value: "tcp", label: t("sites.processes.dialog.readyTcp") },
  { value: "file", label: t("sites.processes.dialog.readyFile") },
  { value: "delay", label: t("sites.processes.dialog.readyDelay") },
]);

const readinessHint = computed(() => {
  switch (readinessKind.value) {
    case "tcp":
      return "5173";
    case "file":
      return "public/hot";
    case "delay":
      return t("sites.processes.dialog.seconds");
    default:
      return "";
  }
});

const readinessValueLabel = computed(() => {
  switch (readinessKind.value) {
    case "tcp":
      return t("sites.processes.dialog.port");
    case "file":
      return t("sites.processes.dialog.path");
    default:
      return t("sites.processes.dialog.seconds");
  }
});

const name = ref("");
const command = ref("");
const cwd = ref("");
const kind = ref<ProcessKind>("daemon");
const mode = ref<ProcessMode>("on_request");
const readinessKind = ref<ReadinessKind>("default");
const readinessValue = ref("");
const stopSignal = ref<StopSignal>("term");
const stopGrace = ref("");

const presetId = ref<string | null>(null);

function fill(e: SiteProcessSpec | null): void {
  name.value = e?.name ?? "";
  command.value = e?.command ?? "";
  cwd.value = e?.cwd ?? "";
  kind.value = e?.kind ?? "daemon";
  mode.value = e?.mode ?? "on_request";
  const parts = readinessParts(e?.readiness);
  readinessKind.value = parts.kind;
  readinessValue.value = parts.value;
  stopSignal.value = e?.stop_signal ?? "term";
  stopGrace.value = e?.stop_grace_secs === undefined ? "" : String(e.stop_grace_secs);
}

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    presetId.value = null;
    fill(props.editing);
  },
  { immediate: true },
);

function presetTaken(preset: ProcessPreset): boolean {
  return props.takenNames?.includes(preset.spec.name) ?? false;
}

function applyPreset(preset: ProcessPreset): void {
  presetId.value = preset.id;
  fill(preset.spec);
}

const spec = computed<SiteProcessSpec | null>(() => {
  const n = name.value.trim();
  const c = command.value.trim();
  if (n === "" || c === "") return null;
  const out: SiteProcessSpec = {
    name: n,
    command: c,
    kind: kind.value,
    mode: mode.value,
    stop_signal: stopSignal.value,
  };
  const dir = cwd.value.trim();
  if (dir !== "") out.cwd = dir;
  if (kind.value === "daemon") {
    const readiness = readinessFrom(readinessKind.value, readinessValue.value);
    if (readiness === null) return null;
    if (readiness !== undefined) out.readiness = readiness;
  }
  if (stopGrace.value.trim() !== "") {
    const grace = wholeNumber(stopGrace.value);
    if (grace === null) return null;
    out.stop_grace_secs = grace;
  }
  return out;
});

const canSave = computed(() => !props.busy && spec.value !== null);

function save(): void {
  if (canSave.value && spec.value) emit("submit", spec.value);
}

function setKind(value: string): void {
  kind.value = value === "run" ? "run" : "daemon";
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="editing ? $t('sites.processes.dialog.editTitle', { name: editing.name }) : $t('sites.processes.add')"
    width="lg"
    @update:open="emit('update:open', $event)"
  >
    <div class="space-y-3">
      <div v-if="!editing" class="space-y-1.5">
        <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.startFrom") }}</span>
        <div class="flex flex-wrap gap-1.5" role="group" :aria-label="$t('sites.processes.dialog.presets')">
          <button
            v-for="p in PROCESS_PRESETS"
            :key="p.id"
            type="button"
            :data-preset="p.id"
            :aria-pressed="presetId === p.id"
            :disabled="busy || presetTaken(p)"
            :title="presetTaken(p) ? $t('sites.processes.dialog.presetTaken', { name: p.spec.name }) : p.spec.command"
            :class="
              cn(
                'flex h-7 items-center rounded-full border px-3 text-[13px] transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-40',
                presetId === p.id
                  ? 'border-brand/60 bg-brand/15 font-semibold text-foreground'
                  : 'text-muted-foreground enabled:hover:text-foreground',
              )
            "
            @click="applyPreset(p)"
          >
            {{ presetLabel(p) }}
          </button>
        </div>
      </div>

      <div class="grid grid-cols-[1fr_auto] items-end gap-3">
        <label class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.name") }}</span>
          <Input
            v-model="name"
            class="h-8 font-mono"
            placeholder="vite"
            :disabled="busy"
            data-testid="process-name"
          />
        </label>
        <SegmentedControl
          :model-value="kind"
          :options="kindOptions"
          :disabled="busy"
          variant="plain"
          :aria-label="$t('sites.processes.dialog.kind')"
          @update:model-value="setKind"
        />
      </div>

      <label class="block space-y-1.5">
        <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.command") }}</span>
        <Input
          v-model="command"
          class="h-8 font-mono"
          placeholder="npm run dev"
          :disabled="busy"
          data-testid="process-command"
          @keydown.enter="save"
        />
      </label>

      <div class="grid gap-3 sm:grid-cols-2">
        <label class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.cwd") }}</span>
          <Input
            v-model="cwd"
            class="h-8 font-mono"
            :placeholder="$t('sites.processes.dialog.cwdPlaceholder')"
            :disabled="busy"
            data-testid="process-cwd"
          />
        </label>
        <label class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.starts") }}</span>
          <Select
            v-model="mode"
            :options="modeOptions"
            :disabled="busy"
            :aria-label="$t('sites.processes.dialog.startsLabel')"
            class="w-full"
          />
        </label>
      </div>

      <div v-if="kind === 'daemon'" class="grid gap-3 sm:grid-cols-[1fr_140px]">
        <label class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.readyWhen") }}</span>
          <Select
            v-model="readinessKind"
            :options="readinessOptions"
            :disabled="busy"
            :aria-label="$t('sites.processes.dialog.readinessLabel')"
            class="w-full"
          />
        </label>
        <label v-if="readinessKind !== 'default'" class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ readinessValueLabel }}</span>
          <Input
            v-model="readinessValue"
            class="h-8 font-mono"
            :placeholder="readinessHint"
            :disabled="busy"
            data-testid="process-readiness-value"
          />
        </label>
      </div>

      <div class="grid gap-3 sm:grid-cols-2">
        <label class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.stopSignal") }}</span>
          <Select
            v-model="stopSignal"
            :options="signalOptions"
            :disabled="busy"
            :aria-label="$t('sites.processes.dialog.stopSignal')"
            class="w-full"
          />
        </label>
        <label class="block space-y-1.5">
          <span class="block text-sm font-medium">{{ $t("sites.processes.dialog.stopGrace") }}</span>
          <Input
            v-model="stopGrace"
            class="h-8 font-mono"
            :placeholder="
              defaultStopGrace === undefined
                ? $t('sites.processes.default')
                : $t('processDefaults.defaultPlaceholder', { value: defaultStopGrace })
            "
            :disabled="busy"
            data-testid="process-stop-grace"
          />
        </label>
      </div>

      <InfoBanner>
        {{ $t("sites.processes.dialog.info") }}
      </InfoBanner>
    </div>

    <template #footer>
      <Button variant="ghost" :disabled="busy" @click="emit('update:open', false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canSave" data-testid="process-save" @click="save">
        <Spinner v-if="busy" class="size-4" />
        {{ editing ? $t("common.save") : $t("sites.processes.add") }}
      </Button>
    </template>
  </DialogFrame>
</template>
