<script setup lang="ts">
import { ArrowDown, ArrowUp } from "lucide-vue-next";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";

import { CARD } from "@/components/ui/styles";
import type { RoutesTab } from "@/composables/useInsights";
import type { InsightsQuery, InsightsRequestSummary, InsightsRoute } from "@/ipc/types";
import { TAG } from "@/lib/dumps";
import {
  type ColumnSort,
  durationTone,
  formatClock,
  formatCount,
  formatMs,
  INSIGHTS_TOP_ROWS,
  issueLabel,
  methodTone,
  nextSort,
  QUERY_SORT,
  type QuerySortKey,
  REQUEST_SORT,
  type RequestSortKey,
  ROUTE_SORT,
  type RouteSortKey,
  sortButtonLabel,
  sortRows,
  statusTone,
  TONE_TEXT,
} from "@/lib/insights";
import { CHIP_TONE, cn } from "@/lib/utils";

/**
 * The Overview's bottom panel: Routes, the slowest ten
 * Requests, and Queries (fingerprints by total time). Each table sorts by
 * clicking a header; Routes start in route order, A to Z.
 * A request row opens its drill-in.
 */
const props = defineProps<{
  routes: readonly InsightsRoute[];
  queries: readonly InsightsQuery[];
  slowest: readonly InsightsRequestSummary[];
}>();

const tab = defineModel<RoutesTab>("tab", { required: true });

const emit = defineEmits<{ open: [request: InsightsRequestSummary] }>();

const { t } = useI18n();

const TABS = computed<{ key: RoutesTab; label: string }[]>(() => [
  { key: "routes", label: t("insights.routes.routes") },
  { key: "requests", label: t("insights.kpi.requests") },
  { key: "queries", label: t("insights.timelineChip.query") },
]);

const ROUTE_HEADS = computed<{ key: RouteSortKey; label: string; title?: string; end?: boolean }[]>(() => [
  { key: "method", label: t("insights.col.method") },
  { key: "route", label: t("insights.col.route") },
  { key: "requests", label: t("insights.kpi.requests"), end: true },
  { key: "latency", label: t("insights.col.latency"), title: t("insights.col.latencyTitle"), end: true },
  { key: "queries", label: t("insights.timelineChip.query"), title: t("insights.col.queriesTitle"), end: true },
  { key: "share", label: t("insights.col.share"), title: t("insights.col.shareTitle") },
]);

const REQUEST_HEADS = computed<{ key: RequestSortKey; label: string }[]>(() => [
  { key: "status", label: t("insights.col.status") },
  { key: "time", label: t("insights.col.time") },
  { key: "queries", label: t("insights.timelineChip.query") },
]);

const QUERY_HEADS = computed<{ key: QuerySortKey; label: string }[]>(() => [
  { key: "runs", label: t("insights.col.runs") },
  { key: "total", label: t("insights.col.total") },
  { key: "mean", label: t("insights.col.mean") },
]);

const routeSort = ref<ColumnSort<RouteSortKey>>({ key: "route", dir: "asc" });
const requestSort = ref<ColumnSort<RequestSortKey>>({ key: "time", dir: "desc" });
const querySort = ref<ColumnSort<QuerySortKey>>({ key: "total", dir: "desc" });

const sortedRoutes = computed(() => sortRows(props.routes, ROUTE_SORT, routeSort.value));
const sortedSlowest = computed(() => sortRows(props.slowest, REQUEST_SORT, requestSort.value));
const sortedQueries = computed(() => sortRows(props.queries, QUERY_SORT, querySort.value));

function clickRoute(key: RouteSortKey): void {
  routeSort.value = nextSort(routeSort.value, key, key === "method" || key === "route" ? "asc" : "desc");
}

const caption = computed(() => {
  if (tab.value === "requests") return t("insights.routes.slowestCaption");
  if (tab.value === "queries") return t("insights.routes.queriesCaption");
  const head = ROUTE_HEADS.value.find((h) => h.key === routeSort.value.key);
  const sorted = t("insights.routes.sortedBy", { column: head?.label.toLowerCase() ?? "" });
  return props.routes.length >= INSIGHTS_TOP_ROWS
    ? `${t("insights.routes.topCaption", { count: INSIGHTS_TOP_ROWS })} · ${sorted}`
    : sorted;
});

function perRequest(v: number | null | undefined): string {
  return v == null ? "-" : v.toFixed(1).replace(/\.0$/, "");
}

const HEAD = "px-5 pb-2 pt-3 text-[11px] font-medium uppercase tracking-[0.6px] text-faint";
const SORT_BTN =
  "inline-flex items-center gap-1 uppercase tracking-[0.6px] transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring";
const NUM = "text-right font-mono text-[13px] tabular-nums";
const ROUTE_COLS =
  "grid grid-cols-[60px_minmax(0,1fr)_76px_96px_68px_minmax(128px,176px)] items-center gap-x-4";
const REQ_COLS = "grid grid-cols-[minmax(0,1fr)_72px_88px_80px_90px] items-center gap-x-3";
const QUERY_COLS = "grid grid-cols-[minmax(0,1fr)_72px_88px_80px_minmax(0,200px)] items-center gap-x-3";
</script>

<template>
  <section :class="cn(CARD, 'flex min-w-0 flex-col')" data-testid="routes-panel">
    <header class="flex h-12 items-center gap-5 border-b px-5">
      <button
        v-for="tb in TABS"
        :key="tb.key"
        type="button"
        :class="
          cn(
            '-mb-px flex h-12 items-center border-b-2 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring',
            tab === tb.key ? 'border-primary text-foreground' : 'border-transparent text-muted-foreground hover:text-foreground',
          )
        "
        :aria-pressed="tab === tb.key"
        :data-tab="tb.key"
        @click="tab = tb.key"
      >
        {{ tb.label }}
      </button>
      <span class="ml-auto text-xs text-faint">{{ caption }}</span>
    </header>

    <template v-if="tab === 'routes'">
      <p v-if="routes.length === 0" class="px-5 py-8 text-center text-[13px] text-muted-foreground">{{ $t("insights.routes.noRoutes") }}</p>
      <template v-else>
        <div :class="cn(ROUTE_COLS, HEAD)">
          <span v-for="h in ROUTE_HEADS" :key="h.key" class="flex">
            <button
              type="button"
              :class="cn(SORT_BTN, h.end && 'ml-auto', routeSort.key === h.key && 'text-foreground')"
              :title="h.title"
              :aria-label="sortButtonLabel(routeSort, h.key, h.label)"
              :data-sort="h.key"
              @click="clickRoute(h.key)"
            >
              {{ h.label }}
              <component
                :is="routeSort.dir === 'asc' ? ArrowUp : ArrowDown"
                v-if="routeSort.key === h.key"
                class="size-3"
                aria-hidden="true"
              />
            </button>
          </span>
        </div>
        <div
          v-for="r in sortedRoutes"
          :key="`${r.method} ${r.label}`"
          :class="cn(ROUTE_COLS, 'border-t px-5 py-3')"
          data-testid="route-row"
        >
          <span><span :class="cn(TAG, CHIP_TONE[methodTone(r.method)])">{{ r.method }}</span></span>
          <span class="min-w-0">
            <span class="flex min-w-0 items-center gap-2">
              <span class="min-w-0 truncate font-mono text-[13px]">{{ r.label }}</span>
              <span
                v-for="k in r.issue_kinds ?? []"
                :key="k"
                :class="cn(TAG, CHIP_TONE.warning)"
                data-testid="route-issue"
              >
                {{ issueLabel(k) }}
              </span>
            </span>
            <span v-if="r.name || r.action" class="mt-0.5 block truncate text-xs text-faint">
              {{ [r.name, r.action].filter(Boolean).join(" · ") }}
            </span>
          </span>
          <span :class="NUM">{{ formatCount(r.requests) }}</span>
          <span class="text-right font-mono tabular-nums">
            <span class="block text-[13px]">{{ formatMs(r.p50_ms) }}</span>
            <span
              :class="cn('mt-0.5 block text-[11px]', r.p95_ms != null && durationTone(r.p95_ms) !== 'neutral' ? TONE_TEXT[durationTone(r.p95_ms)] : 'text-faint')"
            >
              p95 {{ formatMs(r.p95_ms) }}
            </span>
          </span>
          <span :class="NUM">{{ perRequest(r.queries_per_request) }}</span>
          <span class="flex items-center gap-2.5">
            <span class="h-1 flex-1 overflow-hidden rounded-full bg-muted">
              <span class="block h-full rounded-full bg-brand" :style="{ width: `${Math.round(r.share * 100)}%` }" />
            </span>
            <span class="w-8 text-right font-mono text-xs tabular-nums text-muted-foreground">{{ Math.round(r.share * 100) }}%</span>
          </span>
        </div>
      </template>
    </template>

    <template v-else-if="tab === 'requests'">
      <p v-if="slowest.length === 0" class="px-5 py-8 text-center text-[13px] text-muted-foreground">{{ $t("insights.routes.noRequests") }}</p>
      <template v-else>
        <div :class="cn(REQ_COLS, HEAD)">
          <span>{{ $t("insights.tag.request") }}</span>
          <span v-for="h in REQUEST_HEADS" :key="h.key" class="flex">
            <button type="button" :class="cn(SORT_BTN, 'ml-auto', requestSort.key === h.key && 'text-foreground')" :aria-label="sortButtonLabel(requestSort, h.key, h.label)" :data-sort="h.key" @click="requestSort = nextSort(requestSort, h.key)">
              {{ h.label }}
              <component :is="requestSort.dir === 'asc' ? ArrowUp : ArrowDown" v-if="requestSort.key === h.key" class="size-3" aria-hidden="true" />
            </button>
          </span>
          <span class="text-right">{{ $t("insights.col.at") }}</span>
        </div>
        <button
          v-for="r in sortedSlowest"
          :key="r.id"
          type="button"
          :class="cn(REQ_COLS, 'w-full border-t px-5 py-2.5 text-left transition-colors hover:bg-accent/60 focus-visible:bg-brand/20 focus-visible:outline-none')"
          data-testid="slow-row"
          @click="emit('open', r)"
        >
          <span class="flex min-w-0 items-center gap-2">
            <span :class="cn(TAG, CHIP_TONE[methodTone(r.method)])">{{ r.method }}</span>
            <span class="truncate font-mono text-[13px]">{{ r.path }}</span>
          </span>
          <span :class="cn(NUM, TONE_TEXT[statusTone(r.status)])">{{ r.status }}</span>
          <span :class="cn(NUM, TONE_TEXT[durationTone(r.duration_ms)])">{{ formatMs(r.duration_ms) }}</span>
          <span :class="cn(NUM, 'text-muted-foreground')">{{ r.queries }}</span>
          <span class="text-right font-mono text-xs text-faint">{{ formatClock(r.ts_ms) }}</span>
        </button>
      </template>
    </template>

    <template v-else>
      <p v-if="queries.length === 0" class="px-5 py-8 text-center text-[13px] text-muted-foreground">{{ $t("insights.routes.noQueries") }}</p>
      <template v-else>
        <div :class="cn(QUERY_COLS, HEAD)">
          <span>{{ $t("insights.tag.query") }}</span>
          <span v-for="h in QUERY_HEADS" :key="h.key" class="flex">
            <button type="button" :class="cn(SORT_BTN, 'ml-auto', querySort.key === h.key && 'text-foreground')" :aria-label="sortButtonLabel(querySort, h.key, h.label)" :data-sort="h.key" @click="querySort = nextSort(querySort, h.key)">
              {{ h.label }}
              <component :is="querySort.dir === 'asc' ? ArrowUp : ArrowDown" v-if="querySort.key === h.key" class="size-3" aria-hidden="true" />
            </button>
          </span>
          <span>{{ $t("insights.col.lastRoute") }}</span>
        </div>
        <div v-for="q in sortedQueries" :key="q.fingerprint" :class="cn(QUERY_COLS, 'border-t px-5 py-2.5')" data-testid="query-row">
          <span class="truncate font-mono text-[13px]" :title="q.fingerprint">{{ q.fingerprint }}</span>
          <span :class="NUM">{{ formatCount(q.count) }}</span>
          <span :class="NUM">{{ formatMs(q.total_ms) }}</span>
          <span :class="cn(NUM, 'text-muted-foreground')">{{ formatMs(q.mean_ms) }}</span>
          <span class="truncate font-mono text-xs text-muted-foreground">{{ q.route_label ?? "" }}</span>
        </div>
      </template>
    </template>
  </section>
</template>
