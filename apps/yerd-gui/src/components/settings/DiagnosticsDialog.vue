<script setup lang="ts">
import { Copy } from "lucide-vue-next";
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import { useToast } from "@/composables/useToast";
import { getDiagnostics, IpcError } from "@/ipc/client";
import { copyWithToast } from "@/lib/toastActions";

/**
 * The diagnostics snapshot from About ▸ Troubleshooting, gathered fresh each
 * time the dialog opens, to copy into a bug report.
 */
const props = defineProps<{ open: boolean }>();

const emit = defineEmits<{ "update:open": [boolean] }>();

const { t } = useI18n();
const toast = useToast();
const diagText = ref("");
const diagLoading = ref(false);

async function load(): Promise<void> {
  diagLoading.value = true;
  diagText.value = "";
  try {
    diagText.value = await getDiagnostics();
  } catch (e) {
    toast.error(t("settings.diagnostics.loadFailed"), (e as IpcError).message);
    diagText.value = "";
  } finally {
    diagLoading.value = false;
  }
}

watch(
  () => props.open,
  (open) => {
    if (open) void load();
  },
  { immediate: true },
);

async function copyDiagnostics(): Promise<void> {
  await copyWithToast(diagText.value, {
    title: t("daemon.diagnostics.copiedTitle"),
    detail: t("daemon.diagnostics.copiedDetail"),
  });
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('settings.diagnostics.title')"
    width="xl"
    @update:open="emit('update:open', $event)"
  >
    <p class="mb-3 text-[13px] text-muted-foreground">
      {{ $t("settings.diagnostics.intro") }}
    </p>
    <pre
      data-testid="diagnostics"
      class="h-[min(32rem,65vh)] overflow-auto whitespace-pre-wrap break-all rounded-lg border bg-sidebar p-3.5 font-mono text-[11px] leading-[20px] text-muted-foreground"
    ><span v-if="diagLoading || !diagText" class="text-faint">{{ diagLoading ? $t("settings.diagnostics.gathering") : $t("settings.diagnostics.empty") }}</span><template v-else>{{ diagText }}</template></pre>

    <template #footer>
      <Button
        variant="outline"
        :disabled="diagLoading || !diagText"
        @click="copyDiagnostics"
      >
        <Copy /> {{ $t("common.copy") }}
      </Button>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.close") }}</Button>
    </template>
  </DialogFrame>
</template>
