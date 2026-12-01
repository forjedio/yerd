<script setup lang="ts">
import { Activity, Play, Plus } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { InsightsBusy } from "@/composables/useInsights";

/**
 * What Insights shows when the open site isn't recorded and has no data. With
 * no tabs at all it says nothing is being recorded and points at the bar's
 * "+ Add a site"; with other tabs open it offers to record the open site.
 */
defineProps<{
  /** The open site's domain, e.g. `acme.test`, or null. */
  domain: string | null;
  /** Whether any site has a tab (recording or paused). */
  hasTabs: boolean;
  busy: InsightsBusy;
}>();

const emit = defineEmits<{ add: []; record: [] }>();
</script>

<template>
  <div class="flex flex-1 items-center justify-center px-6 pb-16" data-testid="start-recording">
    <div class="flex max-w-md flex-col items-center text-center">
      <span class="grid size-12 place-items-center rounded-xl bg-brand/15 text-brand">
        <Activity class="size-6" aria-hidden="true" />
      </span>
      <template v-if="!hasTabs || !domain">
        <h3 class="mt-5 text-base font-semibold">No sites are being recorded</h3>
        <p class="mt-1.5 text-sm text-muted-foreground">
          Add a site to time every request it serves and flag query problems like N+1s. Recording is per site, so
          the others are unaffected.
        </p>
        <Button class="mt-5" :disabled="busy !== null" data-testid="start-add-site" @click="emit('add')">
          <Plus />
          Add a site
        </Button>
        <p class="mt-3 text-xs text-faint">Or use <span class="font-medium text-muted-foreground">+ Add a site</span> in the bar above.</p>
      </template>
      <template v-else>
        <h3 class="mt-5 text-base font-semibold">
          <span class="font-mono">{{ domain }}</span> isn't being recorded
        </h3>
        <p class="mt-1.5 text-sm text-muted-foreground">
          Start recording to time its requests and flag query problems like N+1s, or switch to one of the tabs above.
        </p>
        <Button class="mt-5" :disabled="busy !== null" data-testid="start-recording-button" @click="emit('record')">
          <Spinner v-if="busy === 'enabled'" class="text-current" />
          <Play v-else />
          Start recording
        </Button>
      </template>
    </div>
  </div>
</template>
