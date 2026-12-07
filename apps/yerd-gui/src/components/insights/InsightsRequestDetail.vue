<script setup lang="ts">
import { ChevronDown, ChevronRight, Copy, RotateCcw, Sparkles, SquareArrowOutUpRight, TriangleAlert, X } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import InsightsTimelineTrack from "@/components/insights/InsightsTimelineTrack.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import type { InsightsBusy } from "@/composables/useInsights";
import { openInEditor } from "@/ipc/client";
import type { DumpCategory, InsightsRequestDetail, InsightsRequestIssue } from "@/ipc/types";
import { TAG } from "@/lib/dumps";
import {
  breakdownBar,
  doneLabel,
  durationTone,
  filterTimeline,
  formatMs,
  groupTimeline,
  issueLabel,
  lifecyclePhases,
  markerLabel,
  methodTone,
  phaseSegments,
  phaseTimeline,
  requestIssueDetail,
  requestIssueTitle,
  requestMeta,
  requestParts,
  rowCopyText,
  statusTone,
  timelineChips,
  timelineEndMs,
  timelineMarker,
  timelineTag,
  type TimelineChipKey,
  type TimelineMarker,
  type LifecyclePhase,
  type LifecyclePhaseKey,
  type TimelineRow,
} from "@/lib/insights";
import { requestIssuePrompt } from "@/lib/insightsPrompts";
import { copyWithToast, toastOnError } from "@/lib/toastActions";
import { CHIP_TONE, cn } from "@/lib/utils";

/**
 * One request's drill-in: the header (method, path, status, time, route), the
 * time breakdown bar, the detected issues with icon actions each (open in
 * editor, copy an AI prompt, dismiss), and the event timeline with category
 * chips. Two or more issues share one warning box, collapsed to a count until
 * expanded. Dismissed issues shrink to a one-line note that can restore them.
 * Each timeline row has a one-letter tag (full name on hover) and a copy
 * button after its text. N+1 runs collapse into one row that expands to each
 * query; the last row is where PHP finished. The track runs on PHP time, from
 * PHP start to PHP end, stretched to any event that ends later. When the
 * extension sent Laravel lifecycle milestones,
 * the rows are grouped under collapsible phase headers (Boot, Middleware,
 * Controller, Terminate), expanded by default; the response row stays visible
 * when its phase is collapsed.
 */
const props = defineProps<{
  detail: InsightsRequestDetail | null;
  loading?: boolean;
  error?: string | null;
  /** Show a close button (drawer mode). */
  closable?: boolean;
  busy?: InsightsBusy;
}>();

const emit = defineEmits<{ close: []; dismiss: [key: string, dismissed: boolean] }>();

const { t } = useI18n();
const chip = ref<TimelineChipKey>("all");
const expanded = ref(new Set<string>());
const collapsedPhases = ref(new Set<LifecyclePhaseKey>());
const issuesOpen = ref(false);

watch(
  () => props.detail?.summary.id,
  () => {
    chip.value = "all";
    expanded.value = new Set();
    collapsedPhases.value = new Set();
    issuesOpen.value = false;
  },
);

const summary = computed(() => props.detail?.summary ?? null);
const segments = computed(() => (summary.value ? breakdownBar(requestParts(summary.value)) : []));
const chips = computed(() => timelineChips(props.detail?.events ?? []));
const rows = computed(() => (props.detail ? filterTimeline(groupTimeline(props.detail), chip.value) : []));
const totalMs = computed(() => (props.detail ? timelineEndMs(props.detail) : 1));
const phases = computed(() => (props.detail ? lifecyclePhases(props.detail, totalMs.value) : []));
const items = computed(() => phaseTimeline(rows.value, phases.value, collapsedPhases.value, chip.value === "all"));
const issues = computed(() => [...(props.detail?.issues ?? [])].sort((a, b) => b.time_ms - a.time_ms));
const openIssues = computed(() => issues.value.filter((i) => !i.dismissed));
const grouped = computed(() => openIssues.value.length > 1);
const shownIssues = computed(() => (grouped.value && !issuesOpen.value ? [] : openIssues.value));
const issueKindsSummary = computed(() => {
  const counts = new Map<string, number>();
  for (const i of openIssues.value) counts.set(issueLabel(i.kind), (counts.get(issueLabel(i.kind)) ?? 0) + 1);
  return [...counts].map(([label, n]) => (n > 1 ? `${label} ×${n}` : label)).join(" · ");
});
const dismissedIssues = computed(() => issues.value.filter((i) => i.dismissed));

function togglePhase(key: LifecyclePhaseKey): void {
  const next = new Set(collapsedPhases.value);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  collapsedPhases.value = next;
}

function phaseLabel(p: LifecyclePhase): string {
  return `${p.label}: ${markerLabel(p.startMs, p.ms)}`;
}

function toggle(key: string): void {
  const next = new Set(expanded.value);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  expanded.value = next;
}

function segmentText(part: string, ms: number): string {
  const s = summary.value;
  if (part === "db" && s) return `${formatMs(ms)} · ${t("insights.count.queries", { count: s.queries }, s.queries)}`;
  return formatMs(ms);
}

function rowMarker(r: TimelineRow): TimelineMarker | null {
  if (r.type === "done") return timelineMarker(0, r.offsetMs, totalMs.value);
  if (r.type === "group") return timelineMarker(r.offsetMs, r.spanMs, totalMs.value);
  return timelineMarker(r.offsetMs, r.durMs, totalMs.value);
}

function rowLabel(r: TimelineRow): string {
  if (r.type === "done") return summary.value ? doneLabel(summary.value) : "";
  if (r.type === "group") return markerLabel(r.offsetMs, r.spanMs);
  return markerLabel(r.offsetMs, r.durMs);
}

function offsetLabel(ms: number | null): string {
  return ms == null ? "" : `+${ms.toFixed(1)}`;
}

function rowTime(r: TimelineRow): string {
  if (r.type === "done") return r.offsetMs.toFixed(0);
  if (r.type === "group") return r.totalMs >= 10 ? r.totalMs.toFixed(0) : r.totalMs.toFixed(1);
  return r.durMs == null ? "·" : r.durMs.toFixed(1);
}

const TAG_TONE: Partial<Record<DumpCategory, string>> = {
  query: CHIP_TONE.warning,
  dump: CHIP_TONE.brand,
  http: "bg-violet-400/15 text-violet-400",
};

function tagClass(r: TimelineRow): string {
  if (r.type === "group") return "bg-warning text-warning-foreground";
  if (r.type === "done") return CHIP_TONE.success;
  return TAG_TONE[r.event.category] ?? CHIP_TONE.neutral;
}

const TRACK_TONE: Partial<Record<DumpCategory, { fill: string; ring: string }>> = {
  query: { fill: "bg-warning", ring: "border-warning" },
  http: { fill: "bg-violet-400", ring: "border-violet-400" },
  dump: { fill: "bg-brand", ring: "border-brand" },
};

function trackTone(r: TimelineRow): { fill: string; ring: string } {
  if (r.type === "done") return { fill: "bg-muted-foreground/50", ring: "border-muted-foreground/50" };
  if (r.type === "group") return { fill: "bg-warning", ring: "border-warning" };
  return TRACK_TONE[r.event.category] ?? { fill: "bg-muted-foreground", ring: "border-muted-foreground" };
}

async function openIssue(i: InsightsRequestIssue): Promise<void> {
  const file = i.file;
  if (!file) return;
  await toastOnError(t("insights.detail.openEditorFailed"), () => openInEditor(file));
}

async function copyPrompt(i: InsightsRequestIssue): Promise<void> {
  if (!props.detail) return;
  await copyWithToast(requestIssuePrompt(props.detail, i), {
    title: t("insights.issues.promptCopied"),
    detail: t("insights.issues.promptPaste"),
  });
}

async function copyRow(r: TimelineRow): Promise<void> {
  await copyWithToast(rowCopyText(r), { title: t("insights.detail.copied") });
}

const ROW = "grid grid-cols-[52px_34px_minmax(0,1.6fr)_minmax(48px,0.6fr)_44px] items-center gap-x-3 px-4";
const COPY_BTN =
  "flex size-5 shrink-0 items-center justify-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring";
const ICON_BTN =
  "flex size-7 items-center justify-center rounded-md text-warning transition-colors hover:bg-warning/15 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:opacity-50";
</script>

<template>
  <TooltipProvider :delay-duration="250">
    <div class="flex min-h-0 flex-1 flex-col" data-testid="insights-detail">
      <div v-if="loading && !detail" class="flex flex-1 items-center justify-center py-16">
        <Spinner />
      </div>
      <div v-else-if="error && !detail" class="flex flex-1 items-center justify-center px-6 py-16 text-center">
        <p class="text-[13px] text-muted-foreground">{{ error }}</p>
      </div>
      <div v-else-if="!summary" class="flex flex-1 items-center justify-center px-6 py-16 text-center">
        <p class="text-[13px] text-muted-foreground">{{ $t("insights.detail.pick") }}</p>
      </div>

      <div v-else class="flex flex-col gap-4 px-7 py-6">
        <header class="flex items-start gap-3">
          <div class="min-w-0 flex-1">
            <h3 class="flex min-w-0 items-center gap-2.5">
              <span :class="cn(TAG, CHIP_TONE[methodTone(summary.method)], 'h-6 px-2 text-xs')">{{ summary.method }}</span>
              <span class="truncate font-mono text-xl font-semibold tracking-[-0.3px]" :title="summary.path">
                {{ summary.path }}
              </span>
            </h3>
            <p class="mt-2 truncate font-mono text-xs text-muted-foreground">{{ requestMeta(summary) }}</p>
          </div>
          <span :class="cn(TAG, CHIP_TONE[statusTone(summary.status)], 'h-7 px-2.5 text-[13px]')" data-testid="detail-status">
            {{ summary.status }}
          </span>
          <span
            :class="cn(TAG, CHIP_TONE[summary.cold ? 'brand' : durationTone(summary.duration_ms)], 'h-7 px-2.5 text-[13px]')"
            data-testid="detail-time"
          >
            {{ formatMs(summary.duration_ms) }}
          </span>
          <button
            v-if="closable"
            type="button"
            class="flex size-7 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
            :aria-label="$t('common.close')"
            @click="emit('close')"
          >
            <X class="size-4" />
          </button>
        </header>

        <p v-if="summary.cold" class="rounded-md bg-brand/10 px-3 py-2 text-[13px] text-brand">
          {{ $t("insights.detail.cold") }}
        </p>

        <div v-if="segments.length" data-testid="detail-breakdown">
          <div class="flex h-1.5 gap-0.5 overflow-hidden rounded-full" aria-hidden="true">
            <span
              v-for="s in segments"
              :key="s.part"
              :class="cn('h-full first:rounded-l-full last:rounded-r-full', s.fill)"
              :style="{ width: `${(s.share * 100).toFixed(2)}%` }"
            />
          </div>
          <p class="mt-2.5 flex flex-wrap gap-x-6 gap-y-1 text-[13px] text-muted-foreground">
            <span v-for="s in segments" :key="s.part" :class="s.part === 'db' && s.share >= 0.4 ? 'text-warning' : ''">
              {{ s.short }} {{ segmentText(s.part, s.ms) }}
            </span>
          </p>
        </div>
        <p v-else-if="!summary.traced" class="text-[13px] text-faint">
          {{ $t("insights.detail.timingOnly") }}
        </p>

        <div
          v-if="openIssues.length"
          :class="cn('rounded-lg border border-warning/40 bg-warning/10 px-4', grouped ? 'pb-0.5 pt-0' : 'py-3')"
          data-testid="issue-box"
        >
          <button
            v-if="grouped"
            type="button"
            class="flex w-full items-center gap-3 py-3 text-left focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
            :aria-expanded="issuesOpen"
            data-testid="issue-box-toggle"
            @click="issuesOpen = !issuesOpen"
          >
            <TriangleAlert class="size-4 shrink-0 text-warning" aria-hidden="true" />
            <span class="text-sm font-semibold">{{ $t("insights.detail.issuesFound", { count: openIssues.length }) }}</span>
            <span class="min-w-0 truncate text-[13px] text-muted-foreground">{{ issueKindsSummary }}</span>
            <ChevronDown :class="cn('ml-auto size-4 shrink-0 text-muted-foreground transition-transform', !issuesOpen && '-rotate-90')" aria-hidden="true" />
          </button>
          <div
            v-for="i in shownIssues"
            :key="i.key"
            :class="cn('flex items-start gap-3', grouped ? 'border-t border-warning/20 py-2.5 pl-7' : '')"
            data-testid="issue-callout"
          >
            <TriangleAlert v-if="!grouped" class="mt-0.5 size-4 shrink-0 text-warning" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <p class="text-sm font-semibold">{{ requestIssueTitle(i) }}</p>
              <p class="mt-0.5 text-[13px] text-muted-foreground">{{ requestIssueDetail(i) }}</p>
            </div>
            <div class="-my-1 -mr-1.5 flex shrink-0 items-center gap-0.5">
              <Tooltip v-if="i.file">
                <TooltipTrigger as-child>
                  <button type="button" :class="ICON_BTN" :aria-label="$t('insights.detail.openEditor')" data-testid="open-in-editor" @click="openIssue(i)">
                    <SquareArrowOutUpRight class="size-4" />
                  </button>
                </TooltipTrigger>
                <TooltipContent side="top">{{ $t("insights.detail.openEditor") }}</TooltipContent>
              </Tooltip>
              <Tooltip>
                <TooltipTrigger as-child>
                  <button type="button" :class="ICON_BTN" :aria-label="$t('insights.issues.copyPrompt')" data-testid="copy-ai-prompt" @click="copyPrompt(i)">
                    <Sparkles class="size-4" />
                  </button>
                </TooltipTrigger>
                <TooltipContent side="top">{{ $t("insights.detail.copyPromptTip") }}</TooltipContent>
              </Tooltip>
              <Tooltip>
                <TooltipTrigger as-child>
                  <button
                    type="button"
                    :class="ICON_BTN"
                    :aria-label="$t('insights.issues.dismissIssue')"
                    :disabled="busy === `dismiss:${i.key}`"
                    data-testid="dismiss-issue"
                    @click="emit('dismiss', i.key, true)"
                  >
                    <Spinner v-if="busy === `dismiss:${i.key}`" class="size-3.5" />
                    <X v-else class="size-4" />
                  </button>
                </TooltipTrigger>
                <TooltipContent side="top">{{ $t("insights.detail.dismissTip") }}</TooltipContent>
              </Tooltip>
            </div>
          </div>
        </div>

        <p
          v-for="i in dismissedIssues"
          :key="i.key"
          class="flex min-w-0 items-center gap-2 text-xs text-faint"
          data-testid="dismissed-callout"
        >
          <span class="min-w-0 truncate">{{ $t("insights.detail.dismissed", { title: requestIssueTitle(i) }) }}</span>
          <button
            type="button"
            class="inline-flex shrink-0 items-center gap-1 rounded text-muted-foreground hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:opacity-50"
            :disabled="busy === `dismiss:${i.key}`"
            data-testid="restore-issue"
            @click="emit('dismiss', i.key, false)"
          >
            <RotateCcw class="size-3" aria-hidden="true" />
            {{ $t("insights.issues.restore") }}
          </button>
        </p>

        <section v-if="detail && (detail.events.length || phases.length)" class="flex flex-col gap-3" data-testid="timeline">
          <header class="flex flex-wrap items-center gap-2">
            <h4 class="font-mono text-[11px] uppercase tracking-[1.4px] text-faint">
              {{ $t("insights.detail.timeline", { count: chips[0]?.count ?? 0 }) }}
            </h4>
            <div class="ml-auto flex flex-wrap items-center gap-1" role="group" :aria-label="$t('insights.detail.filterEvents')">
              <button
                v-for="c in chips"
                :key="c.key"
                type="button"
                :aria-pressed="chip === c.key"
                :data-chip="c.key"
                :class="
                  cn(
                    'h-7 rounded-md px-2.5 text-[13px] transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring',
                    chip === c.key ? 'bg-accent font-semibold text-foreground' : 'text-muted-foreground hover:text-foreground',
                  )
                "
                @click="chip = c.key"
              >
                {{ c.label }}<span v-if="c.key !== 'all'" class="ml-1">{{ c.count }}</span>
              </button>
            </div>
          </header>

          <div class="overflow-hidden rounded-lg border bg-card">
            <template v-for="r in items" :key="r.key">
              <div
                v-if="r.type === 'phase'"
                :class="cn(ROW, 'border-b bg-muted/40 py-2.5 last:border-b-0', r.count > 0 && 'cursor-pointer')"
                data-row="phase"
                :data-phase="r.phase.key"
                @click="r.count > 0 && togglePhase(r.phase.key)"
              >
                <span class="font-mono text-xs text-faint">{{ offsetLabel(r.phase.startMs) }}</span>
                <span :class="cn('mx-auto h-3 w-1.5 rounded-full', r.phase.fill)" aria-hidden="true" />
                <span class="flex min-w-0 items-center gap-1.5">
                  <button
                    v-if="r.count > 0"
                    type="button"
                    class="flex min-w-0 items-center gap-1.5 rounded-sm text-left focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
                    :aria-expanded="!r.collapsed"
                    data-testid="phase-toggle"
                    @click.stop="togglePhase(r.phase.key)"
                  >
                    <component :is="r.collapsed ? ChevronRight : ChevronDown" class="size-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />
                    <span class="truncate text-[13px] font-semibold" :title="r.phase.hint">{{ r.phase.label }}</span>
                  </button>
                  <span v-else class="truncate pl-5 text-[13px] font-semibold" :title="r.phase.hint">{{ r.phase.label }}</span>
                  <span class="shrink-0 text-xs text-muted-foreground">
                    {{ $t("insights.count.events", { count: r.count }, r.count) }}
                  </span>
                </span>
                <InsightsTimelineTrack
                  :marker="null"
                  fill=""
                  ring=""
                  :segments="phaseSegments([r.phase], totalMs)"
                  :label="phaseLabel(r.phase)"
                  focusable
                />
                <span class="text-right font-mono text-xs font-semibold">{{ formatMs(r.phase.ms) }}</span>
              </div>
              <div
                v-else
                :class="cn(ROW, 'border-b py-3 last:border-b-0', r.type === 'group' && 'cursor-pointer bg-warning/[0.08]')"
                :data-row="r.type"
                @click="r.type === 'group' && toggle(r.key)"
              >
                <span class="font-mono text-xs text-faint">{{ offsetLabel(r.offsetMs) }}</span>
                <Tooltip>
                  <TooltipTrigger as-child>
                    <span
                      :class="cn(TAG, tagClass(r), 'h-6 w-full cursor-help justify-center px-0')"
                      :aria-label="timelineTag(r).label"
                      data-testid="row-tag"
                    >
                      {{ timelineTag(r).short }}
                    </span>
                  </TooltipTrigger>
                  <TooltipContent side="top">{{ timelineTag(r).label }}</TooltipContent>
                </Tooltip>
                <span class="min-w-0">
                  <span class="flex min-w-0 items-center gap-1.5">
                    <button
                      v-if="r.type === 'group'"
                      type="button"
                      class="flex min-w-0 items-center gap-1.5 rounded-sm text-left focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
                      :aria-expanded="expanded.has(r.key)"
                      data-testid="group-toggle"
                      @click.stop="toggle(r.key)"
                    >
                      <component
                        :is="expanded.has(r.key) ? ChevronDown : ChevronRight"
                        class="size-3.5 shrink-0 text-warning"
                        aria-hidden="true"
                      />
                      <span class="truncate font-mono text-[13px]" :title="r.text">{{ r.text }}</span>
                    </button>
                    <span v-else class="truncate font-mono text-[13px]" :title="r.text">{{ r.text }}</span>
                    <button
                      v-if="r.type !== 'done'"
                      type="button"
                      :class="COPY_BTN"
                      :aria-label="r.type === 'event' && r.event.category !== 'query' ? $t('common.copy') : $t('insights.detail.copyQuery')"
                      :title="$t('common.copy')"
                      data-testid="copy-row"
                      @click.stop="copyRow(r)"
                    >
                      <Copy class="size-3" />
                    </button>
                  </span>
                  <span v-if="r.type === 'group'" class="mt-0.5 block text-xs text-muted-foreground">
                    {{ $t("insights.detail.grouped", { count: r.children.length }) }}
                    {{ expanded.has(r.key) ? $t("insights.detail.bindingsBelow") : $t("insights.detail.expandBindings") }}
                  </span>
                </span>
                <InsightsTimelineTrack
                  :marker="rowMarker(r)"
                  :fill="trackTone(r).fill"
                  :ring="trackTone(r).ring"
                  :label="rowLabel(r)"
                  :focusable="r.type === 'group'"
                />
                <span :class="cn('text-right font-mono text-xs', r.type === 'group' ? 'text-warning' : 'text-muted-foreground')">
                  {{ rowTime(r) }}
                </span>
              </div>
              <template v-if="r.type === 'group' && expanded.has(r.key)">
                <div
                  v-for="c in r.children"
                  :key="c.key"
                  :class="cn(ROW, 'border-b bg-warning/[0.04] py-2')"
                  data-row="child"
                >
                  <span class="font-mono text-xs text-faint">{{ offsetLabel(c.offsetMs) }}</span>
                  <span />
                  <span class="flex min-w-0 items-center gap-1.5">
                    <span class="truncate font-mono text-xs text-muted-foreground" :title="c.text">{{ c.text }}</span>
                    <button
                      type="button"
                      :class="COPY_BTN"
                      :aria-label="$t('insights.detail.copyQuery')"
                      :title="$t('insights.detail.copyQueryTitle')"
                      data-testid="copy-row"
                      @click="copyRow(c)"
                    >
                      <Copy class="size-3" />
                    </button>
                  </span>
                  <InsightsTimelineTrack
                    :marker="timelineMarker(c.offsetMs, c.durMs, totalMs)"
                    fill="bg-warning/70"
                    ring="border-warning/70"
                    :label="markerLabel(c.offsetMs, c.durMs)"
                    small
                  />
                  <span class="text-right font-mono text-xs text-muted-foreground">
                    {{ c.durMs == null ? "·" : c.durMs.toFixed(1) }}
                  </span>
                </div>
              </template>
            </template>
          </div>
          <p v-if="detail.truncated" class="text-xs text-faint">
            {{ $t("insights.detail.truncated") }}
          </p>
        </section>
      </div>
    </div>
  </TooltipProvider>
</template>
