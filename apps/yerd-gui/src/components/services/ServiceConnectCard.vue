<script setup lang="ts">
import { computed, ref, watch } from "vue";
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
 * placeholder database, S3 storage picks the bucket (owned by
 * the inspector so a Buckets row can set it) and shows its secret masked, and
 * a Reverb instance shows its server and browser halves side by side
 * (`layout="wide"`). For S3, Copy for .env fetches the secret just for the
 * clipboard; it is never shown or kept here.
 */
const props = defineProps<{
  service: ServiceStatus;
  /** The running SQL engine's database names; null while unknown or stopped. */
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

const toast = useToast();

const kind = computed(() => connectKind(props.service));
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
  if (kind.value === "s3") return s3Env(s3Endpoint.value, props.credentials?.access_key ?? "", null, bucket.value);
  return [];
});

const reverb = computed(() =>
  kind.value === "site"
    ? reverbEnv(props.service.port, reverbPublic(linkedSite.value, props.service.site ?? "", props.report))
    : null,
);

const title = computed(() =>
  kind.value === "site" ? `Connect ${siteDomain(props.service, props.tld, props.sites)}` : "Connect a Laravel app",
);

const dbHint = computed(() => {
  if (kind.value !== "sql" || dbNames.value.length) return "";
  return props.service.state === "running"
    ? "No databases yet."
    : `Start ${props.service.display_name} to pick a database.`;
});

const bucketHint = computed(() => {
  if (kind.value !== "s3" || bucketNames.value.length) return "";
  return props.service.state === "running" ? "No buckets yet." : `Start ${props.service.display_name} to pick a bucket.`;
});

async function s3EnvText(): Promise<string | null> {
  try {
    const c = await s3Credentials(true);
    return envText(s3Env(c.endpoint, c.access_key, c.secret_key ?? null, bucket.value));
  } catch (e) {
    toast.error("Couldn't read the S3 credentials", (e as IpcError).message);
    return null;
  }
}

async function copy(): Promise<void> {
  const text = kind.value === "s3" ? await s3EnvText() : envText(reverb.value ?? block.value);
  if (text === null) return;
  await copyWithToast(text, {
    title: "Copied to clipboard",
    detail: "Paste these into your Laravel .env",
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
        <Copy /> Copy for .env
      </Button>
    </div>

    <template v-if="kind === 'sql'">
      <label :class="cn(PICKER, 'mt-3', !dbNames.length && 'opacity-60')">
        <span class="shrink-0 text-faint">Database</span>
        <select
          v-model="database"
          class="min-w-0 flex-1 appearance-none bg-transparent font-mono text-[13px] outline-none disabled:cursor-not-allowed"
          aria-label="Database"
          :disabled="!dbNames.length"
        >
          <option v-if="!dbNames.length" value="">your_database</option>
          <option v-for="name in dbNames" :key="name" :value="name">{{ name }}</option>
        </select>
        <ChevronsUpDown class="size-3.5 shrink-0 text-faint" aria-hidden="true" />
      </label>
      <p v-if="dbHint" class="mt-1.5 text-xs text-faint">{{ dbHint }}</p>
    </template>

    <template v-else-if="kind === 's3'">
      <label :class="cn(PICKER, 'mt-3', !bucketNames.length && 'opacity-60')">
        <span class="shrink-0 text-faint">Bucket</span>
        <select
          v-model="bucket"
          class="min-w-0 flex-1 appearance-none bg-transparent font-mono text-[13px] outline-none disabled:cursor-not-allowed"
          aria-label="Bucket"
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
        <span class="shrink-0 text-faint">Site</span>
        <select
          :value="prefix"
          class="min-w-0 flex-1 appearance-none bg-transparent font-mono text-[13px] outline-none"
          aria-label="Laravel site"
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
        aria-label="Scout prefix"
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
        <p :class="HEADING">Server</p>
        <span
          v-for="line in reverb.server"
          :key="line.text"
          :class="cn('block truncate', line.strong ? 'text-foreground' : 'text-muted-foreground')"
        >{{ line.text }}</span>
      </div>
      <div class="min-w-0 p-3">
        <p :class="HEADING">Browser (Echo) — via the site's /app proxy</p>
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
      Install <code>laravel/scout</code> and <code>meilisearch/meilisearch-php</code>, then run
      <code>php artisan scout:sync-index-settings</code> and
      <code>php artisan scout:import "App\\Models\\YourModel"</code>. Yerd does not change project
      files or run Composer or Artisan for you.
    </p>
    <p v-else-if="kind === 'mongodb'" class="mt-3 text-xs leading-relaxed text-muted-foreground">
      Install <code>mongodb/laravel-mongodb</code>, add a <code>mongodb</code> connection to
      <code>config/database.php</code> with its <code>dsn</code> from <code>MONGODB_URI</code> and its
      <code>database</code> from <code>MONGODB_DATABASE</code>, and load a <code>mongodb.so</code> PHP extension
      with <code>yerd php ext add &lt;version&gt; &lt;path&gt;</code>. Yerd does not change project files or
      run Composer for you.
    </p>

    <Button
      v-if="layout === 'stack'"
      variant="outline"
      class="mt-3 h-[34px] w-full"
      @click="copy"
    >
      <Copy /> Copy for .env
    </Button>
  </section>
</template>
