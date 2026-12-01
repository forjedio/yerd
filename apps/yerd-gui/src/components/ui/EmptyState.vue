<script setup lang="ts">
import type { Component } from "vue";

/**
 * The one empty-state surface: an icon, a title, an optional sentence, and a
 * slot for a call-to-action. Replaces the per-view hand-rolled "No X yet"
 * panels so every empty list reads the same and always invites the next action
 * rather than showing a blank table. Copy should be an invitation ("No sites
 * yet - park a folder to get started"), never an apology.
 *
 * By default it is a dashed-border panel for an empty list inside a page. With
 * `page` it fills its flex parent and centres itself, for a view whose whole
 * content area is empty.
 */
defineProps<{ icon?: Component; title: string; description?: string; page?: boolean }>();
</script>

<template>
  <div v-if="page" class="flex flex-1 items-center justify-center px-6 pb-16">
    <div class="flex max-w-md flex-col items-center text-center">
      <span v-if="icon" class="grid size-12 place-items-center rounded-xl bg-brand/15 text-brand">
        <component :is="icon" class="size-6" aria-hidden="true" />
      </span>
      <h3 class="mt-5 text-base font-semibold">{{ title }}</h3>
      <p v-if="description" class="mt-1.5 text-sm text-muted-foreground">{{ description }}</p>
      <div v-if="$slots.default" class="mt-5"><slot /></div>
    </div>
  </div>
  <div
    v-else
    class="flex flex-col items-center justify-center gap-3 rounded-lg border border-dashed px-6 py-10 text-center"
  >
    <component :is="icon" v-if="icon" class="size-7 text-muted-foreground" />
    <div>
      <p class="text-sm font-medium">{{ title }}</p>
      <p
        v-if="description"
        class="mx-auto mt-1 max-w-sm text-sm text-muted-foreground"
      >
        {{ description }}
      </p>
    </div>
    <div v-if="$slots.default" class="mt-1"><slot /></div>
  </div>
</template>
