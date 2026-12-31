<script setup lang="ts">
import { ChevronDown, Folder, Link2 } from "lucide-vue-next";
import { computed, ref, watch } from "vue";

import MigrationPreview from "@/components/sites/MigrationPreview.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Select from "@/components/ui/Select.vue";
import SuffixInput from "@/components/ui/SuffixInput.vue";
import Switch from "@/components/ui/Switch.vue";
import { preferredPhp } from "@/composables/useSiteStarters";
import {
  IpcError,
  migrationPreview,
  pickDirectory,
  projectConfigDraft,
  suggestSiteName,
} from "@/ipc/client";
import type { MigrationPreview as Preview, MigrationTool, ProjectConfig } from "@/ipc/types";
import { declaredName, type MigrationChoice, toolsLabel } from "@/lib/migration";
import { comparePhpVersions } from "@/lib/phpVersion";
import { slugifySiteName } from "@/lib/siteName";
import { tildify, untildify } from "@/lib/sites";

/** What the Link dialog asks the Sites view to do. */
export interface LinkRequest {
  name: string;
  path: string;
  /** PHP version to set after linking; `null` leaves the daemon's default. */
  php: string | null;
  /** HTTPS to set after linking; `null` leaves the daemon's default. */
  secure: boolean | null;
  /** Apply the folder's `.yerd.toml` instead of linking with `php`/`secure`. */
  applyProjectFile: boolean;
  /** Import another tool's settings: write `contents` as the folder's new
   *  `.yerd.toml` and apply it, instead of linking with `php`/`secure`. */
  migration: MigrationChoice | null;
}

/**
 * "Link an existing folder": pick or type a project folder, name the site
 * (prefilled from the folder until the user types their own), and choose its
 * PHP version and HTTPS. When the folder has a `.yerd.toml`, the dialog offers
 * to apply it instead: the name comes from the file and PHP/HTTPS are hidden.
 * With the file present but not applied, PHP/HTTPS are hidden too and left at
 * the defaults: any later change to them is saved in the machine-local
 * `.yerd.local.toml`, never in the committed file. A folder without one that another tool (Herd, Valet,
 * Lerd, Flock, EnvKit) knows gets an "Import them" switch instead, on by default:
 * the name then comes from the translated file and PHP/HTTPS are hidden the
 * same way. Emits the request; the Sites view links it and applies the rest.
 */
const props = defineProps<{
  open: boolean;
  tld: string;
  home: string | null;
  phpVersions: string[];
  defaultPhp: string;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  link: [request: LinkRequest];
}>();

/** Above this many versions the segmented control would overflow the row. */
const SEGMENTED_MAX = 6;

/** The folder as shown and typed, possibly `~`-relative. */
const pathText = ref("");
const path = computed(() => untildify(pathText.value.trim(), props.home));
const name = ref("");
/** True once the user types in the name field, so choosing a folder never
 *  clobbers a name they entered themselves. */
const nameDirty = ref(false);
const php = ref("");
const secure = ref(false);

const draft = ref<ProjectConfig | null>(null);
/** The site name derived from the looked-up folder's name, as `yerd link`
 *  and the daemon derive it (public suffix stripped). */
const folderSlug = ref<string | null>(null);
const draftError = ref<string | null>(null);
const applyFile = ref(true);
/** Bumped per lookup so a slow reply for an older folder is dropped. */
let draftSeq = 0;
/** True while a `.yerd.toml` lookup is in flight; Link waits for it. */
const looking = ref(false);
/** Another tool's settings for a folder without a `.yerd.toml`. */
const migration = ref<Preview | null>(null);
const importSettings = ref(true);
const showDetails = ref(false);
/** Bumped per tool pick so a slow re-preview for an older pick is dropped. */
let pickSeq = 0;
/** False while the picked tool's preview is in flight or has failed, so Link
 *  never emits an earlier tool's settings. */
const pickReady = ref(true);
/** Why the picked tool's preview failed, shown under the banner. */
const pickError = ref<string | null>(null);
/** The tool last picked, so the picker shows it while its preview is pending
 *  or failed (clicking the earlier tool then loads that tool again) and Retry
 *  repeats it. */
const tried = ref<MigrationTool | null>(null);
/** The folder the current draft (or its absence) was looked up for. */
const lookedUp = ref<string | null>(null);
/** The lookup in flight, so submit can wait for the one already running. */
let lookup: { dir: string; done: Promise<void> } | null = null;

const hasFile = computed(() => draft.value?.exists === true);
const usingFile = computed(() => hasFile.value && applyFile.value);
/** A `.yerd.toml` is present but the user chose not to apply it. */
const ignoringFile = computed(() => hasFile.value && !applyFile.value);
/** A tool was chosen but none of its settings map to `.yerd.toml`: the
 *  notes are shown and nothing is written. */
const notesOnly = computed(
  () => migration.value !== null && migration.value.tool !== null && migration.value.contents === null,
);
/** The preview as shown: while a pick is pending the picker shows the tried
 *  tool, and after a failed pick only the picker is left. */
const shownMigration = computed<Preview | null>(() => {
  const current = migration.value;
  if (current === null || pickReady.value) return current;
  const tool = tried.value ?? current.tool;
  return pickError.value === null
    ? { ...current, tool }
    : { ...current, tool, contents: null, unmapped: [] };
});
/** Import is on but the picked tool's preview is pending or failed, so Link
 *  waits whether or not the earlier preview had anything to write. */
const pickBlocked = computed(
  () => !hasFile.value && migration.value !== null && importSettings.value && !pickReady.value,
);
const usingMigration = computed(
  () => !hasFile.value && migration.value !== null && !notesOnly.value && importSettings.value,
);
/** The name the import links under, resolved like `fileName`. */
const migrationName = computed(
  () =>
    declaredName(migration.value?.contents ?? null) ?? migration.value?.site ?? folderSlug.value,
);
const usingTranslatedFile = computed(() => usingFile.value || usingMigration.value);
const linkedName = computed(() => (usingMigration.value ? migrationName.value : fileName.value));
/** The name the apply job links under: the file's `name`, else the site
 *  already at the folder, else the folder name, as the daemon resolves it. */
const fileName = computed(
  () => draft.value?.name ?? draft.value?.site ?? folderSlug.value,
);

const versions = computed(() => [...props.phpVersions].sort(comparePhpVersions));
const phpOptions = computed(() => versions.value.map((v) => ({ value: v, label: v })));
const phpSelectOptions = computed(() => versions.value.map((v) => ({ value: v, label: `PHP ${v}` })));

/** A folder-derived or typed name is converted to a valid slug on submit, so
 *  validity is "does it slugify to something", not the raw `[a-z0-9-]` shape. */
const valid = computed(() => {
  if (path.value === "" || pickBlocked.value) return false;
  if (usingMigration.value) {
    return migration.value?.contents != null && migrationName.value !== null;
  }
  return usingFile.value ? fileName.value !== null : slugifySiteName(name.value) !== null;
});

/** Set while a submit waits for its folder's lookup, so a second click
 *  during the wait does not emit twice. */
let submitPending = false;
/** Bumped when the folder changes or the dialog closes, so a submit still
 *  waiting for an older folder's lookup never emits. */
let submitGen = 0;

function abandonSubmit(): void {
  submitGen += 1;
  submitPending = false;
}

watch(
  () => props.open,
  (open) => {
    if (open) {
      php.value = preferredPhp(props.phpVersions, props.defaultPhp, () => true);
      return;
    }
    pathText.value = "";
    name.value = "";
    nameDirty.value = false;
    secure.value = false;
    resetDraft();
    abandonSubmit();
  },
  { immediate: true },
);

function baseName(p: string): string {
  const trimmed = p.replace(/[/\\]+$/, "");
  const parts = trimmed.split(/[/\\]/);
  return parts[parts.length - 1] ?? "";
}

function resetDraft(): void {
  draftSeq += 1;
  draft.value = null;
  folderSlug.value = null;
  draftError.value = null;
  applyFile.value = true;
  migration.value = null;
  pickReady.value = true;
  pickError.value = null;
  tried.value = null;
  importSettings.value = true;
  showDetails.value = false;
  looking.value = false;
  lookedUp.value = null;
  lookup = null;
}

/** The folder's suggested site name. Falls back to the plain slug if the
 *  bridge call fails, so the name is never left empty. */
async function suggestFor(dir: string): Promise<string | null> {
  try {
    return await suggestSiteName(baseName(dir));
  } catch {
    return slugifySiteName(baseName(dir));
  }
}

/** Look for a `.yerd.toml` in `dir` and derive the folder's suggested name.
 *  The two lookups run independently: the name field is prefilled (unless the
 *  user typed one) as soon as the suggestion arrives, even while the draft is
 *  still loading or after it fails, and the lookup only counts as done once
 *  both have finished. Only an invalid file is reported: any other failure (a
 *  folder that doesn't exist yet) is left to the link itself. */
function detectProjectFile(dir: string): Promise<void> {
  resetDraft();
  if (!dir) return Promise.resolve();
  const seq = draftSeq;
  looking.value = true;
  const done = (async () => {
    const named = suggestFor(dir).then((slug) => {
      if (seq !== draftSeq) return;
      folderSlug.value = slug;
      if (!nameDirty.value) name.value = slug ?? "";
    });
    try {
      try {
        const reply = await projectConfigDraft(dir);
        if (seq === draftSeq) draft.value = reply;
        if (!reply.exists) await detectMigration(dir, seq);
      } catch (e) {
        if (seq === draftSeq && e instanceof IpcError && e.code === "project_file_invalid") {
          draftError.value = e.message;
        }
      }
      await named;
    } finally {
      if (seq === draftSeq) {
        looking.value = false;
        lookedUp.value = dir;
      }
    }
  })();
  lookup = { dir, done };
  return done;
}

/** Look for another tool's settings for `dir`. Any failure (an older daemon,
 *  an unreadable registry) just means no banner. */
async function detectMigration(dir: string, seq: number): Promise<void> {
  try {
    const preview = await migrationPreview(dir);
    if (seq === draftSeq && preview.detected.length > 0) migration.value = preview;
  } catch {
    return;
  }
}

/** Re-request the preview for the tool the user picked. */
async function pickTool(tool: MigrationTool): Promise<void> {
  const dir = lookedUp.value;
  if (!dir) return;
  const seq = draftSeq;
  pickSeq += 1;
  const pick = pickSeq;
  pickReady.value = false;
  pickError.value = null;
  tried.value = tool;
  try {
    const preview = await migrationPreview(dir, tool);
    if (seq === draftSeq && pick === pickSeq) {
      migration.value = preview;
      pickReady.value = true;
    }
  } catch (e) {
    if (seq === draftSeq && pick === pickSeq) pickError.value = e instanceof Error ? e.message : String(e);
  }
}

function retryPick(): void {
  if (tried.value) void pickTool(tried.value);
}

function folderChosen(dir: string): Promise<void> {
  if (!dir && !nameDirty.value) name.value = "";
  return detectProjectFile(dir);
}

/** Resolves once the current folder has been looked up, starting the lookup
 *  when a typed path was never committed (Link clicked before `change`). */
function ensureLookedUp(): Promise<void> {
  const dir = path.value;
  if (lookedUp.value === dir) return Promise.resolve();
  if (lookup?.dir === dir) return lookup.done;
  return folderChosen(dir);
}

async function chooseFolder(): Promise<void> {
  const dir = await pickDirectory(path.value || undefined);
  if (!dir) return;
  abandonSubmit();
  pathText.value = tildify(dir, props.home);
  folderChosen(dir);
}

function typePath(value: string): void {
  abandonSubmit();
  pathText.value = value;
}

function commitPath(): void {
  abandonSubmit();
  folderChosen(path.value);
}

function typeName(value: string): void {
  nameDirty.value = true;
  name.value = value;
}

/** Links the folder. When the click had to wait for the folder's lookup and
 *  that lookup found a `.yerd.toml` (valid or not) or another tool's settings
 *  the user has not seen yet, nothing is emitted: the banner shows and a
 *  second click is required. */
function submit(): void {
  if (path.value === "" || submitPending) return;
  if (looking.value || lookedUp.value !== path.value) {
    submitPending = true;
    const dir = path.value;
    const gen = submitGen;
    void ensureLookedUp().then(() => {
      if (gen !== submitGen || dir !== path.value) return;
      submitPending = false;
      if (hasFile.value || draftError.value || migration.value) return;
      finishSubmit();
    });
    return;
  }
  finishSubmit();
}

function finishSubmit(): void {
  if (!valid.value || lookedUp.value !== path.value) return;
  const slug = usingTranslatedFile.value ? linkedName.value : slugifySiteName(name.value);
  if (!slug) return;
  const preview = usingMigration.value ? migration.value : null;
  const contents = preview?.contents ?? null;
  const keepDefaults = ignoringFile.value || preview !== null;
  emit("link", {
    name: slug,
    path: path.value,
    php: keepDefaults ? null : php.value,
    secure: keepDefaults ? null : secure.value,
    applyProjectFile: usingFile.value,
    migration: preview && contents !== null ? { contents, preview } : null,
  });
  emit("update:open", false);
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('sites.linkFolder.title')"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex items-center gap-3 rounded-[10px] border bg-background px-4 py-3">
      <Folder class="size-5 shrink-0 text-brand" aria-hidden="true" />
      <Input
        class="h-8 min-w-0 flex-1 font-mono text-[13px]"
        :model-value="pathText"
        :placeholder="$t('sites.linkFolder.pathPlaceholder')"
        :aria-label="$t('sites.linkFolder.pathLabel')"
        data-testid="link-path"
        @update:model-value="typePath"
        @change="commitPath"
      />
      <Button variant="outline" size="sm" @click="chooseFolder">
        {{ path ? $t("sites.linkFolder.change") : $t("sites.empty.chooseFolder") }}
      </Button>
    </div>

    <InfoBanner v-if="draftError" variant="destructive" class="mt-3" data-testid="project-file-error">
      <i18n-t scope="global" keypath="sites.linkFolder.fileInvalid" tag="span">
        <template #file><code class="font-mono">.yerd.toml</code></template>
        <template #error>{{ draftError }}</template>
      </i18n-t>
    </InfoBanner>
    <InfoBanner v-else-if="hasFile" class="mt-3" data-testid="project-file-banner">
      <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-1.5">
        <i18n-t scope="global" keypath="sites.linkFolder.hasFile" tag="span">
          <template #file><code class="font-mono">.yerd.toml</code></template>
        </i18n-t>
        <span class="flex items-center gap-2 text-foreground">
          {{ $t("sites.linkFolder.applyAfter") }}
          <Switch v-model="applyFile" :aria-label="$t('sites.linkFolder.applyAfterLabel')" />
        </span>
      </div>
    </InfoBanner>
    <InfoBanner v-else-if="migration" class="mt-3" data-testid="migration-banner">
      <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-1.5">
        <span>{{ $t("sites.migration.bannerFound", { tools: toolsLabel(migration.detected) }) }}</span>
        <span v-if="!notesOnly || !pickReady" class="flex items-center gap-2 text-foreground">
          {{ $t("sites.migration.importSwitch") }}
          <Switch
            v-model="importSettings"
            :aria-label="$t('sites.migration.importSwitchLabel')"
            data-testid="migration-switch"
          />
        </span>
      </div>
      <div v-if="pickError" class="mt-1.5 text-destructive" data-testid="migration-pick-error">
        <p class="font-medium">{{ $t("sites.migration.loadFailed") }}</p>
        <p class="break-all">{{ pickError }}</p>
        <Button size="sm" variant="outline" class="mt-1.5" data-testid="migration-pick-retry" @click="retryPick">
          {{ $t("common.retry") }}
        </Button>
      </div>
      <i18n-t
        v-if="notesOnly"
        scope="global"
        keypath="sites.migration.nothingToWrite"
        tag="p"
        class="mt-1.5"
        data-testid="migration-nothing-to-write"
      >
        <template #file><code class="font-mono">.yerd.toml</code></template>
      </i18n-t>
      <button
        v-if="importSettings && !notesOnly"
        type="button"
        class="mt-1.5 inline-flex items-center gap-1 text-xs font-medium text-brand hover:underline"
        :aria-expanded="showDetails"
        data-testid="migration-details-toggle"
        @click="showDetails = !showDetails"
      >
        <ChevronDown :class="showDetails ? 'size-3.5 rotate-180' : 'size-3.5'" aria-hidden="true" />
        {{ showDetails ? $t("sites.migration.hideDetails") : $t("sites.migration.showDetails") }}
      </button>
      <MigrationPreview
        v-if="
          shownMigration &&
          (notesOnly || (importSettings && (pickError !== null || showDetails || migration.contents === null)))
        "
        class="mt-2.5"
        :preview="shownMigration"
        @pick="pickTool"
      />
    </InfoBanner>

    <template v-if="usingTranslatedFile">
      <p class="mt-5 text-[13px] font-semibold">{{ $t("sites.linkFolder.siteName") }}</p>
      <p class="mt-2 font-mono text-[13px]" data-testid="project-file-name">
        {{ linkedName }}.{{ tld }}
      </p>
      <p class="mt-1 text-xs text-muted-foreground">
        {{ usingMigration ? $t("sites.migration.fromImport") : $t("sites.linkFolder.fromFile") }}
      </p>
    </template>

    <template v-else>
      <label class="mt-5 block text-[13px] font-semibold" for="link-name">
        {{ $t("sites.linkFolder.siteName") }}
      </label>
      <SuffixInput
        id="link-name"
        class="mt-2"
        :model-value="name"
        :suffix="`.${tld}`"
        placeholder="myapp"
        :aria-label="$t('sites.linkFolder.siteName')"
        @update:model-value="typeName"
        @keydown.enter="valid && submit()"
      />

      <p v-if="ignoringFile" class="mt-5 text-xs text-muted-foreground" data-testid="project-file-defaults">
        <i18n-t scope="global" keypath="sites.linkFolder.defaults" tag="span">
          <template #file><code class="font-mono">.yerd.local.toml</code></template>
        </i18n-t>
      </p>
      <div v-else class="mt-5 grid grid-cols-[auto_1fr] items-start gap-x-10 gap-y-2">
        <span class="text-[13px] font-semibold">{{ $t("sites.linkFolder.phpVersion") }}</span>
        <span class="text-[13px] font-semibold">HTTPS</span>
        <div>
          <SegmentedControl
            v-if="phpOptions.length && phpOptions.length <= SEGMENTED_MAX"
            v-model="php"
            :options="phpOptions"
            :aria-label="$t('sites.linkFolder.phpVersion')"
          />
          <Select
            v-else-if="phpOptions.length"
            v-model="php"
            :options="phpSelectOptions"
            :aria-label="$t('sites.linkFolder.phpVersion')"
          />
          <span v-else class="text-xs text-muted-foreground">{{ $t("sites.linkFolder.noPhp") }}</span>
        </div>
        <div class="flex h-7 items-center gap-2.5">
          <Switch v-model="secure" :aria-label="$t('sites.linkFolder.serveHttps')" />
          <span class="text-[13px] text-muted-foreground">{{ secure ? $t("common.on") : $t("common.off") }}</span>
        </div>
      </div>
    </template>

    <template #footer>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!valid || looking" @click="submit"><Link2 /> {{ $t("sites.linkFolder.link") }}</Button>
    </template>
  </DialogFrame>
</template>
