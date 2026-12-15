<script setup lang="ts">
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Pin, PinOff } from "lucide-vue-next";
import { onMounted, onUnmounted, ref } from "vue";
import { useI18n } from "vue-i18n";

import DumpsCapturePill from "@/components/dumps/DumpsCapturePill.vue";
import DumpsRequestDetail from "@/components/dumps/DumpsRequestDetail.vue";
import DumpsRequestList from "@/components/dumps/DumpsRequestList.vue";
import TitleBar from "@/components/TitleBar.vue";
import { useDaemon } from "@/composables/useDaemon";
import { useDumps } from "@/composables/useDumps";
import { INSIGHTS_SITE_EVENT, storedInsightsSite } from "@/composables/useInsights";
import { useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import { CATEGORY_CHIPS } from "@/lib/dumps";
import { registerViewActions } from "@/lib/shortcuts/useViewActions";
import { cn } from "@/lib/utils";

/**
 * The separate Dumps window (opened from the Insights Live feed, the tray, ⇧⌘D
 * and a site's menu): the Live feed's request list and detail, always side by
 * side, streaming while the window is hidden. It shows the site picked in
 * Insights, read from storage on open and then followed through the
 * `yerd:insights-site-changed` event (storage is re-read once the listener is
 * up, so a change in between isn't lost). The TLD for older extensions' host
 * form comes from the shared status store, polled slowly in this window so a
 * TLD change made in the main window reaches it too. The title bar carries the site, the
 * capture pill and pin on top; setup stays in the main window.
 */
const TLD_POLL_MS = 15_000;

const { t } = useI18n();
const toast = useToast();
const site = ref<string | null>(storedInsightsSite());
const daemon = useDaemon();
const tld = useTld();
const dumps = useDumps({ pollWhileHidden: true, follow: () => true, site: () => site.value, tld: () => tld.value });
const { busy, category, query, requests, selected, selectedKey, status, visible } = dumps;

let unlisten: UnlistenFn | null = null;
let disposed = false;

function followSite(next: string | null): void {
  if (next !== null && next !== site.value) {
    site.value = next;
    dumps.select(null);
  }
}

onMounted(async () => {
  daemon.start(TLD_POLL_MS);
  try {
    const off = await listen<string>(INSIGHTS_SITE_EVENT, ({ payload }) => {
      if (typeof payload === "string") followSite(payload);
    });
    if (disposed) off();
    else unlisten = off;
  } catch {
    unlisten = null;
  }
  followSite(storedInsightsSite());
});

onUnmounted(() => {
  daemon.stop();
  disposed = true;
  unlisten?.();
});

const alwaysOnTop = ref(false);
const detail = ref<InstanceType<typeof DumpsRequestDetail> | null>(null);

async function toggleAlwaysOnTop(): Promise<void> {
  const next = !alwaysOnTop.value;
  try {
    await getCurrentWindow().setAlwaysOnTop(next);
    alwaysOnTop.value = next;
  } catch (e) {
    toast.error(t("dumps.window.pinFailed"), String(e));
  }
}

function cycleCategory(delta: number): void {
  const i = CATEGORY_CHIPS.findIndex((c) => c.key === category.value);
  const next = CATEGORY_CHIPS[(i + delta + CATEGORY_CHIPS.length) % CATEGORY_CHIPS.length];
  if (next) category.value = next.key;
}

onUnmounted(
  registerViewActions({
    find: () => void detail.value?.openFilter(),
    refresh: () => void dumps.refresh(),
    prevTab: () => cycleCategory(-1),
    nextTab: () => cycleCategory(1),
  }),
);

const ICON_BUTTON =
  "flex size-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50";
</script>

<template>
  <div class="flex h-full w-full flex-col overflow-hidden bg-background text-foreground">
    <TitleBar :title="site ? `${$t('dumps.window.title')} · ${site}` : $t('dumps.window.title')">
      <template #actions>
        <DumpsCapturePill :status="status" compact />
        <button
          type="button"
          :class="cn(ICON_BUTTON, alwaysOnTop && 'bg-brand/15 text-brand hover:bg-brand/20 hover:text-brand')"
          :aria-pressed="alwaysOnTop"
          :aria-label="alwaysOnTop ? $t('dumps.window.unpin') : $t('dumps.window.pin')"
          :title="alwaysOnTop ? $t('dumps.window.unpin') : $t('dumps.window.pin')"
          @click="toggleAlwaysOnTop"
        >
          <PinOff v-if="alwaysOnTop" class="size-3.5" />
          <Pin v-else class="size-3.5" />
        </button>
      </template>
    </TitleBar>

    <div class="flex min-h-0 flex-1">
      <div class="flex w-[320px] shrink-0 flex-col border-r pl-4 pt-2.5">
        <DumpsRequestList
          class="flex-1"
          layout="list"
          :requests="visible"
          :total="requests.length"
          :selected="selectedKey"
          :status="status"
          :busy="busy"
          :query="query"
          :category="category"
          @select="dumps.select"
          @toggle-persist="dumps.setPersist"
          @clear="dumps.clear"
          @resume="dumps.setEnabled(true)"
          @clear-filter="dumps.clearFilter"
        />
      </div>

      <div class="min-w-0 flex-1 overflow-y-auto">
        <DumpsRequestDetail ref="detail" v-model:category="category" v-model:query="query" :request="selected" />
      </div>
    </div>
  </div>
</template>
