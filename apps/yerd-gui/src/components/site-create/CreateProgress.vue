<script setup lang="ts">
import { Check, CheckCircle2, ChevronDown, ChevronRight, Circle, Copy, Loader2, Lock, LockOpen } from "lucide-vue-next";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";

import { useAutoScroll } from "@/composables/useAutoScroll";
import { phaseStatus } from "@/composables/useCreateSiteJob";
import type { JobState } from "@/ipc/types";
import { formatDuration } from "@/lib/createSite";
import { copyUrlWithToast } from "@/lib/toastActions";
import { cn } from "@/lib/utils";

/**
 * The New site dialog's job view: one row per daemon phase (the active one shows
 * the latest log line), the full log on demand, and the failure or cancelled
 * note. Once the job succeeds it becomes the Done screen.
 */
const props = defineProps<{
  phases: string[];
  phase: string;
  state: JobState;
  log: string[];
  error: string | null;
  domain: string;
  openUrl: string;
  secure: boolean;
  doneSummary: string;
  startedAt: number | null;
  finishedAt: number | null;
}>();

const { t } = useI18n();

const showLog = ref(true);
const logBox = useAutoScroll(() => props.log.length);

const latestLine = computed(() => props.log[props.log.length - 1] ?? "");

/**
 * Daemon phase names, worded for the list as drawn. The names are wire tokens
 * matched against the job's phase, so only their display is translated; a name
 * this list doesn't know is shown as the daemon sent it.
 */
function label(p: string): string {
  switch (p) {
    case "Starting":
      return t("siteCreate.progress.phases.starting");
    case "Preflight":
      return t("siteCreate.progress.phases.preflight");
    case "Provisioning database":
      return t("siteCreate.progress.phases.provisioningDatabase");
    case "Scaffolding":
      return t("siteCreate.progress.phases.scaffolding");
    case "Downloading WordPress":
      return t("siteCreate.progress.phases.downloadingWordPress");
    case "Configuring":
      return t("siteCreate.progress.phases.configuring");
    case "Installing":
      return t("siteCreate.progress.phases.installing");
    case "Migrating":
      return t("siteCreate.progress.phases.migrating");
    case "Registering":
      return t("siteCreate.progress.phases.registering");
    case "Done":
      return t("siteCreate.progress.phases.readyAt", { url: props.openUrl });
    default:
      return p;
  }
}

const took = computed(() =>
  props.startedAt !== null && props.finishedAt !== null
    ? ` · ${t("siteCreate.progress.took", { duration: formatDuration(props.finishedAt - props.startedAt) })}`
    : "",
);

async function copyUrl(): Promise<void> {
  await copyUrlWithToast(props.openUrl);
}
</script>

<template>
  <div v-if="state === 'succeeded'" class="flex flex-col items-center py-4 text-center" data-testid="ns-done">
    <span
      class="flex size-12 items-center justify-center rounded-full border border-success/40 bg-success/10 text-success"
    >
      <Check class="size-5" aria-hidden="true" />
    </span>
    <p class="mt-4 text-[17px] font-semibold">{{ $t("siteCreate.progress.isReady", { domain }) }}</p>
    <div class="mt-3 flex h-8 max-w-full items-center gap-2 rounded-md border bg-background px-3">
      <Lock v-if="secure" class="size-3 shrink-0 text-success" aria-hidden="true" />
      <LockOpen v-else class="size-3 shrink-0 text-faint" aria-hidden="true" />
      <span class="truncate font-mono text-[13px]">{{ openUrl }}</span>
      <button
        type="button"
        class="shrink-0 text-faint hover:text-foreground"
        :aria-label="$t('siteCreate.progress.copyUrl')"
        @click="copyUrl"
      >
        <Copy class="size-3.5" />
      </button>
    </div>
    <p class="mt-3 text-[13px] text-muted-foreground" data-testid="ns-summary">
      {{ doneSummary }}{{ took }}
    </p>
  </div>

  <div v-else class="space-y-3">
    <div class="divide-y overflow-hidden rounded-[10px] border">
      <div
        v-for="p in phases"
        :key="p"
        :class="
          cn(
            'flex min-h-11 items-center gap-3 px-3.5 py-2.5',
            phaseStatus(phases, phase, state, p) === 'active' && 'bg-brand/10',
          )
        "
        :data-phase="p"
      >
        <CheckCircle2
          v-if="phaseStatus(phases, phase, state, p) === 'done'"
          class="size-4 shrink-0 text-success"
          :aria-label="$t('siteCreate.progress.done')"
        />
        <Loader2
          v-else-if="phaseStatus(phases, phase, state, p) === 'active'"
          class="size-4 shrink-0 animate-spin text-brand"
          :aria-label="$t('siteCreate.progress.running')"
        />
        <Circle v-else class="size-4 shrink-0 text-faint" aria-hidden="true" />
        <div class="min-w-0">
          <p
            :class="
              cn(
                'text-[13px]',
                phaseStatus(phases, phase, state, p) === 'todo' ? 'text-faint' : 'font-semibold',
              )
            "
          >
            {{ label(p) }}
          </p>
          <p
            v-if="phaseStatus(phases, phase, state, p) === 'active' && latestLine"
            class="truncate font-mono text-[11px] text-muted-foreground"
          >
            {{ latestLine }}
          </p>
        </div>
      </div>
    </div>
    <p v-if="phase && !phases.includes(phase) && state === 'running'" class="text-xs text-muted-foreground">
      {{ label(phase) }}…
    </p>

    <button
      type="button"
      class="flex items-center gap-1 text-xs font-medium text-muted-foreground hover:text-foreground"
      @click="showLog = !showLog"
    >
      <component :is="showLog ? ChevronDown : ChevronRight" class="size-3.5" />
      {{ showLog ? $t("siteCreate.progress.hideLog") : $t("siteCreate.progress.showLog") }}
    </button>
    <pre
      v-if="showLog"
      ref="logBox"
      class="h-40 overflow-y-auto whitespace-pre-wrap rounded-[10px] bg-zinc-950 p-3 font-mono text-[11px] leading-relaxed text-zinc-200"
    >{{ log.join("\n") || $t("siteCreate.progress.starting") }}</pre>

    <div
      v-if="state === 'failed'"
      class="rounded-lg border border-destructive/40 bg-destructive/10 p-3 text-sm text-destructive"
    >
      {{ error || $t("siteCreate.progress.failed") }}
    </div>
    <div v-else-if="state === 'cancelled'" class="rounded-lg border p-3 text-sm text-muted-foreground">
      {{ $t("siteCreate.progress.cancelled") }}
    </div>
  </div>
</template>
