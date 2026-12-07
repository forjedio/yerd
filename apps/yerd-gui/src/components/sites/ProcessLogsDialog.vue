<script setup lang="ts">
import { RefreshCw } from "lucide-vue-next";
import { nextTick, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { useToast } from "@/composables/useToast";
import { IpcError, siteProcessLogs } from "@/ipc/client";

/**
 * The tail of one site process's log. It is read once when the dialog opens
 * and again on Refresh; it never polls, so an open dialog costs nothing.
 */
const props = defineProps<{
  open: boolean;
  site: string;
  /** The process name, or null while nothing is selected. */
  name: string | null;
}>();

const emit = defineEmits<{ "update:open": [boolean] }>();

const LINES = 200;

const { t } = useI18n();
const toast = useToast();
const lines = ref<string[]>([]);
const loading = ref(false);
const box = ref<HTMLElement | null>(null);

let generation = 0;

async function load(): Promise<void> {
  const name = props.name;
  if (!name) return;
  const gen = ++generation;
  loading.value = true;
  try {
    const next = await siteProcessLogs(props.site, name, LINES);
    if (gen !== generation) return;
    lines.value = next;
    await nextTick();
    if (box.value) box.value.scrollTop = box.value.scrollHeight;
  } catch (e) {
    if (gen === generation) toast.error(t("sites.processes.logsDialog.readFailed"), (e as IpcError).message);
  } finally {
    if (gen === generation) loading.value = false;
  }
}

watch(
  [() => props.open, () => props.site, () => props.name],
  ([open]) => {
    generation += 1;
    lines.value = [];
    loading.value = false;
    if (open) void load();
  },
  { immediate: true },
);
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('sites.processes.logsDialog.title', { name: name ?? '' })"
    width="xl"
    @update:open="emit('update:open', $event)"
  >
    <pre
      ref="box"
      data-testid="process-log"
      class="h-[min(24rem,50vh)] overflow-y-auto whitespace-pre-wrap break-all rounded-lg border bg-sidebar p-3.5 font-mono text-[11px] leading-[20px] text-muted-foreground"
    ><template v-if="lines.length"><span
      v-for="(line, i) in lines"
      :key="i"
      class="block"
    >{{ line || " " }}</span></template><span v-else class="text-faint">{{ loading ? $t("common.loading") : $t("sites.processes.logsDialog.empty") }}</span></pre>

    <template #footer-start>{{ $t("sites.processes.logsDialog.lastLines", { count: LINES }) }}</template>
    <template #footer>
      <Button variant="outline" :disabled="loading" data-testid="process-log-refresh" @click="load">
        <Spinner v-if="loading" class="size-4" />
        <RefreshCw v-else />
        {{ $t("common.refresh") }}
      </Button>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.close") }}</Button>
    </template>
  </DialogFrame>
</template>
