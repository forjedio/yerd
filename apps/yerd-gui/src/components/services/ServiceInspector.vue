<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Ellipsis, FileText, Play, RotateCw, Square, Trash2, X } from "lucide-vue-next";

import ServiceBucketsCard from "@/components/services/ServiceBucketsCard.vue";
import ServiceConnectCard from "@/components/services/ServiceConnectCard.vue";
import ServiceCredentialsCard from "@/components/services/ServiceCredentialsCard.vue";
import ServiceDatabasesCard from "@/components/services/ServiceDatabasesCard.vue";
import ServiceOverridesCard from "@/components/services/ServiceOverridesCard.vue";
import Button from "@/components/ui/Button.vue";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import InspectorFrame from "@/components/ui/InspectorFrame.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { CARD, INSPECTOR_TOOL } from "@/components/ui/styles";
import type { S3StorageState } from "@/composables/useS3Storage";
import type { ServiceStatus, SiteEntry, StatusReport } from "@/ipc/types";
import {
  address,
  canStart,
  canStop,
  connectKind,
  defaultConnectDb,
  hasVersion,
  headerStatus,
  isInstalled,
  isPerSite,
  isS3,
  siteDomain,
  uninstallVersion,
  versionLabel,
} from "@/lib/services";
import { cn, runStateDotClass } from "@/lib/utils";

/** The view's database list for one SQL engine. */
export interface DatabaseListState {
  names: string[] | null;
  loading: boolean;
  error: string | null;
}

/**
 * The Services inspector: the selected service's header (status, Logs and the
 * Start / Restart / Stop that apply, the `···` menu), the facts strip (address,
 * version or site, Start with Yerd) and the cards for its kind: Databases,
 * Connect and Config overrides for a SQL engine, Connect and overrides for a
 * cache or search engine, Buckets, Connect and Credentials for S3 storage, and
 * Reverb's two-column Connect block. In `panel`
 * mode it sits beside the list; in `drawer` mode it slides over the window
 * (760px, for the two columns), and Escape is left to an open menu inside it.
 */
const props = defineProps<{
  mode: "panel" | "drawer";
  shown: boolean;
  service: ServiceStatus | null;
  databases: DatabaseListState;
  report: StatusReport | null;
  sites: SiteEntry[];
  tld: string;
  /** The view's in-flight action key, e.g. `restart:postgres`. */
  busy: string | null;
  /** The view's S3 buckets, stats and credentials, used when the service is S3. */
  s3?: S3StorageState;
}>();

const emit = defineEmits<{
  close: [];
  start: [];
  stop: [];
  restart: [];
  logs: [];
  editPort: [];
  changeVersion: [];
  update: [];
  toggleAutostart: [enabled: boolean];
  uninstall: [];
  remove: [];
  databasesChanged: [];
  bucketsChanged: [];
  bucketDropped: [name: string];
  openSite: [site: SiteEntry];
}>();

const drawer = computed(() => props.mode === "drawer");
const headerMenuOpen = ref(false);
const databasesLayerOpen = ref(false);
const connectDb = ref("");
const bucketsLayerOpen = ref(false);
const connectBucket = ref("");

const EMPTY_S3: S3StorageState = {
  buckets: { names: null, loading: false, error: null },
  stats: {},
  credentials: null,
};
const s3State = computed(() => props.s3 ?? EMPTY_S3);
const s3Endpoint = computed(
  () => s3State.value.credentials?.endpoint ?? `http://127.0.0.1:${props.service?.port ?? 0}`,
);

function isLayerOpen(): boolean {
  return headerMenuOpen.value || databasesLayerOpen.value || bucketsLayerOpen.value;
}

watch(
  [() => props.service?.service, () => s3State.value.buckets.names],
  ([id, names], [prevId]) => {
    const list = names ?? [];
    if (id !== prevId || !list.includes(connectBucket.value)) connectBucket.value = list[0] ?? "";
  },
  { immediate: true },
);

watch(
  [() => props.service?.service, () => props.databases.names],
  ([id, names], [prevId]) => {
    const list = names ?? [];
    if (id !== prevId || !list.includes(connectDb.value)) connectDb.value = defaultConnectDb(list);
  },
  { immediate: true },
);

const id = computed(() => props.service?.service ?? "");
const perSite = computed(() => !!props.service && isPerSite(props.service));
const rowBusy = computed(() => props.busy?.endsWith(`:${id.value}`) ?? false);
const installed = computed(() => !!props.service && isInstalled(props.service));
const state = computed(() => props.service?.state);
const linkedSite = computed(() => props.sites.find((s) => s.name === props.service?.site) ?? null);
const kind = computed(() => (props.service ? connectKind(props.service) : "none"));
const hasConnect = computed(() => kind.value !== "none");
const hasOverrides = computed(() => props.service?.supports_overrides === true);
const hasDatabases = computed(() => props.service?.supports_databases === true && !perSite.value);
const hasBuckets = computed(() => !!props.service && isS3(props.service));

function actionBusy(action: string): boolean {
  return props.busy === `${action}:${id.value}`;
}

const CELL = "flex min-w-0 flex-col justify-center gap-1 px-[18px] py-3";
const CELL_LABEL = "text-[11px] font-medium uppercase tracking-[0.6px] text-faint";
const LINK =
  "shrink-0 rounded text-xs font-medium text-brand hover:underline focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:text-faint";
</script>

<template>
  <InspectorFrame
    :mode="mode"
    :shown="shown"
    :label="$t('services.inspector.label')"
    testid="service-inspector"
    backdrop-class="service-inspector-backdrop"
    wide-drawer
    :layer-open="isLayerOpen"
    @close="emit('close')"
  >
    <div v-if="service" :key="service.service" class="flex flex-1 flex-col px-7 pb-6 pt-6">
      <div class="flex items-start gap-3" data-testid="service-header">
        <div class="min-w-0 flex-1">
          <h2 class="flex items-baseline gap-2.5">
            <span class="truncate text-[22px] font-semibold leading-tight tracking-[-0.2px]">
              {{ service.display_name }}
            </span>
            <span v-if="hasVersion(service)" class="shrink-0 font-mono text-[15px] text-muted-foreground">
              {{ versionLabel(service) }}
            </span>
            <span v-else-if="service.site" class="truncate font-mono text-[15px] text-muted-foreground">
              {{ siteDomain(service, tld, sites) }}
            </span>
          </h2>
          <p class="mt-1.5 flex items-center gap-1.5 text-xs text-muted-foreground" data-testid="service-status">
            <span :class="cn('size-1.5 shrink-0 rounded-full', runStateDotClass(service.state))" aria-hidden="true" />
            {{ headerStatus(service) }}
          </p>
          <p
            v-if="service.state === 'failed' && service.error"
            class="mt-1 line-clamp-2 text-xs text-destructive"
            :title="service.error"
            data-testid="service-error"
          >
            {{ service.error }}
          </p>
        </div>

        <div class="flex shrink-0 items-center gap-2">
          <Button variant="outline" :class="INSPECTOR_TOOL" data-action="logs" @click="emit('logs')">
            <FileText /> {{ $t("services.logs.title") }}
          </Button>
          <Button
            v-if="canStart(service)"
            :variant="state === 'stopped' ? 'default' : 'outline'"
            :class="INSPECTOR_TOOL"
            :disabled="rowBusy"
            data-action="start"
            @click="emit('start')"
          >
            <Spinner v-if="actionBusy('start')" class="size-4" />
            <Play v-else />
            {{ $t("common.start") }}
          </Button>
          <Button
            v-if="state === 'running'"
            variant="outline"
            :class="INSPECTOR_TOOL"
            :disabled="rowBusy"
            data-action="restart"
            @click="emit('restart')"
          >
            <Spinner v-if="actionBusy('restart')" class="size-4" />
            <RotateCw v-else />
            {{ $t("common.restart") }}
          </Button>
          <Button
            v-if="canStop(service)"
            variant="outline"
            :class="INSPECTOR_TOOL"
            :disabled="rowBusy"
            data-action="stop"
            @click="emit('stop')"
          >
            <Spinner v-if="actionBusy('stop')" class="size-4" />
            <Square v-else />
            {{ $t("common.stop") }}
          </Button>
          <DropdownMenu v-model:open="headerMenuOpen" @vue:before-unmount="headerMenuOpen = false">
            <DropdownMenuTrigger as-child>
              <Button
                variant="outline"
                size="icon"
                class="size-[34px] shrink-0"
                :aria-label="$t('services.inspector.moreActions', { name: service.display_name })"
              >
                <Ellipsis />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" class="w-[220px]">
              <DropdownMenuItem
                v-if="perSite"
                :disabled="rowBusy"
                class="text-destructive focus:bg-destructive/10 focus:text-destructive"
                data-action="remove"
                @select="emit('remove')"
              >
                <Trash2 class="size-4" /> {{ $t("services.inspector.removeInstance") }}
              </DropdownMenuItem>
              <DropdownMenuItem
                v-else
                :disabled="rowBusy"
                class="text-destructive focus:bg-destructive/10 focus:text-destructive"
                data-action="uninstall"
                @select="emit('uninstall')"
              >
                <Trash2 class="size-4" />
                {{ $t("services.inspector.uninstall", { name: service.display_name, version: uninstallVersion(service) }) }}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
          <Button
            v-if="drawer"
            variant="outline"
            size="icon"
            class="size-[34px] shrink-0"
            :aria-label="$t('services.inspector.close')"
            @click="emit('close')"
          >
            <X />
          </Button>
        </div>
      </div>

      <InfoBanner
        v-if="service.update_available && !perSite"
        variant="update"
        class="mt-5"
        data-testid="service-update-banner"
      >
        <p class="font-medium">
          {{ $t("services.update.bannerTitle", { version: service.update_available }) }}
        </p>
        <p class="text-muted-foreground">{{ $t("services.update.bannerBody") }}</p>
        <template #action>
          <Button size="sm" data-action="update" :disabled="rowBusy" @click="emit('update')">
            <Spinner v-if="actionBusy('update')" class="size-4" />
            {{ $t("common.update") }}
          </Button>
        </template>
      </InfoBanner>

      <div
        :class="cn(CARD, service.update_available && !perSite ? 'mt-3' : 'mt-5', 'grid min-h-[62px] grid-cols-3 divide-x')"
        data-testid="service-facts"
      >
        <div :class="CELL">
          <span :class="CELL_LABEL">{{ $t("services.inspector.address") }}</span>
          <span class="flex items-center gap-2">
            <span class="min-w-0 flex-1 truncate font-mono text-[13px]">{{ address(service) }}</span>
            <button type="button" :class="LINK" :disabled="rowBusy || !installed" @click="emit('editPort')">
              {{ $t("services.inspector.editPort") }}
            </button>
          </span>
        </div>
        <div v-if="perSite" :class="CELL" data-testid="fact-site">
          <span :class="CELL_LABEL">{{ $t("services.inspector.site") }}</span>
          <span class="flex items-center gap-2">
            <span class="min-w-0 flex-1 truncate font-mono text-[13px]">{{ siteDomain(service, tld, sites) }}</span>
            <button
              type="button"
              :class="LINK"
              :disabled="!linkedSite"
              :title="linkedSite ? undefined : $t('services.inspector.siteNotFound')"
              @click="linkedSite && emit('openSite', linkedSite)"
            >
              {{ $t("common.open") }}
            </button>
          </span>
        </div>
        <div v-else :class="CELL" data-testid="fact-version">
          <span :class="CELL_LABEL">{{ $t("services.change.version") }}</span>
          <span class="flex items-center gap-2">
            <span class="min-w-0 flex-1 truncate font-mono text-[13px]">{{ versionLabel(service) }}</span>
            <button type="button" :class="LINK" :disabled="rowBusy" @click="emit('changeVersion')">
              {{ $t("services.inspector.change") }}
            </button>
          </span>
        </div>
        <div :class="CELL">
          <span :class="CELL_LABEL">{{ $t("services.add.autostart") }}</span>
          <span class="flex items-center gap-2">
            <span class="min-w-0 flex-1 text-[13px]">{{ service.enabled ? $t("common.on") : $t("common.off") }}</span>
            <Switch
              :model-value="service.enabled"
              :disabled="rowBusy || !installed"
              :aria-label="$t('services.inspector.autostartFor', { name: service.display_name })"
              @update:model-value="(v: boolean) => emit('toggleAutostart', v)"
            />
          </span>
        </div>
      </div>

      <div
        v-if="hasBuckets"
        class="mt-5 grid grid-cols-[minmax(0,1fr)_324px] items-stretch gap-4"
        data-testid="service-body"
      >
        <ServiceBucketsCard
          v-model:layer-open="bucketsLayerOpen"
          :service="service"
          :names="s3State.buckets.names"
          :loading="s3State.buckets.loading"
          :error="s3State.buckets.error"
          :stats="s3State.stats"
          :endpoint="s3Endpoint"
          :connect-bucket="connectBucket"
          @use-in-connect="(name: string) => (connectBucket = name)"
          @changed="emit('bucketsChanged')"
          @dropped="(name: string) => emit('bucketDropped', name)"
          @start="emit('start')"
        />
        <div class="flex min-w-0 flex-col gap-4">
          <ServiceConnectCard
            v-model:bucket="connectBucket"
            :service="service"
            :databases="null"
            :buckets="s3State.buckets.names"
            :credentials="s3State.credentials"
            :report="report"
            :sites="sites"
            :tld="tld"
            layout="stack"
          />
          <ServiceCredentialsCard :service="service" :credentials="s3State.credentials" />
        </div>
      </div>

      <div
        v-else-if="hasDatabases"
        class="mt-5 grid grid-cols-[minmax(0,1fr)_324px] items-start gap-4"
        data-testid="service-body"
      >
        <ServiceDatabasesCard
          v-model:layer-open="databasesLayerOpen"
          :service="service"
          :names="databases.names"
          :loading="databases.loading"
          :error="databases.error"
          :connect-db="connectDb"
          @use-in-connect="(name: string) => (connectDb = name)"
          @changed="emit('databasesChanged')"
        />
        <div class="flex min-w-0 flex-col gap-4">
          <ServiceConnectCard
            v-if="hasConnect"
            v-model:database="connectDb"
            :service="service"
            :databases="databases.names"
            :report="report"
            :sites="sites"
            :tld="tld"
            layout="stack"
          />
          <ServiceOverridesCard v-if="hasOverrides" :service="service" />
        </div>
      </div>

      <div v-else-if="perSite" class="mt-5" data-testid="service-body">
        <ServiceConnectCard
          :service="service"
          :databases="null"
          :report="report"
          :sites="sites"
          :tld="tld"
          layout="wide"
        />
      </div>

      <div
        v-else-if="hasConnect || hasOverrides"
        :class="cn('mt-5 grid items-start gap-4', hasConnect && hasOverrides ? 'grid-cols-2' : 'grid-cols-1')"
        data-testid="service-body"
      >
        <ServiceConnectCard
          v-if="hasConnect"
          :service="service"
          :databases="null"
          :report="report"
          :sites="sites"
          :tld="tld"
          layout="stack"
        />
        <ServiceOverridesCard v-if="hasOverrides" :service="service" />
      </div>
    </div>
  </InspectorFrame>
</template>
