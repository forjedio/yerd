<script setup lang="ts">
import { ChevronRight, CircleHelp, Play, RotateCw } from "lucide-vue-next";
import { computed, ref } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink, useRouter } from "vue-router";

import Button, { buttonVariants } from "@/components/ui/Button.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { SECTION_LABEL } from "@/components/ui/styles";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import { useDaemon } from "@/composables/useDaemon";
import { invalidate } from "@/composables/useResource";
import { restartPhp, restartService, startService } from "@/ipc/client";
import type { NodeRelease, PhpVersion, ServiceStatus, SiteEntry, StatusReport, ToolStatus } from "@/ipc/types";
import { mailRow, panelSummary, phpRows, type RuntimeRow, serviceSummary, toolRows } from "@/lib/overview";
import { canStart, canStop, siteDomain, statusWord, versionLabel } from "@/lib/services";
import { phpSelectIntent } from "@/lib/shortcuts/phpIntent";
import { servicesSelectIntent } from "@/lib/shortcuts/servicesIntent";
import { toastOnError } from "@/lib/toastActions";
import { cn, runStateDotClass } from "@/lib/utils";

/**
 * The Overview's Runtimes & services card. RUNTIMES lists each installed PHP
 * version (patch, default, site count, update hint, Restart) and then Node,
 * Bun, Go and Rust when Yerd manages them or they are on the user's PATH.
 * SERVICES lists the installed services with Restart or Start, and Mail capture
 * while it is on. A per-site instance (Reverb) has a "?" whose tooltip names
 * its site's domain.
 * Every row's chevron opens its page, on that version or service where the page
 * can select one. Each action refreshes the daemon report.
 */
const props = defineProps<{
  report: StatusReport;
  sites: readonly SiteEntry[];
  sitesLoaded: boolean;
  tld: string;
  tools: ToolStatus[] | null;
  node: NodeRelease[] | null;
}>();

const { t } = useI18n();
const router = useRouter();
const { refresh } = useDaemon();

const runtimes = computed<RuntimeRow[]>(() => [
  ...phpRows(props.report, props.sitesLoaded ? props.sites : null),
  ...toolRows(props.tools, props.node),
]);
const services = computed(() => serviceSummary(props.report.services ?? []).rows);
const mail = computed(() => mailRow(props.report.mail));
const summary = computed(() => panelSummary(props.report));
const hasServices = computed(() => services.value.length > 0 || mail.value !== null);
const busy = ref<string | null>(null);

type Action = "start" | "restart";

const ACTIONS: Record<Action, (id: string) => Promise<void>> = {
  start: startService,
  restart: restartService,
};

function failure(action: Action, name: string): string {
  return action === "start"
    ? t("overview.services.startFailed", { name })
    : t("overview.services.restartFailed", { name });
}

function domainOf(s: ServiceStatus): string {
  return siteDomain(s, props.tld, props.sites);
}

function label(s: ServiceStatus): string {
  return s.site ? `${s.display_name} ${domainOf(s)}` : s.display_name;
}

async function runBusy(key: string, action: () => Promise<void>): Promise<void> {
  if (busy.value) return;
  busy.value = key;
  try {
    await action();
  } finally {
    busy.value = null;
  }
}

function act(s: ServiceStatus, action: Action): Promise<void> {
  return runBusy(`${action}:${s.service}`, async () => {
    await toastOnError(failure(action, label(s)), () => ACTIONS[action](s.service));
    await Promise.all([refresh(), invalidate("services")]);
  });
}

function restartPool(v: PhpVersion): Promise<void> {
  return runBusy(`restart:php:${v}`, async () => {
    await toastOnError(t("overview.services.restartFailed", { name: `PHP ${v}` }), () => restartPhp(v));
    await refresh();
  });
}

function openPhp(v: PhpVersion): void {
  phpSelectIntent.value = v;
  void router.push("/php");
}

function openService(s: ServiceStatus): void {
  servicesSelectIntent.value = s.service;
  void router.push("/services");
}

function portLabel(s: ServiceStatus): string {
  return s.state === "running" ? `:${s.port}` : statusWord(s.state);
}

const ROW = "grid h-[34px] grid-cols-[30%_60px_minmax(0,1fr)_auto] items-center gap-2";
const MONO = "truncate font-mono text-xs text-faint";
const ICON_BUTTON = "size-7 px-0 [&_svg]:size-3.5";
const CHEVRON = cn(buttonVariants({ variant: "ghost", size: "sm" }), "size-6 px-0 text-faint [&_svg]:size-3.5");
</script>

<template>
  <TooltipProvider :delay-duration="300">
    <section
      data-testid="runtimes-card"
      class="rounded-xl border bg-muted px-5 pb-3 pt-4 text-card-foreground dark:bg-card"
    >
      <div class="flex items-center gap-3 pb-2">
        <h3 class="text-[15px] font-semibold">{{ $t("overview.runtimes.title") }}</h3>
        <span v-if="runtimes.length > 0 || hasServices" class="text-xs text-faint" data-testid="runtimes-summary">
          {{
            summary.stopped > 0
              ? $t("overview.runtimes.summaryStopped", summary)
              : $t("overview.runtimes.summary", { running: summary.running })
          }}
        </span>
      </div>

      <p
        v-if="runtimes.length === 0 && !hasServices"
        class="py-3 text-[13px] text-muted-foreground"
      >
        {{ $t("overview.runtimes.empty") }}
      </p>

      <template v-if="runtimes.length > 0">
        <h4 :class="cn(SECTION_LABEL, 'pb-1 pt-1')">{{ $t("overview.runtimes.groupRuntimes") }}</h4>
        <ul class="divide-y">
          <li
            v-for="row in runtimes"
            :key="row.key"
            data-testid="runtime-row"
            :data-runtime="row.key"
            :class="ROW"
          >
            <span class="flex min-w-0 items-center gap-2.5">
              <span :class="cn('size-1.5 shrink-0 rounded-full', row.dot)" aria-hidden="true" />
              <span class="truncate text-[13px] font-semibold">{{ row.name }}</span>
            </span>
            <span :class="MONO">{{ row.version }}</span>
            <span
              :class="cn(MONO, row.tone === 'warn' && 'text-warning')"
              :title="row.state"
              data-testid="runtime-state"
            >
              {{ row.state }}
            </span>
            <span class="flex items-center justify-end gap-1.5">
              <Button
                v-if="row.restartable && row.php"
                variant="outline"
                size="sm"
                :class="ICON_BUTTON"
                :disabled="busy !== null"
                :aria-label="$t('overview.services.restartNamed', { name: row.name })"
                :title="$t('common.restart')"
                @click="restartPool(row.php)"
              >
                <Spinner v-if="busy === `restart:php:${row.php}`" />
                <RotateCw v-else />
              </Button>
              <Button
                v-if="row.php"
                variant="ghost"
                size="sm"
                :class="CHEVRON"
                :aria-label="$t('overview.runtimes.openNamed', { name: row.name })"
                @click="openPhp(row.php)"
              >
                <ChevronRight />
              </Button>
              <RouterLink
                v-else
                :to="row.to"
                :class="CHEVRON"
                :aria-label="$t('overview.runtimes.openNamed', { name: row.name })"
              >
                <ChevronRight />
              </RouterLink>
            </span>
          </li>
        </ul>
      </template>

      <template v-if="hasServices">
        <h4 :class="cn(SECTION_LABEL, 'pb-1', runtimes.length > 0 ? 'pt-3' : 'pt-1')">
          {{ $t("overview.runtimes.groupServices") }}
        </h4>
        <ul class="divide-y">
          <li
            v-for="s in services"
            :key="s.service"
            data-testid="service-row"
            :data-service="s.service"
            :class="ROW"
          >
            <span class="flex min-w-0 items-center gap-2.5">
              <span :class="cn('size-1.5 shrink-0 rounded-full', runStateDotClass(s.state))" aria-hidden="true" />
              <span
                :class="
                  cn(
                    'truncate text-[13px]',
                    s.state === 'running' ? 'font-semibold' : 'text-muted-foreground',
                  )
                "
              >
                {{ s.display_name }}
              </span>
              <Tooltip v-if="s.site">
                <TooltipTrigger as-child>
                  <button
                    type="button"
                    data-testid="service-site-help"
                    class="inline-flex shrink-0 cursor-help rounded-sm text-faint hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring [&_svg]:size-3.5"
                    :aria-label="$t('overview.runtimes.siteHint', { domain: domainOf(s) })"
                  >
                    <CircleHelp />
                  </button>
                </TooltipTrigger>
                <TooltipContent side="top">{{ $t("overview.runtimes.siteHint", { domain: domainOf(s) }) }}</TooltipContent>
              </Tooltip>
            </span>
            <span :class="MONO">{{ versionLabel(s) }}</span>
            <span :class="MONO">{{ portLabel(s) }}</span>
            <span class="flex items-center justify-end gap-1.5">
              <Button
                v-if="canStop(s)"
                variant="outline"
                size="sm"
                :class="ICON_BUTTON"
                :disabled="busy !== null"
                :aria-label="$t('overview.services.restartNamed', { name: label(s) })"
                :title="$t('common.restart')"
                @click="act(s, 'restart')"
              >
                <Spinner v-if="busy === `restart:${s.service}`" />
                <RotateCw v-else />
              </Button>
              <Button
                v-else-if="canStart(s)"
                variant="outline"
                size="sm"
                class="h-7 gap-1.5 px-2.5"
                :disabled="busy !== null"
                :aria-label="$t('overview.services.startNamed', { name: label(s) })"
                @click="act(s, 'start')"
              >
                <Spinner v-if="busy === `start:${s.service}`" class="!size-3" />
                <Play v-else class="!size-3 fill-current text-success" /> {{ $t("common.start") }}
              </Button>
              <Button
                variant="ghost"
                size="sm"
                :class="CHEVRON"
                :aria-label="$t('overview.runtimes.openNamed', { name: label(s) })"
                @click="openService(s)"
              >
                <ChevronRight />
              </Button>
            </span>
          </li>
          <li v-if="mail" data-testid="mail-row" :class="ROW">
            <span class="flex min-w-0 items-center gap-2.5">
              <span :class="cn('size-1.5 shrink-0 rounded-full', mail.dot)" aria-hidden="true" />
              <span
                :class="cn('truncate text-[13px]', mail.listening ? 'font-semibold' : 'text-muted-foreground')"
              >
                {{ $t("overview.runtimes.mail") }}
              </span>
            </span>
            <span :class="MONO">{{ mail.version }}</span>
            <span :class="MONO" :title="mail.state">{{ mail.state }}</span>
            <span class="flex items-center justify-end">
              <RouterLink
                to="/mail"
                :class="CHEVRON"
                :aria-label="$t('overview.runtimes.openNamed', { name: $t('overview.runtimes.mail') })"
              >
                <ChevronRight />
              </RouterLink>
            </span>
          </li>
        </ul>
      </template>
    </section>
  </TooltipProvider>
</template>
