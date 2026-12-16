<script setup lang="ts">
/**
 * Settings card for the TLD Yerd serves sites on. A change is checked with the
 * daemon first, confirmed in a dialog that repeats the warning, then run by the
 * elevated CLI; the status is refreshed whether or not it succeeded. Setting a
 * new TLD needs the resolver for `.test` in place, but Reset stays available
 * from any custom TLD as the way back.
 */
import { ArrowRight, Lock, RotateCcw, TriangleAlert } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink } from "vue-router";

import SettingRow from "@/components/settings/SettingRow.vue";
import SettingsGroup from "@/components/settings/SettingsGroup.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { useDaemon } from "@/composables/useDaemon";
import { usePlatform } from "@/composables/usePlatform";
import { DEFAULT_TLD, useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import { changeTld, checkTld, IpcError } from "@/ipc/client";
import { isAuthorizationDismissed } from "@/lib/elevation";

type Action = "change" | "reset";

const { report, refresh } = useDaemon();
const { isMac, isLinux } = usePlatform();
const toast = useToast();
const { t } = useI18n();

const current = useTld();
const draft = ref(current.value);
const busy = ref<Action | null>(null);
const error = ref<string | null>(null);
const pending = ref<string | null>(null);
const pendingAction = ref<Action | null>(null);
const confirmOpen = ref(false);

watch(current, (tld) => {
  draft.value = tld;
});

const supported = computed(() => isMac.value || isLinux.value);
const gated = computed(
  () => current.value === DEFAULT_TLD && report.value?.resolver_installed !== true,
);
const normalized = computed(() =>
  draft.value.trim().replace(/^\./, "").replace(/\.$/, "").toLowerCase(),
);
const setDisabled = computed(() => !supported.value || gated.value || busy.value !== null);
const changeDisabled = computed(
  () => setDisabled.value || normalized.value === "" || normalized.value === current.value,
);
const resetDisabled = computed(
  () => !supported.value || current.value === DEFAULT_TLD || busy.value !== null,
);

async function request(tld: string, action: Action) {
  busy.value = action;
  error.value = null;
  try {
    await checkTld(tld);
    pending.value = tld;
    pendingAction.value = action;
    confirmOpen.value = true;
  } catch (e) {
    error.value = (e as IpcError).message;
  } finally {
    busy.value = null;
  }
}

async function confirm() {
  const tld = pending.value;
  if (tld === null) return;
  confirmOpen.value = false;
  busy.value = pendingAction.value;
  try {
    await changeTld(tld);
    toast.success(t("settings.tld.changed"), t("settings.tld.changedBody", { tld: `.${tld}` }));
  } catch (e) {
    if (isAuthorizationDismissed(e)) {
      toast.info(t("settings.tld.cancelled"));
    } else {
      toast.error(
        t("settings.tld.unconfirmed"),
        t("settings.tld.unconfirmedDetail", { error: (e as IpcError).message }),
      );
    }
  } finally {
    pending.value = null;
    pendingAction.value = null;
    await refresh();
    busy.value = null;
  }
}
</script>

<template>
  <SettingsGroup :label="$t('settings.tld.group')">
    <SettingRow :label="$t('settings.tld.label')" description-id="tld-desc">
      <template #description>
        {{ $t("settings.tld.description", { tld: `.${current}` }) }}
      </template>
      <template #control>
        <div class="relative w-[150px]">
          <span
            class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 font-mono text-[13px] text-faint"
            aria-hidden="true"
            >.</span
          >
          <Input
            v-model="draft"
            :disabled="setDisabled"
            :aria-label="$t('settings.tld.inputAria')"
            aria-describedby="tld-desc"
            class="h-[34px] pl-5 font-mono"
            data-testid="tld-input"
            @keydown.enter="!changeDisabled && request(normalized, 'change')"
          />
        </div>
        <Button
          size="sm"
          :disabled="changeDisabled"
          data-testid="tld-change"
          @click="request(normalized, 'change')"
        >
          <Spinner v-if="busy === 'change'" class="size-4" />
          {{ $t("settings.tld.change") }}
        </Button>
        <Button
          size="sm"
          variant="outline"
          :disabled="resetDisabled"
          data-testid="tld-reset"
          @click="request(DEFAULT_TLD, 'reset')"
        >
          <Spinner v-if="busy === 'reset'" class="size-4" />
          <RotateCcw v-else />
          {{ $t("settings.tld.reset") }}
        </Button>
      </template>
    </SettingRow>
    <div class="space-y-2 px-[18px] py-2.5">
      <p
        v-if="!supported"
        class="text-[12.5px] text-muted-foreground"
        data-testid="tld-unsupported"
      >
        {{ $t("settings.tld.unsupported") }}
      </p>
      <p
        v-else-if="gated"
        class="flex min-w-0 items-center gap-2 text-[12.5px] text-muted-foreground"
        data-testid="tld-gated"
      >
        <Lock class="size-3.5 shrink-0 text-brand" aria-hidden="true" />
        {{ $t("settings.tld.gated") }}
        <RouterLink
          to="/doctor"
          class="inline-flex items-center gap-1 font-medium text-brand hover:underline"
        >
          {{ $t("settings.general.ports.openDoctor") }} <ArrowRight class="size-3.5" />
        </RouterLink>
      </p>
      <p class="flex items-start gap-2 text-[12.5px] text-muted-foreground" data-testid="tld-warning">
        <TriangleAlert class="mt-0.5 size-3.5 shrink-0 text-warning" aria-hidden="true" />
        {{ $t("settings.tld.warning") }}
      </p>
      <p v-if="error" class="text-[12.5px] text-destructive" data-testid="tld-error">
        {{ error }}
      </p>
    </div>
  </SettingsGroup>

  <DialogFrame
    v-model:open="confirmOpen"
    :title="$t('settings.tld.confirmTitle', { tld: `.${pending ?? ''}` })"
    width="md"
  >
    <p class="text-[13px] text-muted-foreground">
      {{ $t("settings.tld.confirmBody", { tld: `.${pending ?? ""}`, current: `.${current}` }) }}
    </p>
    <p class="mt-3 text-[13px] text-muted-foreground">{{ $t("settings.tld.warning") }}</p>
    <template #footer>
      <Button variant="outline" @click="confirmOpen = false">{{ $t("common.cancel") }}</Button>
      <Button data-testid="tld-confirm" @click="confirm">{{ $t("settings.tld.confirm") }}</Button>
    </template>
  </DialogFrame>
</template>
