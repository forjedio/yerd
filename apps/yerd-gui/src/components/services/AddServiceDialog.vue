<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import ServiceIcon from "@/components/services/ServiceIcon.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Select from "@/components/ui/Select.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { useToast } from "@/composables/useToast";
import { addableServiceTypes, IpcError, listSites } from "@/ipc/client";
import type { AddableServiceType, ServiceStatus, SiteEntry } from "@/ipc/types";
import { addableVersions } from "@/lib/services";
import { cn } from "@/lib/utils";

/** The `addService` argument object the dialog submits. */
export interface AddServiceRequest {
  type_id: string;
  site: string | null;
  port: number;
  version: string | null;
  autostart: boolean;
}

/**
 * The one-step Add a service dialog: a tile per service type (installed engines
 * read "Added" and can't be picked), then the version, Laravel site, port and
 * Start with Yerd for the picked type, plus its licence notice when the daemon
 * sends one (MongoDB's SSPL line). The add is one blocking daemon call with
 * nothing to report until it finishes, so while `adding` the dialog stays open
 * with every control disabled and the view closes it when the call settles.
 */
const props = defineProps<{
  open: boolean;
  adding: boolean;
  /** The configured services, to skip sites that already host a per-site type. */
  services: ServiceStatus[];
  tld: string;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  add: [request: AddServiceRequest, displayName: string];
}>();

const { t } = useI18n();
const toast = useToast();

const loading = ref(false);
const types = ref<AddableServiceType[]>([]);
const laravelSites = ref<SiteEntry[]>([]);
const form = ref({ typeId: "", site: "", version: "", port: "", autostart: false });

const selectedType = computed(() =>
  types.value.find((entry) => entry.type_id === form.value.typeId && !entry.already_installed),
);

/** Sites that already host the selected per-site type; a site can host one. */
const usedSites = computed(() => {
  const entry = selectedType.value;
  if (!entry) return new Set<string>();
  return new Set(
    props.services
      .filter((s) => (s.type_id ?? "") === entry.type_id && s.site)
      .map((s) => s.site as string),
  );
});

const siteOptions = computed(() =>
  laravelSites.value
    .filter((s) => !usedSites.value.has(s.name))
    .map((s) => ({ value: s.name, label: `${s.name}.${props.tld}` })),
);

const versionOptions = computed(() =>
  addableVersions(selectedType.value).options.map((v) => ({ value: v, label: v })),
);

function syncAddDefaults(): void {
  const entry = selectedType.value;
  if (!entry) return;
  form.value.port = String(entry.suggested_port);
  form.value.autostart = !entry.requires_site;
  form.value.version = addableVersions(entry).preselect;
  form.value.site = entry.requires_site ? (siteOptions.value[0]?.value ?? "") : "";
}

watch(() => form.value.typeId, syncAddDefaults);

async function load(): Promise<void> {
  form.value = { typeId: "", site: "", version: "", port: "", autostart: false };
  loading.value = true;
  try {
    const [loaded, sites] = await Promise.all([addableServiceTypes(), listSites()]);
    types.value = loaded;
    laravelSites.value = sites.filter((s) => s.is_laravel);
  } catch (e) {
    toast.error(t("services.add.loadFailed"), (e as IpcError).message);
  } finally {
    loading.value = false;
  }
}

watch(
  () => props.open,
  (open) => {
    if (open) void load();
  },
  { immediate: true },
);

const portValid = computed(() => {
  const p = Number(form.value.port);
  return Number.isInteger(p) && p >= 1 && p <= 65535;
});

const canSubmitAdd = computed(() => {
  const entry = selectedType.value;
  if (!entry) return false;
  if (entry.requires_site && !form.value.site) return false;
  if (entry.requires_version && !form.value.version) return false;
  return portValid.value;
});

const nextFree = computed(
  () => !!selectedType.value && form.value.port === String(selectedType.value.suggested_port),
);

const subtitle = computed(() => {
  const entry = selectedType.value;
  if (!entry) return "";
  if (entry.requires_site) {
    return form.value.site
      ? t("services.add.runsOnSite", { site: `${form.value.site}.${props.tld}` })
      : t("services.add.runsOnAnySite");
  }
  if (entry.type_id === "versitygw") {
    const what = form.value.version ? `versitygw ${form.value.version}` : "versitygw";
    return form.value.autostart
      ? t("services.add.s3Autostart", { what })
      : t("services.add.s3Now", { what });
  }
  return form.value.autostart
    ? t("services.add.downloadAutostart")
    : t("services.add.downloadNow");
});

const submitLabel = computed(() => {
  const entry = selectedType.value;
  if (!entry) return t("common.add");
  return entry.type_id === "versitygw" ? t("services.add.submitS3") : t("services.add.submit", { name: entry.display_name });
});

function tileNote(entry: AddableServiceType): string {
  if (entry.already_installed) return t("services.add.tileAdded");
  if (entry.requires_site) return t("services.add.tilePerSite");
  if (entry.type_id === "versitygw") return t("services.add.tileObjectStorage");
  return t("services.add.tileAvailable");
}

function pick(entry: AddableServiceType): void {
  if (entry.already_installed || props.adding) return;
  form.value.typeId = entry.type_id;
}

function onOpen(open: boolean): void {
  if (!props.adding) emit("update:open", open);
}

function submit(): void {
  const entry = selectedType.value;
  if (!entry || !canSubmitAdd.value || props.adding) return;
  const request: AddServiceRequest = {
    type_id: entry.type_id,
    site: entry.requires_site ? form.value.site : null,
    port: Number(form.value.port),
    version: entry.requires_version ? form.value.version : null,
    autostart: form.value.autostart,
  };
  emit("add", request, entry.display_name);
}

const LABEL = "mb-1.5 block text-xs font-medium";
</script>

<template>
  <DialogFrame :open="open" :title="$t('services.add.title')" width="lg" @update:open="onOpen">
    <div v-if="loading" class="flex justify-center py-10"><Spinner class="size-5" /></div>

    <p v-else-if="!types.length" class="py-8 text-center text-sm text-muted-foreground">
      {{ $t("services.add.none") }}
    </p>

    <div v-else>
      <div class="grid grid-cols-3 gap-2" role="group" :aria-label="$t('services.add.type')">
        <button
          v-for="entry in types"
          :key="entry.type_id"
          type="button"
          :data-type="entry.type_id"
          :aria-pressed="form.typeId === entry.type_id"
          :disabled="entry.already_installed || adding"
          :class="
            cn(
              'flex h-16 min-w-0 flex-col justify-center gap-1 rounded-lg border px-3 text-left transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed',
              form.typeId === entry.type_id
                ? 'border-brand/50 bg-brand/[0.14]'
                : 'bg-background hover:bg-accent/60 disabled:hover:bg-background',
              entry.already_installed && 'opacity-70',
            )
          "
          @click="pick(entry)"
        >
          <span class="flex min-w-0 items-center gap-2 text-[13px] font-semibold">
            <ServiceIcon :type-id="entry.type_id" class="size-3.5 shrink-0 text-muted-foreground" />
            <span class="truncate">{{ entry.display_name }}</span>
          </span>
          <span
            :class="cn('truncate text-[11px]', entry.already_installed ? 'text-faint' : 'text-muted-foreground')"
          >
            {{ tileNote(entry) }}
          </span>
        </button>
      </div>

      <p v-if="!selectedType" class="mt-5 text-[13px] text-faint">{{ $t("services.add.pick") }}</p>

      <div v-else class="mt-5 space-y-4" data-testid="add-fields">
        <div class="flex gap-3">
          <div v-if="selectedType.requires_site" class="min-w-0 flex-1">
            <label :class="LABEL">{{ $t("services.add.site") }}</label>
            <Select
              v-if="siteOptions.length"
              v-model="form.site"
              :options="siteOptions"
              :disabled="adding"
              class="w-full font-mono"
              :aria-label="$t('services.add.site')"
            />
            <p v-else-if="laravelSites.length" class="text-xs italic text-muted-foreground">
              {{ $t("services.add.allSitesHave", { name: selectedType.display_name }) }}
            </p>
            <p v-else class="text-xs italic text-muted-foreground">
              <i18n-t scope="global" keypath="services.add.noSites" tag="span">
                <template #file><code>artisan</code></template>
              </i18n-t>
            </p>
          </div>
          <div v-else-if="selectedType.requires_version" class="min-w-0 flex-1">
            <label :class="LABEL">{{ $t("services.change.version") }}</label>
            <Select
              v-model="form.version"
              :options="versionOptions"
              :disabled="adding"
              class="w-full font-mono"
              :aria-label="$t('services.change.version')"
            />
          </div>
          <div class="w-40 shrink-0">
            <label :class="LABEL" for="add-service-port">{{ $t("services.port.label") }}</label>
            <div
              class="flex h-9 items-center rounded-md border border-input bg-background px-3 focus-within:border-brand/60 focus-within:ring-1 focus-within:ring-brand/40"
            >
              <input
                id="add-service-port"
                v-model="form.port"
                inputmode="numeric"
                class="min-w-0 flex-1 bg-transparent font-mono text-sm outline-none disabled:cursor-not-allowed"
                :aria-label="$t('services.port.label')"
                :disabled="adding"
              />
              <span v-if="nextFree" class="shrink-0 text-[11px] text-faint" data-testid="next-free">{{ $t("services.add.nextFree") }}</span>
            </div>
          </div>
        </div>

        <div class="flex items-center justify-between gap-4 rounded-lg border bg-background px-3.5 py-2.5">
          <div class="min-w-0">
            <p class="text-[13px] font-semibold">{{ $t("services.add.autostart") }}</p>
            <p class="truncate text-[11px] text-muted-foreground" data-testid="add-subtitle">{{ subtitle }}</p>
          </div>
          <Switch v-model="form.autostart" :disabled="adding" :aria-label="$t('services.add.autostart')" />
        </div>

        <p
          v-if="selectedType.license_notice"
          class="text-[11px] leading-relaxed text-muted-foreground"
          data-testid="license-notice"
        >
          {{ selectedType.license_notice }}
        </p>
      </div>
    </div>

    <template #footer-start>
      <template v-if="adding">{{ $t("services.add.progress") }}</template>
    </template>
    <template #footer>
      <Button variant="outline" :disabled="adding" @click="onOpen(false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canSubmitAdd || adding" data-testid="add-submit" @click="submit">
        <Spinner v-if="adding" class="size-4" />
        <template v-if="adding">{{ $t("services.add.installing") }}</template>
        <template v-else>{{ submitLabel }}</template>
      </Button>
    </template>
  </DialogFrame>
</template>
