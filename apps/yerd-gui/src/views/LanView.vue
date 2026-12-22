<script setup lang="ts">
import { Copy, KeyRound, Plus, RefreshCw, Wifi } from "lucide-vue-next";
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import LanSiteCard from "@/components/lan/LanSiteCard.vue";
import PageHeader from "@/components/PageHeader.vue";
import Button from "@/components/ui/Button.vue";
import EmptyState from "@/components/ui/EmptyState.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Select from "@/components/ui/Select.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { CARD, SECTION_LABEL } from "@/components/ui/styles";
import Switch from "@/components/ui/Switch.vue";
import { restartAndAwait } from "@/composables/restartAndAwait";
import { useDaemon } from "@/composables/useDaemon";
import { usePoll } from "@/composables/usePoll";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { useResource } from "@/composables/useResource";
import { useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import {
  closeSiteOnLan,
  IpcError,
  listLanSites,
  mintRemoteSetupCode,
  openInBrowser,
  openSiteOnLan,
  setLanEnabled,
  sitesAndParked,
} from "@/ipc/client";
import type { LanSite, RemoteSetupCode } from "@/ipc/types";
import { codeMinutesLeft, ELEVATE_LAN_COMMAND, openableSites, remoteSetupCommand } from "@/lib/lan";
import { registerViewActions } from "@/lib/shortcuts/useViewActions";
import { copyUrlWithToast, copyWithToast } from "@/lib/toastActions";
import { cn } from "@/lib/utils";

/**
 * The LAN page: turn LAN mode on and off (which restarts the daemon), see the
 * LAN address and the remote-setup listener, mint a remote-setup code for
 * another computer, and open sites on their own LAN ports with a QR code each.
 */
const { t } = useI18n();
const toast = useToast();
const daemon = useDaemon();
const { report, connected } = daemon;
const { isMac } = usePlatform();
const tld = useTld();

const { data: siteData, refresh: refreshSites } = useResource("sites", sitesAndParked);

const lanSites = ref<LanSite[]>([]);
const running = ref<boolean | null>(null);
const loaded = ref(false);
const switching = ref(false);
const busy = ref<string | null>(null);
const picked = ref("");
const setup = ref<RemoteSetupCode | null>(null);
const setupDeadline = ref(0);
const now = ref(Date.now());
const minting = ref(false);
let ticker: ReturnType<typeof setInterval> | undefined;
let actionSeq = 0;

/** LAN mode as saved in config. */
const saved = computed(() => report.value?.lan_enabled === true);
/** LAN mode as the running daemon started with it, which lags `saved` until a
 *  restart succeeds. Not tied to the LAN address being found, so the switch
 *  always offers the opposite of what is running. Falls back to `saved` before
 *  the first load. */
const enabled = computed(() => running.value ?? saved.value);
const restartNeeded = computed(() => running.value !== null && report.value !== null && saved.value !== running.value);
const minutesLeft = computed(() => (setup.value ? codeMinutesLeft(setupDeadline.value, now.value) : null));
const online = computed(() => connected.value === true);
const candidates = computed(() => openableSites(siteData.value?.sites ?? [], lanSites.value));
const pickOptions = computed(() => [
  { value: "", label: t("lan.pickSite") },
  ...candidates.value.map((name) => ({ value: name, label: name })),
]);
const command = computed(() =>
  setup.value ? remoteSetupCommand(setup.value.url, setup.value.script_sha256) : "",
);

async function loadSites(): Promise<void> {
  actionSeq += 1;
  try {
    const listed = await listLanSites();
    lanSites.value = listed.sites;
    running.value = listed.running;
  } catch (e) {
    toast.error(t("lan.loadFailed"), (e as IpcError).message);
  } finally {
    loaded.value = true;
  }
}

/** Background re-read for sites opened or closed by another client (the
 *  CLI). Failures go to usePoll, which keeps the last list without a toast.
 *  A result is dropped when a page action or a full reload started while it
 *  was in flight, so it can't bring back a site the user just closed or
 *  replace a newer list. */
async function pollSites(): Promise<void> {
  if (!loaded.value || !online.value || busy.value !== null || switching.value) return;
  const seq = actionSeq;
  const listed = await listLanSites();
  if (seq !== actionSeq || busy.value !== null || switching.value) return;
  lanSites.value = listed.sites;
}

async function reload(): Promise<void> {
  await Promise.all([loadSites(), daemon.refresh(), refreshSites({ force: true })]);
}

function clearSetup(): void {
  setup.value = null;
  if (ticker !== undefined) {
    clearInterval(ticker);
    ticker = undefined;
  }
}

async function toggleMode(on: boolean): Promise<void> {
  actionSeq += 1;
  switching.value = true;
  clearSetup();
  try {
    await setLanEnabled(on);
    const restart = await restartAndAwait(daemon);
    if (!restart.ok) {
      toast.error(t("lan.toggleFailed"), restart.message ?? t("lan.restartTimeout"));
      return;
    }
    toast.success(on ? t("lan.turnedOn") : t("lan.turnedOff"));
  } catch (e) {
    toast.error(t("lan.toggleFailed"), (e as IpcError).message);
  } finally {
    await loadSites();
    switching.value = false;
  }
}

async function mint(): Promise<void> {
  minting.value = true;
  try {
    const code = await mintRemoteSetupCode();
    clearSetup();
    now.value = Date.now();
    setupDeadline.value = now.value + code.expires_in_secs * 1000;
    setup.value = code;
    ticker = setInterval(() => {
      now.value = Date.now();
      if (minutesLeft.value === null && ticker !== undefined) {
        clearInterval(ticker);
        ticker = undefined;
      }
    }, 1000);
  } catch (e) {
    toast.error(t("lan.codeFailed"), (e as IpcError).message);
  } finally {
    minting.value = false;
  }
}

async function openPicked(): Promise<void> {
  const site = picked.value;
  if (!site) return;
  actionSeq += 1;
  busy.value = `open:${site}`;
  try {
    const opened = await openSiteOnLan(site);
    lanSites.value = [...lanSites.value.filter((s) => s.site !== opened.site), opened].sort((a, b) =>
      a.site.localeCompare(b.site),
    );
    picked.value = "";
  } catch (e) {
    toast.error(t("lan.openFailed", { site }), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

async function close(site: string): Promise<void> {
  actionSeq += 1;
  busy.value = `close:${site}`;
  try {
    await closeSiteOnLan(site);
    lanSites.value = lanSites.value.filter((s) => s.site !== site);
    toast.success(t("lan.closed", { site }));
  } catch (e) {
    toast.error(t("lan.closeFailed", { site }), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

usePoll(pollSites, 5000);

onMounted(() => {
  void loadPlatform();
  void loadSites();
});
onUnmounted(registerViewActions({ refresh: () => void reload() }));
onUnmounted(clearSetup);

/** A restart started elsewhere (`yerd lan enable`, Settings) changes what the
 *  daemon runs with, so re-read it whenever a new daemon process appears. */
watch(
  () => report.value?.boot_id,
  (boot, prev) => {
    if (boot != null && prev != null && boot !== prev) void loadSites();
  },
);

const ROW = "flex items-center justify-between gap-4 py-2 text-[13px]";
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <PageHeader :title="$t('nav.lan')" docs="/reference/cli/lan">
      <template #actions>
        <Button
          variant="outline"
          size="icon"
          class="size-8 shrink-0"
          :aria-label="$t('common.refresh')"
          :disabled="!online"
          @click="reload"
        >
          <RefreshCw />
        </Button>
      </template>
    </PageHeader>

    <div class="scrollbar-slim min-h-0 flex-1 overflow-y-auto">
      <div class="mx-auto flex max-w-[860px] flex-col gap-5 px-7 py-6">
        <section :class="cn(CARD, 'p-5')" data-testid="lan-mode">
          <div class="flex items-start justify-between gap-4">
            <div class="min-w-0">
              <h2 class="text-[15px] font-semibold">{{ $t("lan.mode") }}</h2>
              <p class="mt-1 text-[13px] text-muted-foreground">{{ $t("lan.modeHint") }}</p>
            </div>
            <div class="flex shrink-0 items-center gap-2">
              <Spinner v-if="switching" class="size-4" />
              <Switch
                :model-value="enabled"
                :disabled="!online || switching"
                :aria-label="$t('lan.mode')"
                @update:model-value="toggleMode"
              />
            </div>
          </div>

          <div v-if="enabled" class="mt-4 divide-y border-t" data-testid="lan-status">
            <div :class="ROW">
              <span class="text-muted-foreground">{{ $t("lan.address") }}</span>
              <span v-if="report?.lan_ip" class="font-mono">{{ report.lan_ip }}</span>
              <span v-else class="text-warning">{{ $t("lan.addressUnknown") }}</span>
            </div>
            <div v-if="report?.lan_setup_bound !== undefined" :class="ROW">
              <span class="text-muted-foreground">{{ $t("lan.setupListener") }}</span>
              <span :class="report?.lan_setup_bound ? 'text-success' : 'text-warning'">
                {{ report?.lan_setup_bound ? $t("lan.listening") : $t("lan.notBound") }}
              </span>
            </div>
          </div>
          <InfoBanner v-if="restartNeeded && !switching" class="mt-4" data-testid="lan-restart-needed">
            {{ saved ? $t("lan.restartNeededOn") : $t("lan.restartNeededOff") }}
          </InfoBanner>
          <InfoBanner v-if="enabled" class="mt-4">
            {{ isMac ? $t("lan.firewallMac") : $t("lan.firewallLinux") }}
          </InfoBanner>
          <div v-if="enabled && isMac" class="mt-3" data-testid="lan-elevate">
            <p class="text-[13px] text-muted-foreground">{{ $t("lan.elevateHint", { tld }) }}</p>
            <div class="mt-2 flex items-center gap-2 rounded-md border bg-sidebar p-3">
              <code class="min-w-0 flex-1 break-all font-mono text-xs">{{ ELEVATE_LAN_COMMAND }}</code>
              <Button
                variant="outline"
                size="icon"
                class="size-8 shrink-0"
                :aria-label="$t('common.copy')"
                @click="copyWithToast(ELEVATE_LAN_COMMAND, { title: $t('lan.copiedCommand') })"
              >
                <Copy />
              </Button>
            </div>
          </div>
        </section>

        <section :class="cn(CARD, 'p-5')" data-testid="lan-setup">
          <div class="flex items-start justify-between gap-4">
            <div class="min-w-0">
              <h2 class="text-[15px] font-semibold">{{ $t("lan.setupTitle") }}</h2>
              <p class="mt-1 text-[13px] text-muted-foreground">{{ $t("lan.setupHint", { tld }) }}</p>
            </div>
            <Button
              size="sm"
              class="shrink-0"
              :disabled="!online || !enabled || !report?.lan_ip || minting"
              data-action="mint"
              @click="mint"
            >
              <Spinner v-if="minting" class="size-4" />
              <KeyRound v-else />
              {{ $t("lan.createCode") }}
            </Button>
          </div>
          <div v-if="setup && minutesLeft !== null" class="mt-4" data-testid="lan-setup-command">
            <div class="flex items-start gap-2 rounded-md border bg-sidebar p-3">
              <code class="min-w-0 flex-1 break-all font-mono text-xs leading-relaxed">{{ command }}</code>
              <Button
                variant="outline"
                size="icon"
                class="size-8 shrink-0"
                :aria-label="$t('common.copy')"
                @click="copyWithToast(command, { title: $t('lan.copiedCommand') })"
              >
                <Copy />
              </Button>
            </div>
            <p class="mt-2 text-xs text-faint">{{ $t("lan.codeExpires", { minutes: minutesLeft }) }}</p>
          </div>
          <p v-else-if="setup" class="mt-4 text-[13px] text-warning" data-testid="lan-setup-expired">
            {{ $t("lan.codeExpired") }}
          </p>
        </section>

        <section class="flex flex-col gap-3" data-testid="lan-sites">
          <div class="flex items-end justify-between gap-4">
            <div class="min-w-0">
              <h2 :class="SECTION_LABEL">{{ $t("lan.sitesTitle") }}</h2>
              <p class="mt-1 text-[13px] text-muted-foreground">{{ $t("lan.sitesHint", { tld }) }}</p>
            </div>
            <div class="flex shrink-0 items-center gap-2">
              <Select
                v-model="picked"
                :options="pickOptions"
                :disabled="!online || candidates.length === 0"
                :aria-label="$t('lan.pickSite')"
                class="h-8 w-48"
              />
              <Button
                size="sm"
                :disabled="!online || !picked || busy !== null"
                data-action="open-site"
                @click="openPicked"
              >
                <Spinner v-if="busy === `open:${picked}`" class="size-4" />
                <Plus v-else />
                {{ $t("lan.openSite") }}
              </Button>
            </div>
          </div>

          <div v-if="!loaded" class="flex justify-center py-8"><Spinner class="size-5" /></div>
          <EmptyState v-else-if="lanSites.length === 0" :icon="Wifi" :title="$t('lan.noSites')" />
          <template v-else>
            <LanSiteCard
              v-for="s in lanSites"
              :key="s.site"
              :site="s"
              :closing="busy === `close:${s.site}`"
              :disabled="!online || busy !== null"
              @copy="copyUrlWithToast"
              @open="openInBrowser"
              @close="close"
            />
          </template>
        </section>
      </div>
    </div>
  </div>
</template>
