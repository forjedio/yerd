<script setup lang="ts">
import { computed, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Input from "@/components/ui/Input.vue";
import Select from "@/components/ui/Select.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { SiteProcessSettingsPatch } from "@/ipc/client";
import type { SiteProcessesEntry } from "@/ipc/types";
import { wholeNumber } from "@/lib/siteProcesses";

/**
 * A site's process settings: the idle timeout and whether shares and LAN can
 * wake its processes. Each either overrides the global default or follows it;
 * an empty timeout and the "Default" wake choice mean "follow the default".
 * Saving emits only what changed against the entry as it was when the dialog
 * opened, so an untouched field keeps following the default even if the
 * default later changes, and an override another client sets meanwhile is not
 * undone by a field the user never touched.
 */
const props = defineProps<{
  open: boolean;
  entry: SiteProcessesEntry | null;
  busy?: boolean;
}>();

const emit = defineEmits<{ "update:open": [boolean]; submit: [patch: SiteProcessSettingsPatch] }>();

const { t } = useI18n();

type WakeChoice = "default" | "on" | "off";

const idleText = ref("");
const wake = ref<WakeChoice>("default");
const opened = shallowRef<SiteProcessesEntry | null>(null);

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    const e = props.entry;
    opened.value = e;
    idleText.value = e?.idle_timeout_override === undefined ? "" : String(e.idle_timeout_override);
    wake.value = e?.wake_on_shared_override === undefined ? "default" : e.wake_on_shared_override ? "on" : "off";
  },
  { immediate: true },
);

/** The daemon reports only the value in effect, so the global default is
 *  known only while the site follows it. */
const idlePlaceholder = computed(() => {
  const e = props.entry;
  return e && e.idle_timeout_override === undefined
    ? t("processDefaults.defaultPlaceholder", { value: e.idle_timeout_minutes })
    : t("sites.processes.default");
});

const wakeOptions = computed(() => {
  const e = props.entry;
  const followed = e && e.wake_on_shared_override === undefined;
  return [
    {
      value: "default",
      label: followed
        ? t("sites.processes.settingsDialog.defaultFollowed", {
            value: e.wake_on_shared ? t("sites.processes.settingsDialog.on") : t("sites.processes.settingsDialog.off"),
          })
        : t("sites.processes.default"),
    },
    { value: "on", label: t("common.on") },
    { value: "off", label: t("common.off") },
  ];
});

const idleValid = computed(() => idleText.value.trim() === "" || wholeNumber(idleText.value) !== null);

const patch = computed<SiteProcessSettingsPatch>(() => {
  const e = opened.value;
  const out: SiteProcessSettingsPatch = {};
  if (!e) return out;
  const text = idleText.value.trim();
  if (text === "") {
    if (e.idle_timeout_override !== undefined) out.resetIdleTimeout = true;
  } else {
    const minutes = wholeNumber(text);
    if (minutes !== null && minutes !== e.idle_timeout_override) out.idleTimeoutMinutes = minutes;
  }
  const current: WakeChoice =
    e.wake_on_shared_override === undefined ? "default" : e.wake_on_shared_override ? "on" : "off";
  if (wake.value !== current) {
    if (wake.value === "default") out.resetWakeOnShared = true;
    else out.wakeOnShared = wake.value === "on";
  }
  return out;
});

const canSave = computed(() => !props.busy && idleValid.value && Object.keys(patch.value).length > 0);

function save(): void {
  if (canSave.value) emit("submit", patch.value);
}

function setWake(value: string): void {
  wake.value = value === "on" || value === "off" ? value : "default";
}
</script>

<template>
  <DialogFrame :open="open" :title="$t('sites.processes.settingsDialog.title')" width="md" @update:open="emit('update:open', $event)">
    <div class="space-y-4">
      <label class="block space-y-1.5">
        <span class="block text-sm font-medium">{{ $t("sites.processes.settingsDialog.idle") }}</span>
        <Input
          v-model="idleText"
          inputmode="numeric"
          class="h-8 font-mono"
          :placeholder="idlePlaceholder"
          :disabled="busy"
          data-testid="settings-idle"
          @keydown.enter="save"
        />
        <span class="block text-[12px] text-muted-foreground">
          {{ $t("sites.processes.settingsDialog.idleHint") }}
        </span>
        <span v-if="!idleValid" class="block text-[12px] text-destructive" data-testid="settings-idle-error">
          {{ $t("sites.processes.settingsDialog.idleError") }}
        </span>
      </label>

      <label class="block space-y-1.5">
        <span class="block text-sm font-medium">{{ $t("processDefaults.wakeLabel") }}</span>
        <Select
          :model-value="wake"
          :options="wakeOptions"
          :disabled="busy"
          :aria-label="$t('processDefaults.wakeLabel')"
          class="w-full"
          @update:model-value="setWake"
        />
        <span class="block text-[12px] text-muted-foreground">
          {{ $t("sites.processes.settingsDialog.wakeHint") }}
        </span>
      </label>
    </div>

    <template #footer>
      <Button variant="ghost" :disabled="busy" @click="emit('update:open', false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canSave" data-testid="settings-save" @click="save">
        <Spinner v-if="busy" class="size-4" />
        {{ $t("common.save") }}
      </Button>
    </template>
  </DialogFrame>
</template>
