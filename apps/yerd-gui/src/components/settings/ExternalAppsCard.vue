<script setup lang="ts">
import { RefreshCw } from "lucide-vue-next";
import { computed, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import DesktopAppPickerDialog from "@/components/settings/DesktopAppPickerDialog.vue";
import SettingRow from "@/components/settings/SettingRow.vue";
import SettingsGroup from "@/components/settings/SettingsGroup.vue";
import Button from "@/components/ui/Button.vue";
import Select from "@/components/ui/Select.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { loadApps, rescanApps, useExternalApps } from "@/composables/useExternalApps";
import { usePlatform } from "@/composables/usePlatform";
import { useToast } from "@/composables/useToast";
import { chooseAppBundle, getExternalAppPrefs, IpcError, setExternalApp } from "@/ipc/client";
import type { AppKind, PrefsView } from "@/ipc/types";
import { CUSTOM, optionsFor, selectedValue, UNSET } from "@/lib/externalAppChoice";

/**
 * Settings "External applications": the preferred editor and terminal, each a
 * selector of the detected apps plus "Choose app…" for any other installed
 * application (a bundle dialog on macOS, the application list on Linux). The
 * preferences live in the daemon, so the section is disabled while it is down.
 */
const props = defineProps<{ disabled: boolean }>();

const { t } = useI18n();
const toast = useToast();
const { isMac } = usePlatform();
const { editors, terminals } = useExternalApps();

const prefs = ref<PrefsView | null>(null);
const pending = ref<Partial<Record<AppKind, string>>>({});
const busy = ref<string | null>(null);
const pickerKind = ref<AppKind | null>(null);

/** A rescan usually changes nothing visible, so it confirms itself with a
 *  count. Kept brief: the user may click it a few times while installing an
 *  app, and a stack of identical toasts would be worse than none. */
const RESCAN_TOAST_MS = 1500;

const rows = computed(() =>
  (["editor", "terminal"] as const).map((kind) => {
    const stored = prefs.value?.[kind] ?? null;
    return {
      kind,
      label: t(kind === "editor" ? "settings.externalApps.editorLabel" : "settings.externalApps.terminalLabel"),
      description: t(
        kind === "editor" ? "settings.externalApps.editorDescription" : "settings.externalApps.terminalDescription",
      ),
      options: optionsFor(
        kind,
        stored,
        kind === "editor" ? editors.value : terminals.value,
        t("settings.externalApps.autoDetect"),
      ),
      selected: pending.value[kind] ?? selectedValue(kind, stored),
    };
  }),
);

let prefsRequestId = 0;

/** Read the stored preferences. Only the newest request may publish, so a slow
 *  read that started before a later write can't show stale values. */
async function loadPrefs(): Promise<void> {
  const requestId = ++prefsRequestId;
  try {
    const next = await getExternalAppPrefs();
    if (requestId === prefsRequestId) prefs.value = next;
  } catch (e) {
    if (requestId === prefsRequestId) {
      toast.error(t("settings.externalApps.errors.load"), (e as IpcError).message);
    }
  }
}

async function select(kind: AppKind, value: string): Promise<void> {
  if (value === CUSTOM) return;
  pending.value = { ...pending.value, [kind]: value };
  try {
    await setExternalApp(kind, null, value === UNSET ? null : value);
    await loadPrefs();
  } catch (e) {
    toast.error(t("settings.externalApps.errors.set"), (e as IpcError).message);
  } finally {
    const next = { ...pending.value };
    delete next[kind];
    pending.value = next;
  }
}

async function choose(kind: AppKind): Promise<void> {
  if (!isMac.value) {
    pickerKind.value = kind;
    return;
  }
  busy.value = `choose:${kind}`;
  try {
    if (await chooseAppBundle(kind, null)) await loadPrefs();
  } catch (e) {
    toast.error(t("settings.externalApps.errors.choose"), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

async function rescan(): Promise<void> {
  busy.value = "rescan";
  try {
    const found = await rescanApps();
    toast.success(
      found === 0 ? t("settings.externalApps.noneFound") : t("settings.externalApps.found", found),
      undefined,
      RESCAN_TOAST_MS,
    );
    if (!props.disabled) await loadPrefs();
  } catch (e) {
    toast.error(t("settings.externalApps.errors.detect"), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

function load(): void {
  void loadApps();
  if (!props.disabled) void loadPrefs();
}

onMounted(load);

watch(
  () => props.disabled,
  (disabled) => {
    if (!disabled) void loadPrefs();
  },
);
</script>

<template>
  <SettingsGroup :label="$t('settings.externalApps.group')">
    <SettingRow v-for="row in rows" :key="row.kind" :label="row.label">
      <template #description>{{ row.description }}</template>
      <template #control>
        <Select
          :model-value="row.selected"
          :options="row.options"
          :disabled="disabled || pending[row.kind] !== undefined"
          :aria-label="row.label"
          :data-testid="`external-app-${row.kind}`"
          class="h-[34px] w-[200px]"
          @update:model-value="select(row.kind, $event)"
        />
        <Button
          variant="outline"
          size="sm"
          class="h-[34px]"
          :disabled="disabled || busy !== null"
          :title="$t('settings.externalApps.chooseAppTitle')"
          :data-testid="`choose-app-${row.kind}`"
          @click="choose(row.kind)"
        >
          <Spinner v-if="busy === `choose:${row.kind}`" class="size-4" />
          {{ $t("settings.externalApps.chooseApp") }}
        </Button>
      </template>
    </SettingRow>
    <div class="flex items-center gap-2 px-[18px] py-2">
      <p v-if="disabled" class="mr-auto text-[12.5px] text-muted-foreground" data-testid="external-apps-down">
        {{ $t("settings.externalApps.daemonDown") }}
      </p>
      <Button
        variant="outline"
        size="sm"
        class="ml-auto h-[34px]"
        :disabled="busy !== null"
        :title="$t('settings.externalApps.rescanTitle')"
        data-testid="rescan-apps"
        @click="rescan"
      >
        <Spinner v-if="busy === 'rescan'" class="size-4" />
        <RefreshCw v-else />
        {{ $t("settings.externalApps.rescan") }}
      </Button>
    </div>
  </SettingsGroup>
  <DesktopAppPickerDialog
    v-if="pickerKind"
    :open="pickerKind !== null"
    :kind="pickerKind"
    :site="null"
    @update:open="(open) => { if (!open) pickerKind = null; }"
    @chosen="loadPrefs"
  />
</template>
