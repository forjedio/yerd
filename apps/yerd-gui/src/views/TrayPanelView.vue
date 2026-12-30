<script setup lang="ts">
import { Code, ExternalLink, FolderOpen, SquareTerminal, Star } from "lucide-vue-next";
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { usePoll } from "@/composables/usePoll";
import { openSiteInEditor } from "@/composables/useSiteEditor";
import {
  hideTrayPanel,
  listSites,
  openInBrowser,
  openMainFromPanel,
  openPath,
  setSiteFavourite,
  status,
} from "@/ipc/client";
import type { SiteEntry } from "@/ipc/types";
import { openTerminalAt } from "@/lib/externalAppChoice";
import { siteHost, siteUrl } from "@/lib/siteUrl";
import { toastOnError } from "@/lib/toastActions";
import {
  buildJumpList,
  flatJumpList,
  healthStrip,
  loadRecent,
  rememberRecent,
  type HealthStrip,
  type JumpGroup,
} from "@/lib/trayPanel";
import { cn } from "@/lib/utils";

/**
 * The tray quick panel (the `tray-panel` window): a filterable site jump list
 * with per-site actions, a one-line health strip and a way into the main
 * window. Every action is a thin call to an existing client wrapper; the native
 * side hides the window on blur, and `usePoll` pauses while it is hidden.
 */

const { t } = useI18n();
const { home } = usePlatform();
const { data, error, refresh } = usePoll(() => Promise.all([status(), listSites()]));

const query = ref("");
const selected = ref(0);
const recent = ref<string[]>(loadRecent());
const input = ref<HTMLInputElement | null>(null);
const list = ref<HTMLElement | null>(null);

const daemonDown = computed(() => error.value?.unreachable === true);
const loading = computed(() => data.value === null && error.value === null);
const failed = computed(() => data.value === null && error.value !== null && !daemonDown.value);
const report = computed(() => data.value?.[0] ?? null);
const sites = computed(() => (daemonDown.value ? [] : (data.value?.[1] ?? [])));
const tld = computed(() => report.value?.tld ?? "test");
const groups = computed(() =>
  buildJumpList(sites.value, recent.value, query.value, tld.value, home.value),
);
const flat = computed(() => flatJumpList(groups.value));
const strip = computed(() => healthStrip(daemonDown.value ? null : report.value));

const DOT_TONES: Record<HealthStrip["tone"], string> = {
  ok: "bg-success",
  warn: "bg-warning",
  bad: "bg-destructive",
  down: "bg-muted-foreground",
};

watch(query, () => {
  selected.value = 0;
});

watch(
  () => flat.value.length,
  (length) => {
    if (selected.value > length - 1) selected.value = Math.max(0, length - 1);
  },
);

function groupLabel(key: JumpGroup["key"]): string {
  if (key === "favourites") return t("trayPanel.groups.favourites");
  if (key === "recent") return t("trayPanel.groups.recent");
  return t("trayPanel.groups.sites");
}

function hide(): Promise<void> {
  return hideTrayPanel().catch(() => undefined);
}

function openMain(route?: string): Promise<void> {
  return openMainFromPanel(route).catch(() => undefined);
}

async function openSite(site: SiteEntry): Promise<void> {
  const ok = await toastOnError(t("sites.inspector.openSiteFailed"), () =>
    openInBrowser(siteUrl(site, report.value)),
  );
  if (!ok) return;
  recent.value = rememberRecent(recent.value, site.name);
  await hide();
}

async function openEditor(site: SiteEntry): Promise<void> {
  if (await openSiteInEditor(site.name)) recent.value = rememberRecent(recent.value, site.name);
}

/** The panel is hidden explicitly only when the preferred terminal opened.
 *  After a fallback it is left to the native blur handler, which usually hides
 *  it once the fallback terminal takes focus, so the toast may not stay in
 *  view; Settings' "(not installed)" marker is the lasting signal. */
async function openTerminal(site: SiteEntry): Promise<void> {
  const outcome = await openTerminalAt(site.document_root, t("sites.inspector.openTerminalFailed"));
  if (!outcome) return;
  recent.value = rememberRecent(recent.value, site.name);
  if (!outcome.missing) await hide();
}

async function reveal(site: SiteEntry): Promise<void> {
  await toastOnError(t("sites.inspector.revealFailed"), () => openPath(site.document_root));
}

async function toggleFavourite(site: SiteEntry): Promise<void> {
  const ok = await toastOnError(t("overview.favourites.toggleFailed"), () =>
    setSiteFavourite(site.name, site.favourite !== true),
  );
  if (ok) await refresh();
}

/** Scroll the highlighted row into view within the list (a no-op where the
 *  DOM lacks `scrollIntoView`, as in jsdom). */
function revealSelected(): void {
  const row = list.value?.querySelector<HTMLElement>('[aria-selected="true"]');
  if (typeof row?.scrollIntoView === "function") row.scrollIntoView({ block: "nearest" });
}

function move(step: number): void {
  const length = flat.value.length;
  if (length === 0) return;
  selected.value = (selected.value + step + length) % length;
  void nextTick(revealSelected);
}

function onKey(e: KeyboardEvent): void {
  if (e.key === "ArrowDown") {
    e.preventDefault();
    move(1);
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    move(-1);
  } else if (e.key === "Enter") {
    e.preventDefault();
    const site = flat.value[selected.value];
    if (site) void openSite(site);
  }
}

function onShow(): void {
  query.value = "";
  selected.value = 0;
  input.value?.focus();
  void refresh();
}

onMounted(() => {
  void loadPlatform();
  input.value?.focus();
  window.addEventListener("focus", onShow);
});

onUnmounted(() => {
  window.removeEventListener("focus", onShow);
});
</script>

<template>
  <div
    class="flex h-full w-full flex-col overflow-hidden rounded-[10px] border bg-background"
    @keydown.esc.prevent="hide()"
  >
    <input
      ref="input"
      v-model="query"
      type="text"
      data-testid="tray-filter"
      :placeholder="t('trayPanel.filterPlaceholder')"
      class="w-full shrink-0 border-b bg-transparent px-4 py-3 text-sm outline-none placeholder:text-muted-foreground"
      @keydown="onKey"
    />
    <div ref="list" class="min-h-0 flex-1 overflow-auto p-1">
      <template v-for="group in groups" :key="group.key">
        <p
          class="px-3 pb-1 pt-2 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground/70"
        >
          {{ groupLabel(group.key) }}
        </p>
        <ul>
          <li
            v-for="site in group.sites"
            :key="site.name"
            :data-site="site.name"
            :aria-selected="site === flat[selected]"
            :class="
              cn(
                'flex items-center gap-1 rounded-md px-2 py-1 text-sm',
                site === flat[selected] && 'bg-muted',
              )
            "
            @mousemove="selected = flat.indexOf(site)"
          >
            <button
              type="button"
              class="min-w-0 flex-1 truncate px-1 py-1 text-left"
              :title="t('trayPanel.actions.open')"
              @click="openSite(site)"
            >
              {{ siteHost(site, tld) }}
            </button>
            <button
              type="button"
              class="rounded p-1 text-muted-foreground hover:bg-accent hover:text-foreground"
              data-action="open"
              :aria-label="t('trayPanel.actions.open')"
              :title="t('trayPanel.actions.open')"
              @click="openSite(site)"
            >
              <ExternalLink class="size-3.5" />
            </button>
            <button
              type="button"
              class="rounded p-1 text-muted-foreground hover:bg-accent hover:text-foreground"
              data-action="editor"
              :aria-label="t('trayPanel.actions.editor')"
              :title="t('trayPanel.actions.editor')"
              @click="openEditor(site)"
            >
              <Code class="size-3.5" />
            </button>
            <button
              type="button"
              class="rounded p-1 text-muted-foreground hover:bg-accent hover:text-foreground"
              data-action="terminal"
              :aria-label="t('trayPanel.actions.terminal')"
              :title="t('trayPanel.actions.terminal')"
              @click="openTerminal(site)"
            >
              <SquareTerminal class="size-3.5" />
            </button>
            <button
              type="button"
              class="rounded p-1 text-muted-foreground hover:bg-accent hover:text-foreground"
              data-action="reveal"
              :aria-label="t('trayPanel.actions.reveal')"
              :title="t('trayPanel.actions.reveal')"
              @click="reveal(site)"
            >
              <FolderOpen class="size-3.5" />
            </button>
            <button
              type="button"
              class="rounded p-1 text-muted-foreground hover:bg-accent hover:text-foreground"
              data-action="favourite"
              :aria-label="
                site.favourite ? t('trayPanel.actions.unfavourite') : t('trayPanel.actions.favourite')
              "
              :title="
                site.favourite ? t('trayPanel.actions.unfavourite') : t('trayPanel.actions.favourite')
              "
              @click="toggleFavourite(site)"
            >
              <Star :class="cn('size-3.5', site.favourite && 'fill-current text-warning')" />
            </button>
          </li>
        </ul>
      </template>
      <div
        v-if="loading"
        data-testid="tray-loading"
        class="flex items-center gap-2 px-3 py-2 text-sm text-muted-foreground"
      >
        <Spinner class="size-4" />
        {{ t("common.loading") }}
      </div>
      <p
        v-else-if="failed"
        data-testid="tray-load-failed"
        class="px-3 py-2 text-sm text-muted-foreground"
      >
        {{ t("trayPanel.loadFailed") }}
      </p>
      <p
        v-else-if="!daemonDown && flat.length === 0"
        class="px-3 py-2 text-sm text-muted-foreground"
      >
        {{ sites.length === 0 ? t("trayPanel.noSites") : t("trayPanel.empty") }}
      </p>
    </div>
    <div class="flex shrink-0 items-center gap-2 border-t px-3 py-2">
      <div
        v-if="loading"
        class="flex min-w-0 flex-1 items-center px-1 py-1 text-xs text-muted-foreground"
      >
        {{ t("common.loading") }}
      </div>
      <div v-else-if="failed" class="flex-1" />
      <button
        v-else
        type="button"
        data-testid="tray-health"
        class="flex min-w-0 flex-1 items-center gap-2 rounded px-1 py-1 text-left text-xs text-muted-foreground hover:text-foreground"
        :data-tone="strip.tone"
        @click="openMain(strip.to)"
      >
        <span :class="cn('size-2 shrink-0 rounded-full', DOT_TONES[strip.tone])" aria-hidden="true" />
        <span class="truncate">{{ strip.text }}</span>
      </button>
      <Button size="sm" variant="outline" data-testid="tray-dashboard" @click="openMain()">
        {{ t("trayPanel.openDashboard") }}
      </Button>
    </div>
  </div>
</template>
