<script setup lang="ts">
import { Plus, Search, Star, X } from "lucide-vue-next";
import {
  ComboboxAnchor,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxGroup,
  ComboboxInput,
  ComboboxItem,
  ComboboxLabel,
  ComboboxPortal,
  ComboboxRoot,
  ComboboxTrigger,
  ComboboxViewport,
} from "reka-ui";
import { computed, nextTick, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import type { InsightsBusy } from "@/composables/useInsights";
import type { SiteEntry } from "@/ipc/types";
import { sitePickerGroups } from "@/lib/insights";
import { frameworkLabel } from "@/lib/sites";
import { siteHost } from "@/lib/siteUrl";
import { cn } from "@/lib/utils";

/**
 * The Insights site bar under the page header: a scrollable tab per recording
 * or paused site (paused ones have a grey dot), favourites first, then a "+"
 * tab whose searchable picker adds a site and starts recording it (sites that
 * already have a tab are greyed out). A tab's × stops recording and closes it.
 */
const props = defineProps<{
  sites: readonly SiteEntry[];
  site: string | null;
  tld: string;
  /** Lowercased names of the recording sites. */
  recordingSites: readonly string[];
  /** Lowercased names of the paused sites, which keep their tabs. */
  pausedSites: readonly string[];
  busy: InsightsBusy;
}>();

const emit = defineEmits<{
  "update:site": [string];
  add: [string];
  /** Stop recording a site; `next` is the tab to open if it was the open one. */
  remove: [name: string, next: string | null];
}>();

const { t } = useI18n();

const ordered = computed(() => {
  const { favourites, others } = sitePickerGroups(props.sites);
  return [...favourites, ...others];
});
const tabs = computed(() => ordered.value.filter(hasTab));
const groups = computed(() => {
  const { favourites, others } = sitePickerGroups(props.sites);
  return [
    { key: "favourites", label: t("insights.toolbar.favourites"), sites: favourites },
    {
      key: "others",
      label: favourites.length > 0 ? t("insights.toolbar.allSites") : t("insights.toolbar.sites"),
      sites: others,
    },
  ].filter((g) => g.sites.length > 0);
});

const strip = ref<HTMLElement | null>(null);
const pickerOpen = ref(false);

defineExpose({
  /** Open the "+" tab's site picker, e.g. from the empty state. */
  openPicker: () => {
    pickerOpen.value = true;
  },
});

watch(
  () => props.site,
  async (name) => {
    await nextTick();
    const tabsEls = [...(strip.value?.querySelectorAll<HTMLElement>("[data-site-tab]") ?? [])];
    const el = tabsEls.find((tab) => tab.dataset.siteTab === name);
    el?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  },
);

function tabTitle(s: SiteEntry): string {
  const base = `${siteHost(s, props.tld)} · ${sub(s)}`;
  return isRecording(s) ? base : `${base} · ${t("insights.toolbar.pausedSuffix")}`;
}

function sub(s: SiteEntry): string {
  return `${frameworkLabel(s)} · PHP ${s.php}`;
}

function isRecording(s: SiteEntry): boolean {
  return props.recordingSites.includes(s.name.toLowerCase());
}

function hasTab(s: SiteEntry): boolean {
  return isRecording(s) || props.pausedSites.includes(s.name.toLowerCase());
}

function close(name: string): void {
  const rest = tabs.value.filter((s) => s.name !== name);
  const at = tabs.value.findIndex((s) => s.name === name);
  const after = rest.find((s) => tabs.value.indexOf(s) > at);
  emit("remove", name, (after ?? rest[rest.length - 1])?.name ?? null);
}

function onPick(value: unknown): void {
  if (typeof value === "string") emit("add", value);
}
</script>

<template>
  <div class="flex min-w-0 items-center gap-3" data-testid="insights-toolbar">
    <div
      ref="strip"
      class="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto [scrollbar-width:thin]"
      role="tablist"
      :aria-label="$t('insights.toolbar.tabs')"
    >
      <div
        v-for="s in tabs"
        :key="s.name"
        :class="
          cn(
            'flex h-8 shrink-0 items-center rounded-[7px] border transition-colors',
            s.name === site
              ? 'border-border bg-accent text-foreground'
              : 'border-transparent text-muted-foreground hover:bg-accent/60 hover:text-foreground',
          )
        "
      >
        <button
          type="button"
          role="tab"
          :aria-selected="s.name === site"
          :title="tabTitle(s)"
          :class="
            cn(
              'flex h-full items-center gap-2 rounded-[7px] pl-2.5 font-mono text-[13px] focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring',
              s.name === site && 'font-semibold',
              'pr-1',
            )
          "
          :data-site-tab="s.name"
          @click="s.name !== site && emit('update:site', s.name)"
        >
          <span
            :class="cn('size-[7px] shrink-0 rounded-full', isRecording(s) ? 'bg-success' : 'bg-faint')"
            :aria-label="isRecording(s) ? $t('insights.toolbar.recording') : $t('insights.toolbar.paused')"
          />
          {{ s.name }}
          <Star v-if="s.favourite" class="size-3 shrink-0 fill-current text-warning" :aria-label="$t('insights.toolbar.favourite')" />
        </button>
        <button
          type="button"
          class="mr-1 grid size-5 place-items-center rounded text-muted-foreground transition-colors hover:bg-background/60 hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:opacity-50"
          :aria-label="$t('insights.toolbar.stop', { name: s.name })"
          :title="$t('insights.toolbar.stopTitle', { name: s.name })"
          :disabled="busy !== null"
          :data-close-tab="s.name"
          @click="close(s.name)"
        >
          <X class="size-3.5" aria-hidden="true" />
        </button>
      </div>

      <ComboboxRoot v-model:open="pickerOpen" :model-value="undefined" :ignore-filter="false" @update:model-value="onPick">
        <ComboboxAnchor as-child>
          <ComboboxTrigger
            :class="
              cn(
                'flex h-8 shrink-0 items-center gap-1.5 rounded-[7px] border border-dashed px-2 text-[13px] text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring',
                tabs.length === 0 && 'px-2.5',
              )
            "
            :disabled="busy !== null"
            :aria-label="$t('insights.toolbar.add')"
            :title="$t('insights.toolbar.addTitle')"
            data-testid="site-picker"
          >
            <Plus class="size-3.5 shrink-0" aria-hidden="true" />
            <span v-if="tabs.length === 0">{{ $t("insights.start.addSite") }}</span>
          </ComboboxTrigger>
        </ComboboxAnchor>

        <ComboboxPortal>
          <ComboboxContent
            position="popper"
            align="start"
            :side-offset="6"
            class="z-50 w-80 overflow-hidden rounded-[10px] border bg-popover text-popover-foreground shadow-md"
            data-testid="site-picker-menu"
          >
            <div class="flex items-center gap-2 border-b px-3">
              <Search class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
              <ComboboxInput
                auto-focus
                :placeholder="$t('insights.toolbar.search')"
                :aria-label="$t('insights.toolbar.search')"
                class="h-9 w-full bg-transparent text-sm outline-none placeholder:text-faint"
              />
            </div>
            <ComboboxEmpty class="px-3 py-5 text-center text-sm text-muted-foreground">
              {{ sites.length === 0 ? $t("insights.toolbar.noSites") : $t("insights.toolbar.noMatch") }}
            </ComboboxEmpty>
            <ComboboxViewport class="max-h-80 overflow-y-auto p-1.5">
              <ComboboxGroup v-for="g in groups" :key="g.key" :data-group="g.key">
                <ComboboxLabel
                  class="px-2 pb-1 pt-1.5 text-[10px] font-semibold uppercase tracking-[0.6px] text-faint"
                >
                  {{ g.label }}
                </ComboboxLabel>
                <ComboboxItem
                  v-for="s in g.sites"
                  :key="s.name"
                  :value="s.name"
                  :text-value="s.name"
                  :data-site="s.name"
                  :disabled="hasTab(s)"
                  class="flex cursor-pointer select-none items-center gap-2 rounded-md px-2 py-1.5 text-sm outline-none data-[disabled]:cursor-default data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground data-[disabled]:opacity-40"
                >
                  <span class="min-w-0 flex-1 truncate font-mono text-[13px]">{{ s.name }}</span>
                  <Star
                    v-if="s.favourite"
                    class="size-3 shrink-0 fill-current text-warning"
                    :aria-label="$t('insights.toolbar.favourite')"
                  />
                  <span class="shrink-0 text-xs text-faint">{{ sub(s) }}</span>
                </ComboboxItem>
              </ComboboxGroup>
            </ComboboxViewport>
          </ComboboxContent>
        </ComboboxPortal>
      </ComboboxRoot>
    </div>
  </div>
</template>
