<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { ChevronsUpDown, Copy, Plug } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import { FIELD } from "@/components/services/styles";
import { CARD } from "@/components/ui/styles";
import { useToast } from "@/composables/useToast";
import type { S3PublicCredentials } from "@/composables/useS3Storage";
import { IpcError, s3Credentials } from "@/ipc/client";
import type { ServiceStatus, SiteEntry, StatusReport } from "@/ipc/types";
import { copyWithToast } from "@/lib/toastActions";
import {
  connectKind,
  envText,
  type EnvLine,
  meilisearchEnv,
  clickhouseEnv,
  mongodbEnv,
  redisEnv,
  reverbEnv,
  reverbPublic,
  s3Env,
  siteDomain,
  sqlEnv,
} from "@/lib/services";
import { cn } from "@/lib/utils";

/**
 * The inspector's Connect card: the `.env` block that points a Laravel app at
 * this service, with Copy for .env. SQL engines pick the database (the
 * inspector owns that choice so a Databases row can set it), Meilisearch picks
 * a Laravel site for the Scout prefix, MongoDB shows a fixed block with a
 * placeholder database, ClickHouse picks the database for its HTTP interface
 * block and names the native port `clickhouse-client` uses, S3 storage picks the bucket (owned by
 * the inspector so a Buckets row can set it) and shows its secret masked, and
 * a Reverb instance shows its server and browser halves side by side
 * (`layout="wide"`). For S3, Copy for .env fetches the secret just for the
 * clipboard; it is never shown or kept here.
 */
const props = defineProps<{
  service: ServiceStatus;
  /** The running SQL engine's (or ClickHouse's) database names; null while unknown or stopped. */
  databases: string[] | null;
  report: StatusReport | null;
  sites: SiteEntry[];
  tld: string;
  layout: "stack" | "wide";
  /** The running S3 gateway's bucket names; null while unknown or stopped. */
  buckets?: string[] | null;
  /** The S3 endpoint (live port) and access key, once loaded. */
  credentials?: S3PublicCredentials | null;
}>();

const database = defineModel<string>("database", { default: "" });
const bucket = defineModel<string>("bucket", { default: "" });

const { t } = useI18n();
const toast = useToast();

const kind = computed(() => connectKind(props.service));
const picksDatabase = computed(() => kind.value === "sql" || kind.value === "clickhouse");
const typeId = computed(() => props.service.type_id ?? props.service.service);
const laravelSites = computed(() => props.sites.filter((s) => s.is_laravel));
const linkedSite = computed(() => props.sites.find((s) => s.name === props.service.site) ?? null);
const dbNames = computed(() => (props.service.state === "running" ? (props.databases ?? []) : []));
const bucketNames = computed(() => (props.service.state === "running" ? (props.buckets ?? []) : []));
const s3Endpoint = computed(() => props.credentials?.endpoint ?? `http://127.0.0.1:${props.service.port}`);

const prefix = ref("");
const prefixTouched = ref(false);

watch(
  () => laravelSites.value[0]?.name,
  (first) => {
    if (!prefixTouched.value && first) prefix.value = first;
  },
  { immediate: true },
);

function setPrefix(value: string): void {
  prefixTouched.value = true;
  prefix.value = value;
}

const block = computed<EnvLine[]>(() => {
  const s = props.service;
  if (kind.value === "sql") return sqlEnv(typeId.value, s.port, database.value);
  if (kind.value === "redis") return redisEnv(s.port);
  if (kind.value === "meilisearch") return meilisearchEnv(s.port, prefix.value);
  if (kind.value === "mongodb") return mongodbEnv(s.port);
  if (kind.value === "clickhouse") return clickhouseEnv(s.port, database.value);
  if (kind.value === "s3") return s3Env(s3Endpoint.value, props.credentials?.access_key ?? "", null, bucket.value);
  return [];
});

const reverb = computed(() =>
  kind.value === "site"
    ? reverbEnv(props.service.port, reverbPublic(linkedSite.value, props.service.site ?? "", props.report))
    : null,
);

const title = computed(() =>
  kind.value === "site"
    ? t("services.connect.titleSite", { site: siteDomain(props.service, props.tld, props.sites) })
    : t("services.connect.title"),
);

const dbHint = computed(() => {
  if (!picksDatabase.value || dbNames.value.length) return "";
  return props.service.state === "running"
    ? t("services.connect.noDatabases")
    : t("services.connect.startForDatabase", { name: props.service.display_name });
});

const bucketHint = computed(() => {
  if (kind.value !== "s3" || bucketNames.value.length) return "";
  return props.service.state === "running"
    ? t("services.connect.noBuckets")
    : t("services.connect.startForBucket", { name: props.service.display_name });
});

async function s3EnvText(): Promise<string | null> {
  try {
    const c = await s3Credentials(true);
    return envText(s3Env(c.endpoint, c.access_key, c.secret_key ?? null, bucket.value));
  } catch (e) {
    toast.error(t("services.connect.credentialsFailed"), (e as IpcError).message);
    return null;
  }
}

async function copy(): Promise<void> {
  const text = kind.value === "s3" ? await s3EnvText() : envText(reverb.value ?? block.value);
  if (text === null) return;
  await copyWithToast(text, {
    title: t("services.logs.copied"),
    detail: t("services.connect.copiedDetail"),
  });
}

const ENV = "rounded-md bg-sidebar font-mono text-[12px] leading-5";
const PICKER =
  "flex h-8 items-center gap-2 rounded-md border bg-background pl-2.5 pr-2 text-xs focus-within:border-brand/60";
const HEADING = "mb-1.5 text-[10px] font-medium uppercase tracking-[0.6px] text-faint";
</script>

<template>
  <section :class="cn(CARD, 'p-4')" data-testid="connect-card">
    <div class="flex items-center gap-2">
      <h3 class="flex min-w-0 flex-1 items-center gap-2 text-sm font-semibold">
        <Plug class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <span class="truncate">{{ title }}</span>
      </h3>
      <Button
        v-if="layout === 'wide'"
        variant="outline"
        size="sm"
        class="h-[30px] shrink-0"
        @click="copy"
      >
        <Copy /> {{ $t("services.connect.copy") }}
      </Button>
    </div>

    <template v-if="picksDatabase">
      <label :class="cn(PICKER, 'mt-3', !dbNames.length && 'opacity-60')">
        <span class="shrink-0 text-faint">{{ $t("services.connect.database") }}</span>
        <select
          v-model="database"
          class="min-w-0 flex-1 appearance-none bg-transparent font-mono text-[13px] outline-none disabled:cursor-not-allowed"
          :aria-label="$t('services.connect.database')"
          :disabled="!dbNames.length"
        >
          <option v-if="!dbNames.length" value="">{{ kind === "clickhouse" ? "default" : "your_database" }}</option>
          <option v-for="name in dbNames" :key="name" :value="name">{{ name }}</option>
        </select>
        <ChevronsUpDown class="size-3.5 shrink-0 text-faint" aria-hidden="true" />
      </label>
      <p v-if="dbHint" class="mt-1.5 text-xs text-faint">{{ dbHint }}</p>
    </template>

    <template v-else-if="kind === 's3'">
      <label :class="cn(PICKER, 'mt-3', !bucketNames.length && 'opacity-60')">
        <span class="shrink-0 text-faint">{{ $t("services.connect.bucket") }}</span>
        <select
          v-model="bucket"
          class="min-w-0 flex-1 appearance-none bg-transparent font-mono text-[13px] outline-none disabled:cursor-not-allowed"
          :aria-label="$t('services.connect.bucket')"
          :disabled="!bucketNames.length"
        >
          <option v-if="!bucketNames.length" value="">your_bucket</option>
          <option v-for="name in bucketNames" :key="name" :value="name">{{ name }}</option>
        </select>
        <ChevronsUpDown class="size-3.5 shrink-0 text-faint" aria-hidden="true" />
      </label>
      <p v-if="bucketHint" class="mt-1.5 text-xs text-faint">{{ bucketHint }}</p>
    </template>

    <template v-else-if="kind === 'meilisearch'">
      <label v-if="laravelSites.length" :class="cn(PICKER, 'mt-3')">
        <span class="shrink-0 text-faint">{{ $t("services.inspector.site") }}</span>
        <select
          :value="prefix"
          class="min-w-0 flex-1 appearance-none bg-transparent font-mono text-[13px] outline-none"
          :aria-label="$t('services.add.site')"
          @change="setPrefix(($event.target as HTMLSelectElement).value)"
        >
          <option v-for="s in laravelSites" :key="s.name" :value="s.name">{{ s.name }}</option>
        </select>
        <ChevronsUpDown class="size-3.5 shrink-0 text-faint" aria-hidden="true" />
      </label>
      <input
        v-else
        :value="prefix"
        :class="cn(FIELD, 'mt-3 w-full')"
        placeholder="your_app"
        :aria-label="$t('services.connect.scoutPrefix')"
        spellcheck="false"
        @input="setPrefix(($event.target as HTMLInputElement).value)"
      />
    </template>

    <div
      v-if="reverb"
      :class="cn(ENV, 'mt-3 grid grid-cols-2 divide-x divide-border')"
      data-testid="connect-env"
    >
      <div class="min-w-0 p-3">
        <p :class="HEADING">{{ $t("services.connect.server") }}</p>
        <span
          v-for="line in reverb.server"
          :key="line.text"
          :class="cn('block truncate', line.strong ? 'text-foreground' : 'text-muted-foreground')"
        >{{ line.text }}</span>
      </div>
      <div class="min-w-0 p-3">
        <p :class="HEADING">{{ $t("services.connect.browser") }}</p>
        <span
          v-for="line in reverb.browser"
          :key="line.text"
          :class="cn('block truncate', line.strong ? 'text-foreground' : 'text-muted-foreground')"
        >{{ line.text }}</span>
      </div>
    </div>
    <pre
      v-else
      :class="cn(ENV, 'mt-3 overflow-x-auto p-3')"
      data-testid="connect-env"
    ><span
      v-for="(line, i) in block"
      :key="i"
      :class="cn('block', line.strong ? 'text-foreground' : 'text-muted-foreground')"
    >{{ line.text || " " }}</span></pre>

    <p v-if="kind === 'meilisearch'" class="mt-3 text-xs leading-relaxed text-muted-foreground">
      <i18n-t scope="global" keypath="services.connect.meilisearchHelp" tag="span">
        <template #scout><code>laravel/scout</code></template>
        <template #client><code>meilisearch/meilisearch-php</code></template>
        <template #sync><code>php artisan scout:sync-index-settings</code></template>
        <template #import><code>php artisan scout:import "App\\Models\\YourModel"</code></template>
      </i18n-t>
    </p>
    <p v-else-if="kind === 'mongodb'" class="mt-3 text-xs leading-relaxed text-muted-foreground">
      <i18n-t scope="global" keypath="services.connect.mongodbHelp" tag="span">
        <template #package><code>mongodb/laravel-mongodb</code></template>
        <template #connection><code>mongodb</code></template>
        <template #config><code>config/database.php</code></template>
        <template #dsn><code>dsn</code></template>
        <template #uri><code>MONGODB_URI</code></template>
        <template #database><code>database</code></template>
        <template #dbVar><code>MONGODB_DATABASE</code></template>
        <template #extension><code>mongodb.so</code></template>
        <template #command><code>yerd php ext add &lt;version&gt; &lt;path&gt;</code></template>
      </i18n-t>
    </p>
    <p v-else-if="kind === 'clickhouse'" class="mt-3 text-xs leading-relaxed text-muted-foreground">
      <i18n-t scope="global" keypath="services.connect.clickhouseHelp" tag="span">
        <template #http><code>{{ service.port }}</code></template>
        <template #client><code>clickhouse-client</code></template>
        <template #native><code>{{ service.secondary_port ?? 9000 }}</code></template>
      </i18n-t>
    </p>

    <Button
      v-if="layout === 'stack'"
      variant="outline"
      class="mt-3 h-[34px] w-full"
      @click="copy"
    >
      <Copy /> {{ $t("services.connect.copy") }}
    </Button>
  </section>
</template>
