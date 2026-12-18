<script setup lang="ts">
import { FileInput } from "lucide-vue-next";
import { computed, ref, watch } from "vue";

import MigrationPreview from "@/components/sites/MigrationPreview.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { migrationPreview } from "@/ipc/client";
import type { MigrationPreview as Preview, MigrationTool, SiteEntry } from "@/ipc/types";
import type { MigrationChoice } from "@/lib/migration";

/**
 * "Import settings from {tool}" for one site: loads the preview for the site's
 * folder, lets the user pick between tools when several know it, and emits
 * the accepted file. The Sites view writes and applies it.
 */
const props = defineProps<{
  open: boolean;
  site: SiteEntry | null;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  import: [site: SiteEntry, choice: MigrationChoice];
}>();

const preview = ref<Preview | null>(null);
const error = ref<string | null>(null);
const loading = ref(false);
/** Bumped per request so a slow reply for an older request is dropped. */
let seq = 0;
/** The tool the last request asked for, so Retry repeats it and the picker
 *  shows it (clicking the earlier tool then loads that tool again). */
const tried = ref<MigrationTool | undefined>(undefined);

const contents = computed(() => preview.value?.contents ?? null);
/** The preview as shown: after a failed request only the picker, set to the
 *  tool that was tried, so the earlier tool's settings are not on show. */
const shown = computed<Preview | null>(() => {
  const current = preview.value;
  if (current === null || error.value === null) return current;
  return { ...current, tool: tried.value ?? current.tool, contents: null, unmapped: [] };
});
/** A tool was chosen but nothing it sets maps to `.yerd.toml`. */
const notesOnly = computed(() => preview.value?.tool != null && contents.value === null);
const canImport = computed(
  () =>
    error.value === null &&
    preview.value !== null &&
    !preview.value.project_file_exists &&
    contents.value !== null,
);

async function load(tool?: MigrationTool): Promise<void> {
  const site = props.site;
  if (!site) return;
  seq += 1;
  const mine = seq;
  tried.value = tool;
  loading.value = true;
  error.value = null;
  try {
    const reply = await migrationPreview(site.document_root, tool);
    if (mine === seq) preview.value = reply;
  } catch (e) {
    if (mine === seq) error.value = e instanceof Error ? e.message : String(e);
  } finally {
    if (mine === seq) loading.value = false;
  }
}

watch(
  () => [props.open, props.site?.name] as const,
  ([open]) => {
    seq += 1;
    tried.value = undefined;
    preview.value = null;
    error.value = null;
    loading.value = false;
    if (open) void load();
  },
  { immediate: true },
);

function retry(): void {
  void load(tried.value);
}

function accept(): void {
  const site = props.site;
  const current = preview.value;
  if (!site || !current || current.contents === null || !canImport.value) return;
  emit("import", site, { contents: current.contents, preview: current });
  emit("update:open", false);
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('sites.migration.importTitle', { site: site?.name ?? '' })"
    @update:open="emit('update:open', $event)"
  >
    <div v-if="loading && !preview" class="flex items-center gap-2 py-6 text-[13px] text-muted-foreground">
      <Spinner class="size-4" /> {{ $t("sites.migration.loading") }}
    </div>
    <template v-else>
      <div v-if="error" :class="preview ? 'mb-3' : undefined">
        <InfoBanner variant="destructive" data-testid="import-error">
          <div>
            <p class="font-medium">{{ $t("sites.migration.loadFailed") }}</p>
            <p class="break-all">{{ error }}</p>
            <Button
              size="sm"
              variant="outline"
              class="mt-2"
              :disabled="loading"
              data-testid="import-retry"
              @click="retry"
            >
              {{ $t("common.retry") }}
            </Button>
          </div>
        </InfoBanner>
      </div>
      <template v-if="preview">
        <InfoBanner v-if="preview.project_file_exists" data-testid="import-has-file">
          <i18n-t scope="global" keypath="sites.migration.hasFile" tag="span">
            <template #file><code class="font-mono">.yerd.toml</code></template>
          </i18n-t>
        </InfoBanner>
        <p v-else-if="!preview.detected.length" class="text-[13px] text-muted-foreground" data-testid="import-nothing">
          {{ $t("sites.migration.nothingFound") }}
        </p>
        <template v-else>
          <i18n-t
            v-if="!error && notesOnly"
            scope="global"
            keypath="sites.migration.nothingToWrite"
            tag="p"
            class="mb-3 text-[13px] text-muted-foreground"
            data-testid="import-nothing-to-write"
          >
            <template #file><code class="font-mono">.yerd.toml</code></template>
          </i18n-t>
          <i18n-t v-else-if="!error" scope="global" keypath="sites.migration.importIntro" tag="p" class="mb-3 text-[13px] text-muted-foreground">
            <template #file><code class="font-mono">.yerd.toml</code></template>
          </i18n-t>
          <MigrationPreview v-if="shown" :preview="shown" @pick="load" />
        </template>
      </template>
    </template>

    <template #footer>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canImport || loading" data-testid="import-accept" @click="accept">
        <FileInput /> {{ $t("sites.migration.import") }}
      </Button>
    </template>
  </DialogFrame>
</template>
