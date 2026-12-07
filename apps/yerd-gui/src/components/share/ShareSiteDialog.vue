<script setup lang="ts">
import { useI18n } from "vue-i18n";
import { computed, ref, watch } from "vue";
import { Globe, KeyRound, Link, Lock } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import Combobox from "@/components/ui/Combobox.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { Site, TunnelProvider, TunnelProviderStatus } from "@/ipc/types";
import { PROVIDER_ORDER, providerName, readinessDot, readinessLabel } from "@/lib/providers";
import {
  hostPlaceholder,
  isShareHostname,
  ngrokDomainHolder,
  scheme,
  type ShareItem,
  type ShareKind,
  suggestedHost,
} from "@/lib/share";
import { cn, joinWithAnd } from "@/lib/utils";

import ProviderTile from "./providers/ProviderTile.vue";

/** What the dialog asks the view to share. `hostname` is set for a domain
 *  share; `randomUrl` asks an ngrok share to ignore the static domain. */
export interface ShareRequest {
  site: string;
  provider: TunnelProvider;
  kind: ShareKind;
  hostname: string | null;
  randomUrl: boolean;
}

/**
 * The one-step Share a site dialog: pick a site, a provider, then how its URL
 * is chosen. Cloudflare offers a Quick link (a temporary trycloudflare.com URL)
 * or Your domain (a hostname on the account's zone through the domain tunnel,
 * which follows the site until edited). ngrok offers its static domain, when
 * one is configured and free, or the URL ngrok assigns to the account. zrok
 * gives a new public URL each start. A provider that is not ready replaces the URL choice with a
 * "Set up" call to action, or with a Retry when the provider list failed to
 * load. While the share is in flight the dialog stays open
 * and locked; the view closes it on success.
 */
const props = defineProps<{
  open: boolean;
  sites: Site[];
  /** Every current share, for the taken sites and the already-shared note. */
  items: ShareItem[];
  providers: TunnelProviderStatus[];
  /** Why the provider list failed to load, when it did. */
  providersError?: string | null;
  defaultProvider: TunnelProvider;
  initialSite?: string | null;
  initialProvider?: TunnelProvider | null;
  zone: string | null;
  /** Whether a Cloudflare account is connected and a tunnel exists. */
  domainReady: boolean;
  tld: string;
  /** A share from this dialog is in flight. */
  busy: boolean;
  /** Another action is in flight or the daemon is down. */
  locked: boolean;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  share: [request: ShareRequest];
  setup: [provider: TunnelProvider];
  "retry-providers": [];
}>();

const { t } = useI18n();

const provider = ref<TunnelProvider>("cloudflare");
const kind = ref<ShareKind>("quick");
const site = ref<string | null>(null);
const hostname = ref("");
const hostEdited = ref(false);
const urlChoice = ref<"static" | "random">("random");

const statusOf = (p: TunnelProvider) => props.providers.find((s) => s.provider === p) ?? null;
const ready = (p: TunnelProvider) => statusOf(p)?.readiness === "ready";
const providerReady = computed(() => ready(provider.value));
const ngrokDomain = computed(() => statusOf("ngrok")?.domain ?? null);
const domainHolder = computed(() => ngrokDomainHolder(props.items, ngrokDomain.value));
const staticFree = computed(() => !!ngrokDomain.value && domainHolder.value === null);

function resetUrlChoice(): void {
  urlChoice.value = staticFree.value ? "static" : "random";
}

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    provider.value = props.initialProvider ?? props.defaultProvider;
    kind.value = "quick";
    site.value = props.initialSite ?? null;
    hostname.value = "";
    hostEdited.value = false;
    resetUrlChoice();
  },
  { immediate: true },
);

const taken = computed(
  () =>
    new Set(props.items.filter((i) => i.provider === provider.value && i.kind === kind.value).map((i) => i.site)),
);

const options = computed(() =>
  props.sites
    .filter((s) => !taken.value.has(s.name))
    .map((s) => ({ value: s.name, label: s.name, sublabel: `PHP ${s.php}${s.secure ? " · https" : ""}` })),
);

const chosen = computed(() => props.sites.find((s) => s.name === site.value));

watch([kind, provider], () => {
  if (site.value && taken.value.has(site.value)) site.value = null;
});

watch(provider, (next) => {
  if (next !== "cloudflare") kind.value = "quick";
  resetUrlChoice();
});

watch(staticFree, (free) => {
  if (!free && urlChoice.value === "static") urlChoice.value = "random";
});

watch([site, () => props.zone], ([name, zone]) => {
  if (!hostEdited.value) hostname.value = name ? suggestedHost(name, zone) : "";
});

/** The other providers the chosen site is already shared through. */
const sharedElsewhere = computed(() => {
  const name = site.value;
  if (!name) return [];
  const others = props.items.filter((i) => i.site === name && i.provider !== provider.value).map((i) => i.provider);
  return PROVIDER_ORDER.filter((p) => others.includes(p)).map(providerName);
});

function editHost(value: string): void {
  hostname.value = value;
  hostEdited.value = true;
}

function pick(next: ShareKind): void {
  if (next === "domain" && !props.domainReady) return;
  kind.value = next;
}

function pickUrl(next: "static" | "random"): void {
  if (next === "static" && !staticFree.value) return;
  urlChoice.value = next;
}

const canShare = computed(() => {
  if (!site.value || props.locked || !providerReady.value) return false;
  if (provider.value !== "cloudflare" || kind.value === "quick") return true;
  return props.domainReady && isShareHostname(hostname.value, props.zone);
});

const hostHint = computed(() => {
  if (!props.zone) return t("share.dialog.zoneUnknown");
  const host = hostname.value.trim();
  if (host && !isShareHostname(host, props.zone)) return t("share.dialog.hostOnZone", { zone: props.zone });
  return null;
});

function onOpen(open: boolean): void {
  if (!props.busy) emit("update:open", open);
}

function submit(): void {
  if (!canShare.value || !site.value) return;
  const domain = provider.value === "cloudflare" && kind.value === "domain";
  emit("share", {
    site: site.value,
    provider: provider.value,
    kind: kind.value,
    hostname: domain ? hostname.value.trim() : null,
    randomUrl: provider.value === "ngrok" && !!ngrokDomain.value && urlChoice.value === "random",
  });
}

const LABEL = "mb-1.5 block text-xs font-medium";
const CARD_BTN =
  "flex min-h-24 min-w-0 flex-col gap-1.5 rounded-lg border px-3.5 py-3 text-left transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60";
const OPTION_BTN =
  "flex w-full items-start gap-3 rounded-lg border px-3.5 py-2.5 text-left transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60";
</script>

<template>
  <DialogFrame :open="open" :title="$t('share.dialog.title')" width="lg" @update:open="onOpen">
    <div class="space-y-4">
      <div>
        <span :class="LABEL">{{ $t("share.columns.site") }}</span>
        <Combobox
          v-model="site"
          :options="options"
          :placeholder="$t('share.dialog.chooseSite')"
          :search-placeholder="$t('share.dialog.searchSites')"
          :empty-text="$t('share.dialog.noSitesLeft')"
          :aria-label="$t('share.columns.site')"
          :disabled="busy"
        />
      </div>

      <div>
        <span :class="LABEL">{{ $t("share.columns.provider") }}</span>
        <div class="grid grid-cols-3 gap-2" role="radiogroup" :aria-label="$t('share.columns.provider')">
          <button
            v-for="p in PROVIDER_ORDER"
            :key="p"
            type="button"
            role="radio"
            :aria-checked="provider === p"
            :data-provider="p"
            :disabled="busy"
            :class="cn(CARD_BTN, 'min-h-0', provider === p ? 'border-brand bg-brand/[0.14]' : 'bg-background hover:bg-accent/60')"
            @click="provider = p"
          >
            <ProviderTile :provider="p" />
            <span class="text-[13px] font-semibold">{{ providerName(p) }}</span>
            <span v-if="providersError" class="text-xs text-muted-foreground">{{ $t("share.dialog.statusUnknown") }}</span>
            <span v-else class="flex items-center gap-1.5 text-xs text-muted-foreground">
              <span
                :class="cn('size-1.5 shrink-0 rounded-full', readinessDot(statusOf(p)?.readiness ?? 'not_installed'))"
                aria-hidden="true"
              />
              {{ readinessLabel(statusOf(p)?.readiness ?? "not_installed") }}
            </span>
          </button>
        </div>
      </div>

      <div
        v-if="providersError"
        class="flex items-center gap-3 rounded-lg border border-destructive/40 bg-destructive/10 px-3.5 py-3"
        data-testid="providers-error"
      >
        <div class="min-w-0 flex-1">
          <p class="text-[13px] font-semibold">{{ $t("share.cards.loadFailed") }}</p>
          <p class="mt-0.5 text-xs text-muted-foreground">{{ providersError }}</p>
        </div>
        <Button variant="outline" size="sm" :disabled="busy" data-testid="providers-retry" @click="emit('retry-providers')">
          {{ $t("common.retry") }}
        </Button>
      </div>

      <div
        v-else-if="!providerReady"
        class="flex items-center gap-3 rounded-lg border border-warning/40 bg-warning/10 px-3.5 py-3"
        data-testid="provider-not-ready"
      >
        <div class="min-w-0 flex-1">
          <p class="text-[13px] font-semibold">{{ $t("share.dialog.needsSetup", { provider: providerName(provider) }) }}</p>
          <p class="mt-0.5 text-xs text-muted-foreground">{{ $t("share.dialog.needsSetupHint") }}</p>
        </div>
        <Button variant="outline" size="sm" :disabled="busy" data-testid="provider-setup" @click="emit('setup', provider)">
          <KeyRound /> {{ $t("share.dialog.setUp", { provider: providerName(provider) }) }}
        </Button>
      </div>

      <div v-else-if="provider === 'cloudflare'">
        <span :class="LABEL">{{ $t("share.dialog.url") }}</span>
        <div class="grid grid-cols-2 gap-2" role="radiogroup" :aria-label="$t('share.dialog.url')">
          <button
            type="button"
            role="radio"
            :aria-checked="kind === 'quick'"
            data-kind="quick"
            :disabled="busy"
            :class="cn(CARD_BTN, kind === 'quick' ? 'border-brand bg-brand/[0.14]' : 'bg-background hover:bg-accent/60')"
            @click="pick('quick')"
          >
            <span class="flex items-center gap-2 text-[13px] font-semibold">
              <Link class="size-3.5 text-muted-foreground" aria-hidden="true" /> {{ $t("share.kind.quickLink") }}
            </span>
            <span class="text-xs text-muted-foreground">{{ $t("share.dialog.quickDetail") }}</span>
          </button>
          <button
            type="button"
            role="radio"
            :aria-checked="kind === 'domain'"
            data-kind="domain"
            :disabled="busy || !domainReady"
            :class="cn(CARD_BTN, kind === 'domain' ? 'border-brand bg-brand/[0.14]' : 'bg-background hover:bg-accent/60 disabled:hover:bg-background')"
            @click="pick('domain')"
          >
            <span class="flex items-center gap-2 text-[13px] font-semibold">
              <Globe class="size-3.5 text-muted-foreground" aria-hidden="true" /> {{ $t("share.kind.yourDomain") }}
            </span>
            <span class="text-xs text-muted-foreground" data-testid="domain-detail">
              <template v-if="domainReady">
                {{ zone ? $t("share.dialog.domainDetail", { zone }) : $t("share.dialog.domainDetailNoZone") }}
              </template>
              <template v-else>{{ $t("share.dialog.domainNeeds") }}</template>
            </span>
          </button>
        </div>
      </div>

      <div v-else-if="provider === 'ngrok' && ngrokDomain">
        <span :class="LABEL">{{ $t("share.dialog.url") }}</span>
        <div class="flex flex-col gap-2" role="radiogroup" :aria-label="$t('share.dialog.url')">
          <button
            type="button"
            role="radio"
            :aria-checked="urlChoice === 'static'"
            data-url="static"
            :disabled="busy || !staticFree"
            :class="cn(OPTION_BTN, urlChoice === 'static' ? 'border-brand bg-brand/[0.14]' : 'bg-background hover:bg-accent/60 disabled:hover:bg-background')"
            @click="pickUrl('static')"
          >
            <span class="min-w-0">
              <span class="block text-[13px] font-semibold">{{ $t("share.dialog.staticDomain") }}</span>
              <span class="block truncate font-mono text-xs text-muted-foreground">{{ ngrokDomain }}</span>
              <span v-if="domainHolder" class="block text-xs text-warning" data-testid="static-in-use">
                {{ $t("share.dialog.inUseBy", { site: domainHolder }) }}
              </span>
            </span>
          </button>
          <button
            type="button"
            role="radio"
            :aria-checked="urlChoice === 'random'"
            data-url="random"
            :disabled="busy"
            :class="cn(OPTION_BTN, urlChoice === 'random' ? 'border-brand bg-brand/[0.14]' : 'bg-background hover:bg-accent/60')"
            @click="pickUrl('random')"
          >
            <span class="min-w-0">
              <span class="block text-[13px] font-semibold">{{ $t("share.kind.accountUrl") }}</span>
              <span class="block text-xs text-muted-foreground">{{ $t("share.kindDetail.ngrokAccount") }}</span>
            </span>
          </button>
        </div>
      </div>

      <div v-else>
        <span :class="LABEL">{{ $t("share.dialog.url") }}</span>
        <p class="text-xs text-muted-foreground" data-testid="url-line">
          <template v-if="provider === 'ngrok'">{{ $t("share.dialog.ngrokLine") }}</template>
          <template v-else>{{ $t("share.dialog.zrokLine") }}</template>
        </p>
      </div>

      <div v-if="providerReady && provider === 'cloudflare' && kind === 'domain'">
        <label :class="LABEL" for="share-hostname">{{ $t("share.dialog.publicHostname") }}</label>
        <Input
          id="share-hostname"
          class="font-mono"
          :model-value="hostname"
          :placeholder="hostPlaceholder(zone)"
          :disabled="busy"
          @update:model-value="editHost"
        />
        <p v-if="hostHint" class="mt-1.5 text-xs text-warning" data-testid="host-hint">{{ hostHint }}</p>
      </div>

      <InfoBanner v-if="site && sharedElsewhere.length" data-testid="shared-elsewhere">
        {{ $t("share.dialog.sharedElsewhere", { site, providers: joinWithAnd(sharedElsewhere) }) }}
      </InfoBanner>

      <p v-if="chosen" class="flex items-center gap-2 text-xs text-muted-foreground" data-testid="share-publishes">
        <Lock class="size-3.5 shrink-0" aria-hidden="true" />
        {{ $t("share.dialog.publishes", { host: `${chosen.name}.${tld}`, scheme: scheme(chosen), provider: providerName(provider) }) }}
      </p>
    </div>

    <template #footer>
      <Button variant="outline" :disabled="busy" @click="onOpen(false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canShare" data-testid="share-submit" @click="submit">
        <Spinner v-if="busy" class="size-4" />
        <Globe v-else />
        {{ $t("share.dialog.share") }}
      </Button>
    </template>
  </DialogFrame>
</template>
