<script setup lang="ts">
import { computed } from "vue";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { TimelineMarker, TrackSegment } from "@/lib/insights";
import { cn } from "@/lib/utils";

/**
 * One timeline row's position inside the request: a faint line for the whole
 * request with end ticks, a start pip, and for a drawable duration a bar with
 * an end pip. Events without a duration get a hollow pip. The exact timing is
 * in the hover label, since sub-millisecond work can't show at this scale.
 * Optional `segments` draw colored bands instead, for a lifecycle phase
 * header's span. `focusable` puts the track in the tab order so its timing
 * label also opens from the keyboard. Needs a `TooltipProvider` ancestor.
 */
const props = defineProps<{
  marker: TimelineMarker | null;
  /** Background class for the pips and bar, e.g. `bg-warning`. */
  fill: string;
  /** Border class for the hollow pip, e.g. `border-warning`. */
  ring: string;
  label: string;
  /** The smaller variant for N+1 child rows. */
  small?: boolean;
  /** Colored bands, e.g. lifecycle phases, as fractions of the track. */
  segments?: readonly TrackSegment[];
  /** Reachable by Tab, for rows whose span is only in the label. */
  focusable?: boolean;
}>();

const pct = (f: number) => `${(f * 100).toFixed(2)}%`;
const pip = computed(() => (props.small ? "size-1" : "size-[5px]"));
const enabled = computed(() => !!(props.marker || props.segments?.length) && !!props.label);
</script>

<template>
  <Tooltip :disabled="!enabled">
    <TooltipTrigger as-child>
      <span
        :class="cn('relative block h-3', focusable && enabled && 'rounded-sm focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring')"
        :tabindex="focusable && enabled ? 0 : undefined"
        :aria-label="label || undefined"
        data-testid="timeline-track"
      >
        <span class="absolute inset-x-0 top-1/2 h-px -translate-y-1/2 bg-border" aria-hidden="true" />
        <span class="absolute left-0 top-1/2 h-2 w-px -translate-y-1/2 bg-border" aria-hidden="true" />
        <span class="absolute right-0 top-1/2 h-2 w-px -translate-y-1/2 bg-border" aria-hidden="true" />
        <span
          v-for="(seg, i) in segments ?? []"
          :key="i"
          :class="cn('absolute top-1/2 h-[5px] -translate-y-1/2', seg.fill)"
          :style="{ left: pct(seg.left), width: pct(seg.right - seg.left) }"
          data-marker="phase"
          aria-hidden="true"
        />
        <template v-if="marker">
          <span
            v-if="marker.kind === 'span'"
            :class="cn('absolute top-1/2 -translate-y-1/2 rounded-full', small ? 'h-0.5' : 'h-[3px]', fill)"
            :style="{ left: pct(marker.left), width: pct(marker.right - marker.left) }"
            data-marker="span"
            aria-hidden="true"
          />
          <span
            v-if="marker.kind === 'instant'"
            :class="cn('absolute top-1/2 size-[7px] -translate-x-1/2 -translate-y-1/2 rounded-full border-[1.5px] bg-card', ring)"
            :style="{ left: pct(marker.left) }"
            data-marker="instant"
            aria-hidden="true"
          />
          <template v-else>
            <span
              :class="cn('absolute top-1/2 -translate-x-1/2 -translate-y-1/2 rounded-full', pip, fill)"
              :style="{ left: pct(marker.left) }"
              data-marker="start"
              aria-hidden="true"
            />
            <span
              v-if="marker.kind === 'span'"
              :class="cn('absolute top-1/2 -translate-x-1/2 -translate-y-1/2 rounded-full', pip, fill)"
              :style="{ left: pct(marker.right) }"
              data-marker="end"
              aria-hidden="true"
            />
          </template>
        </template>
      </span>
    </TooltipTrigger>
    <TooltipContent side="top">{{ label }}</TooltipContent>
  </Tooltip>
</template>
