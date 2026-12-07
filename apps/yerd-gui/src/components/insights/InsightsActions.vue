<script setup lang="ts">
import { Pause, Play, SlidersHorizontal, Trash2 } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { InsightsBusy } from "@/composables/useInsights";
import type { InsightsRange } from "@/ipc/types";
import { isRange, RANGE_OPTIONS } from "@/lib/insights";
import { cn } from "@/lib/utils";

/**
 * The Insights controls in the page header: the 5m / 1h / 24h range, pause
 * and resume recording for the open site (its tab and data stay), clear and
 * the settings dialog.
 */
defineProps<{
  site: string | null;
  /** Whether the open site has a tab: recording or paused. */
  tracked: boolean;
  range: InsightsRange;
  paused: boolean;
  busy: InsightsBusy;
}>();

const emit = defineEmits<{
  "update:range": [InsightsRange];
  togglePause: [];
  clear: [];
  settings: [];
}>();

function onRange(v: string): void {
  if (isRange(v)) emit("update:range", v);
}
</script>

<template>
  <div class="flex items-center gap-2" data-testid="insights-actions">
    <SegmentedControl
      :model-value="range"
      :options="RANGE_OPTIONS"
      variant="plain"
      :aria-label="$t('insights.actions.range')"
      @update:model-value="onRange"
    />
    <Button
      variant="outline"
      size="icon"
      :class="cn('size-8', paused && 'border-brand/45 bg-brand/[0.14] text-brand')"
      :aria-pressed="paused"
      :aria-label="paused ? $t('insights.actions.resume') : $t('insights.actions.pause')"
      :title="paused ? $t('insights.actions.resumeTitle') : $t('insights.actions.pauseTitle')"
      :disabled="!tracked || busy !== null"
      data-testid="pause"
      @click="emit('togglePause')"
    >
      <Play v-if="paused" />
      <Pause v-else />
    </Button>
    <Button
      variant="outline"
      size="icon"
      class="size-8"
      :disabled="!site || busy === 'clear'"
      :aria-label="$t('insights.actions.clear')"
      :title="$t('insights.actions.clearTitle')"
      data-testid="clear"
      @click="emit('clear')"
    >
      <Spinner v-if="busy === 'clear'" />
      <Trash2 v-else />
    </Button>
    <Button
      variant="outline"
      size="icon"
      class="size-8"
      :aria-label="$t('insights.actions.settings')"
      :title="$t('insights.actions.settingsTitle')"
      data-testid="settings"
      @click="emit('settings')"
    >
      <SlidersHorizontal />
    </Button>
  </div>
</template>
