<script setup lang="ts">
import { ref, watch } from "vue";

import Spinner from "@/components/ui/Spinner.vue";
import { qrSvg } from "@/ipc/client";
import { cn } from "@/lib/utils";

/**
 * A scannable QR code for `text` (a LAN or share URL). The bridge renders the
 * SVG with the same crate as the CLI, so this component holds no QR logic.
 * It always draws black on white, whatever the theme, because phone cameras
 * read dark-on-light codes most reliably.
 */
const props = defineProps<{ text: string; class?: string }>();

const svg = ref<string | null>(null);
const failed = ref(false);

watch(
  () => props.text,
  async (text) => {
    svg.value = null;
    failed.value = false;
    try {
      const markup = await qrSvg(text);
      if (text === props.text) svg.value = markup;
    } catch {
      if (text === props.text) failed.value = true;
    }
  },
  { immediate: true },
);
</script>

<template>
  <div
    :class="cn('grid size-40 shrink-0 place-items-center overflow-hidden rounded-md border bg-white', props.class)"
    role="img"
    :aria-label="$t('ui.qrCode', { text })"
    data-testid="qr-code"
  >
    <!-- eslint-disable-next-line vue/no-v-html -->
    <div v-if="svg" class="size-full [&>svg]:size-full" v-html="svg" />
    <span v-else-if="failed" class="px-2 text-center text-xs text-muted-foreground">{{ $t("ui.qrFailed") }}</span>
    <Spinner v-else class="size-4 text-muted-foreground" />
  </div>
</template>
