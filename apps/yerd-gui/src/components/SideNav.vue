<script setup lang="ts">
import type { Component } from "vue";
import { computed, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import {
  ArrowLeftRight,
  CodeXml,
  Database,
  Gauge,
  Globe,
  Hexagon,
  Inbox,
  LayoutDashboard,
  Settings,
  Share2,
  Stethoscope,
  Wifi,
  Wrench,
} from "lucide-vue-next";

import NavLink from "@/components/NavLink.vue";
import OperationsIndicator from "@/components/OperationsIndicator.vue";
import TitleBar from "@/components/TitleBar.vue";
import { useDaemon } from "@/composables/useDaemon";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { useResource } from "@/composables/useResource";
import { cachedUpdateStatus, insightsStatus, showMailsWindow } from "@/ipc/client";
import { needsElevation } from "@/lib/elevation";
import logoUrl from "@/assets/logo.svg";

// The main window's full-height sidebar, laid out from the "Yerd App" draft.
// Top: the window controls (TitleBar's sidebar variant, so they share its drag
// region and zoom handling) with the brand block and a live daemon status line
// in its slot. Then one flat list of views with no section headings, and
// Doctor + Settings pinned at the bottom. Icons are monochrome - see NavLink.
//
// Badges: Sites shows the parked + linked count; PHP, Node and Tooling their
// update counts; Mail its unread count (clicking the pill opens the viewer); LAN an "on"
// pill while LAN mode is on; Share the shared-site count; Insights its
// open-issue count; Doctor an amber dot when an OS
// privilege is unelevated; Settings a 1 when a Yerd update is available.
type Item = {
  to: string;
  label: string;
  icon: Component;
  badge?: number;
  onBadgeClick?: () => void;
  badgeTitle?: string;
  updateBadge?: boolean;
  state?: "on" | "off";
  warn?: boolean;
  warnTitle?: string;
};

const { t } = useI18n();
const { connected, unreachable, report } = useDaemon();
const { isMac } = usePlatform();
const siteCount = computed(() =>
  report.value ? report.value.sites.parked + report.value.sites.linked : 0,
);
const unread = computed(() => report.value?.mail?.unread ?? 0);
const sharedSites = computed(() => report.value?.shared_sites ?? 0);
const nodeUpdates = computed(() => report.value?.node_updates ?? 0);
const toolUpdates = computed(() => report.value?.tool_updates ?? 0);
const serviceUpdates = computed(() => report.value?.service_updates ?? 0);
const phpUpdates = computed(
  () => report.value?.php?.filter((p) => p.update_available).length ?? 0,
);
const daemonVersion = computed(() => report.value?.daemon_version ?? "");
// The daemon reports `lan_ip` only while LAN mode is saved on and a LAN address
// was found at startup, so the badge means "reachable on the LAN". It can differ
// from the LAN page's switch, which follows the running daemon, after a failed
// restart or when no address was found.
const lanOn = computed(() => report.value?.lan_ip != null);

// Insights' open-issue count has no field on the status report, so it is
// re-read on every status tick from the daemon's running per-site sets.
const { data: insights, refresh: refreshInsights } = useResource(
  "insights-status",
  insightsStatus,
  { immediate: false },
);
watch(
  report,
  (r) => {
    if (r) void refreshInsights();
  },
  { immediate: true },
);
const openIssues = computed(() => (report.value ? (insights.value?.open_issues ?? 0) : 0));

// Yerd self-update: the daemon's last stored check (no network). Shows a 1 when
// an update is available on the current track, nothing when up to date.
const yerdUpdate = ref(0);

const unelevated = computed(() =>
  report.value ? needsElevation(report.value, isMac.value) : false,
);

onMounted(() => {
  void loadPlatform();
  cachedUpdateStatus()
    .then((s) => (yerdUpdate.value = s.available ? 1 : 0))
    .catch(() => {});
});

const items = computed<Item[]>(() => [
  { to: "/overview", label: t("nav.overview"), icon: LayoutDashboard },
  { to: "/sites", label: t("nav.sites"), icon: Globe, badge: siteCount.value },
  { to: "/proxies", label: t("nav.proxies"), icon: ArrowLeftRight },
  { to: "/php", label: t("nav.php"), icon: CodeXml, badge: phpUpdates.value, updateBadge: true },
  {
    to: "/node",
    label: t("nav.node"),
    icon: Hexagon,
    badge: nodeUpdates.value,
    updateBadge: true,
  },
  {
    to: "/tooling",
    label: t("nav.tooling"),
    icon: Wrench,
    badge: toolUpdates.value,
    updateBadge: true,
  },
  {
    to: "/services",
    label: t("nav.services"),
    icon: Database,
    badge: serviceUpdates.value,
    updateBadge: true,
  },
  {
    to: "/mail",
    label: t("nav.mail"),
    icon: Inbox,
    badge: unread.value,
    onBadgeClick: () => void showMailsWindow(),
    badgeTitle: t("sideNav.openMailViewer"),
  },
  { to: "/insights", label: t("nav.insights"), icon: Gauge, badge: openIssues.value },
  { to: "/lan", label: t("nav.lan"), icon: Wifi, state: lanOn.value ? "on" : undefined },
  { to: "/integrations", label: t("nav.share"), icon: Share2, badge: sharedSites.value },
]);

const pinned = computed<Item[]>(() => [
  {
    to: "/doctor",
    label: t("nav.doctor"),
    icon: Stethoscope,
    warn: unelevated.value,
    warnTitle: t("sideNav.needsElevation"),
  },
  {
    to: "/general",
    label: t("nav.settings"),
    icon: Settings,
    badge: yerdUpdate.value,
    badgeTitle: t("sideNav.updateAvailable"),
    updateBadge: true,
  },
]);
</script>

<template>
  <nav class="flex h-full w-[232px] shrink-0 flex-col border-r bg-sidebar">
    <TitleBar variant="sidebar">
      <div class="flex items-center gap-3 px-[18px] pt-1">
        <img :src="logoUrl" alt="" class="size-8 shrink-0 rounded-lg shadow-sm" />
        <div class="flex min-w-0 flex-col gap-1">
          <div class="flex min-w-0 items-center gap-2">
            <p class="font-display text-[15px] font-normal leading-none tracking-[0.6px]">YERD</p>
            <span
              v-if="connected === true && daemonVersion"
              class="truncate rounded-[4px] border px-1 py-[2px] font-mono text-[10px] leading-none text-faint"
              data-testid="daemon-version"
              >v{{ daemonVersion }}</span
            >
          </div>
          <p
            class="flex min-w-0 items-center gap-1.5 text-xs leading-none"
            :class="unreachable ? 'text-destructive' : 'text-muted-foreground'"
            data-testid="daemon-status"
          >
            <span
              class="size-1.5 shrink-0 rounded-full"
              :class="
                connected === true
                  ? 'bg-success'
                  : unreachable
                    ? 'bg-destructive'
                    : 'bg-muted-foreground'
              "
              aria-hidden="true"
            />
            <span v-if="connected === true" class="truncate">{{ $t("common.running") }}</span>
            <span v-else-if="unreachable" class="truncate">{{ $t("sideNav.unreachable") }}</span>
            <span v-else class="truncate">{{ $t("sideNav.connecting") }}</span>
          </p>
        </div>
      </div>
    </TitleBar>

    <!-- Scrolls on very short windows; shows the app's slim scrollbar (styled in
         style.css) only when the items overflow. -->
    <div class="scrollbar-slim mt-6 flex-1 overflow-y-auto px-2.5">
      <ul class="flex flex-col gap-0.5" data-testid="nav-main">
        <li v-for="item in items" :key="item.to">
          <NavLink v-bind="item" />
        </li>
      </ul>
    </div>

    <div class="px-2.5 pb-3 pt-2">
      <OperationsIndicator class="px-2.5" />
      <ul class="flex flex-col gap-0.5" data-testid="nav-pinned">
        <li v-for="item in pinned" :key="item.to">
          <NavLink v-bind="item" />
        </li>
      </ul>
    </div>
  </nav>
</template>
