<script setup lang="ts">
import { cn } from "@/lib/utils";

/**
 * A deliberately disabled stand-in for an action this platform can't do yet,
 * such as the elevation Fix where in-app elevation isn't available. Renders
 * greyed and non-interactive with the reason as a native tooltip, so the gap
 * reads as intentional rather than broken.
 */
withDefaults(
  defineProps<{
    /** Why it's disabled, shown on hover. */
    reason: string;
    /** Render as a small inline pill instead of a button-sized control. */
    pill?: boolean;
  }>(),
  {
    pill: false,
  },
);
</script>

<template>
  <span
    :title="reason"
    aria-disabled="true"
    :class="
      cn(
        'inline-flex cursor-not-allowed select-none items-center gap-1.5 rounded-md border border-dashed border-input text-muted-foreground opacity-70',
        pill ? 'px-2 py-0.5 text-xs' : 'h-8 px-3 text-xs font-medium',
      )
    "
  >
    <slot />
    <span class="rounded bg-muted px-1 text-[10px] uppercase tracking-wide"
      >{{ $t("comingSoon.badge") }}</span
    >
  </span>
</template>
