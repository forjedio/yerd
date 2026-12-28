<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import {
  Camera,
  Download,
  Ellipsis,
  ExternalLink,
  FileUp,
  Plug,
  Plus,
  Search,
  Trash2,
  Upload,
} from "lucide-vue-next";

import DatabaseSnapshotsDialog from "@/components/services/DatabaseSnapshotsDialog.vue";
import { type DbJobResult, jobWarnings, warningDetail, withWarnings } from "@/components/services/dbJob";
import { CONFIRM_BTN, FIELD, ROW } from "@/components/services/styles";
import { CARD } from "@/components/ui/styles";
import Button from "@/components/ui/Button.vue";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { useResource } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import {
  backupDatabase,
  createDatabase,
  dropDatabase,
  importDatabase,
  IpcError,
  jobCancel,
  listDbSnapshots,
  listTools,
  openAdminer,
  openInBrowser,
  pickOpenFile,
  pickSaveFile,
  pollJobToEnd,
  restoreDatabase,
} from "@/ipc/client";
import type { ServiceStatus } from "@/ipc/types";
import { databaseExportFilename } from "@/lib/databaseFilename";
import {
  databasesFooter,
  dbNameHint,
  fileName,
  groupDatabases,
  backupExtension,
  isProtectedDatabase,
  isValidDbName,
  supportsSqlImport,
} from "@/lib/services";
import { cn } from "@/lib/utils";

/**
 * The inspector's Databases card for a SQL engine: create, filter, fold
 * Laravel's parallel-testing copies under the database they came from, and a
 * row menu to back up, restore, open its Snapshots dialog (with the database's
 * snapshot count, fetched when the menu opens), use in Connect, open in Adminer
 * (when Adminer is installed, from the Tooling list it shares) or delete, plus
 * an Import action in the header. ClickHouse has no Import or Adminer, backs
 * up to `.zip`, and its `default` database can't be deleted or restored into.
 * Delete and restore confirm in place, in the row itself. The view owns the list (so the list row's count, the Connect
 * picker and this card agree); this card runs the mutations and emits
 * `changed` for the view to re-list.
 *
 * Snapshot and import jobs share one job state owned here: while one runs, the
 * row actions and header buttons are disabled, and its latest progress line
 * shows with a Cancel button. A finished job re-lists the databases, so the
 * list filters are locked meanwhile to keep the list fixed until then.
 *
 * The Snapshots dialog stays bound to the service it was opened for. It closes
 * when the inspector switches service or the engine stops, but only once no job
 * runs, so a running job's progress and Cancel stay reachable. Pending
 * confirm, create and import input is dropped on a switch; during a job it is
 * hidden instead and dropped when the job ends, except a running import's row,
 * which stays visible with its Cancel.
 *
 * `layerOpen` is true while a row menu is open, so the drawer leaves Escape to
 * it; the inline inputs and confirm rows stop Escape themselves.
 */
const props = defineProps<{
  service: ServiceStatus;
  names: string[] | null;
  loading: boolean;
  error: string | null;
  /** The database the Connect card shows, highlighted in the list. */
  connectDb: string;
}>();

const emit = defineEmits<{
  changed: [];
  useInConnect: [name: string];
}>();

const layerOpen = defineModel<boolean>("layerOpen", { default: false });

const { t } = useI18n();
const toast = useToast();
const { data: tools, refresh: refreshTools } = useResource("tools", listTools, {
  immediate: false,
});
onMounted(() => {
  if (tools.value === null) void refreshTools();
});

const filter = ref("");
const hideCopies = ref(true);
const creating = ref(false);
const newName = ref("");
const confirm = ref<{ kind: "drop" | "restore"; name: string; path?: string } | null>(null);
const busy = ref(false);
const menuOpen = ref<Record<string, boolean>>({});
const cancelButton = ref<HTMLButtonElement | null>(null);
const createInput = ref<HTMLInputElement | null>(null);
/** The database whose Snapshots dialog is open, with the service it was opened
 *  for, so a running job and its reloads keep targeting that engine. */
const snapshotsFor = ref<{ service: string; db: string; restoreBlocked: boolean } | null>(null);
/** The service the card's pending inputs (confirm, create, import, dialog)
 *  belong to; they are reset once the inspector has switched service and no
 *  job runs. */
const stateService = ref(props.service.service);
/** Whether the pending inputs belong to the service on show; while a job runs
 *  across a switch they are hidden, apart from a running import's row. */
const ownState = computed(() => stateService.value === props.service.service);
const snapshotCounts = ref<Record<string, number>>({});
const countSeq: Record<string, number> = {};
const importing = ref<{ path: string } | null>(null);
const importName = ref("");
const importInput = ref<HTMLInputElement | null>(null);
const importRunning = ref(false);
const jobRunning = ref(false);
const jobDetail = ref("");
const jobId = ref<string | null>(null);
const cancelRequested = ref(false);

const running = computed(() => props.service.state === "running");
const all = computed(() => props.names ?? []);
const grouped = computed(() =>
  groupDatabases(all.value, { hideCopies: hideCopies.value, filter: filter.value }),
);
const footer = computed(() => databasesFooter(grouped.value.counts, hideCopies.value));
const trimmedName = computed(() => newName.value.trim());
const nameInvalid = computed(() => trimmedName.value !== "" && !isValidDbName(trimmedName.value));
const locked = computed(() => busy.value || jobRunning.value);
const importable = computed(() => supportsSqlImport(props.service));
const adminerReady = computed(() =>
  (tools.value ?? []).some((tool) => tool.id === "adminer" && tool.installed),
);

watch(
  menuOpen,
  (open) => {
    layerOpen.value = Object.values(open).some(Boolean);
  },
  { deep: true },
);

/** A row menu can unmount while open (the engine stops, the row is filtered
 *  out, a confirm replaces it) without emitting `update:open(false)`, so its
 *  flag is dropped here or the drawer would keep leaving Escape to it. */
function forgetMenu(name: string): void {
  if (!(name in menuOpen.value)) return;
  const { [name]: _gone, ...rest } = menuOpen.value;
  menuOpen.value = rest;
  layerOpen.value = Object.values(rest).some(Boolean);
}

onBeforeUnmount(() => {
  layerOpen.value = false;
});

watch(
  confirm,
  async (c) => {
    if (!c) return;
    await nextTick();
    cancelButton.value?.focus();
  },
  { flush: "post" },
);

function setCancelButton(el: unknown): void {
  cancelButton.value = el instanceof HTMLButtonElement ? el : null;
}

async function openCreate(): Promise<void> {
  creating.value = true;
  newName.value = "";
  await nextTick();
  createInput.value?.focus();
}

function cancelCreate(): void {
  creating.value = false;
  newName.value = "";
}

async function doCreateDb(): Promise<void> {
  const name = trimmedName.value;
  if (!isValidDbName(name) || locked.value) return;
  busy.value = true;
  try {
    await createDatabase(props.service.service, name);
    toast.success(t("services.databases.created", { name }));
    cancelCreate();
    emit("changed");
  } catch (e) {
    toast.error(t("services.databases.createFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
}

function later(fn: () => void): void {
  void nextTick(fn);
}

async function doOpenAdminer(name: string): Promise<void> {
  try {
    const url = await openAdminer(props.service.service, name);
    await openInBrowser(url);
  } catch (e) {
    toast.error(t("services.databases.adminerFailed"), (e as IpcError).message);
  }
}

function selectForConnect(name: string): void {
  if (!busy.value) emit("useInConnect", name);
}

function askDrop(name: string): void {
  later(() => {
    confirm.value = { kind: "drop", name };
  });
}

async function doDropDb(name: string): Promise<void> {
  busy.value = true;
  confirm.value = null;
  try {
    await dropDatabase(props.service.service, name);
    toast.success(t("services.databases.dropped", { name }));
    emit("changed");
  } catch (e) {
    toast.error(t("services.databases.dropFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
}

async function doBackupDb(name: string): Promise<void> {
  const path = await pickSaveFile(databaseExportFilename(name, backupExtension(props.service)));
  if (!path) return;
  busy.value = true;
  try {
    await backupDatabase(props.service.service, name, path);
    toast.success(t("services.databases.backedUp", { name }), t("services.databases.savedTo", { path }));
  } catch (e) {
    toast.error(t("services.databases.backupFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
}

/** Pick the file first, then confirm in the row (restore overwrites data). */
async function startRestoreDb(name: string): Promise<void> {
  const path = await pickOpenFile();
  if (!path) return;
  confirm.value = { kind: "restore", name, path };
}

async function doRestoreDb(): Promise<void> {
  const pending = confirm.value;
  if (!pending?.path) return;
  busy.value = true;
  confirm.value = null;
  try {
    await restoreDatabase(props.service.service, pending.name, pending.path);
    toast.success(t("services.databases.restored", { name: pending.name }));
    emit("changed");
  } catch (e) {
    toast.error(t("services.databases.restoreFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
    forgetCount(pending.name);
  }
}

/** Escape clears a non-empty filter and stops there; an empty one lets Escape
 *  through to the drawer. */
function clearFilter(event: KeyboardEvent): void {
  if (!filter.value) return;
  event.stopPropagation();
  filter.value = "";
}

function cancelConfirm(): void {
  confirm.value = null;
}

/**
 * Start a job and poll it to the end, keeping its latest log line in
 * `jobDetail` and collecting its `warning:` lines; a Cancel pressed before the
 * job id arrives is sent once it does. Resolves with the terminal
 * state and those warnings; a failed job throws an `IpcError` carrying the
 * daemon's message followed by the warnings. While a job already runs it starts
 * nothing and resolves `"running"`, which callers treat as a no-op.
 */
async function runJob(start: () => Promise<string>): Promise<DbJobResult> {
  if (jobRunning.value) return { state: "running", warnings: [] };
  jobRunning.value = true;
  jobDetail.value = "";
  cancelRequested.value = false;
  const warnings: string[] = [];
  try {
    const id = await start();
    jobId.value = id;
    if (cancelRequested.value) await cancelJob();
    const final = await pollJobToEnd(
      id,
      (lines) => {
        warnings.push(...jobWarnings(lines));
        const last = lines[lines.length - 1];
        if (last) jobDetail.value = last;
      },
      undefined,
      500,
      5,
    );
    if (final.state === "failed") {
      throw new IpcError(withWarnings(final.error ?? t("services.databases.jobFailed"), warnings));
    }
    return { state: final.state, warnings };
  } finally {
    jobRunning.value = false;
    jobDetail.value = "";
    jobId.value = null;
    cancelRequested.value = false;
  }
}

/** Cancel the running job. A cancel pressed while the job is still starting is
 *  remembered and sent as soon as its id arrives. */
async function cancelJob(): Promise<void> {
  const id = jobId.value;
  if (!id) {
    if (jobRunning.value) cancelRequested.value = true;
    return;
  }
  try {
    await jobCancel(id);
  } catch (e) {
    toast.error(t("services.databases.cancelFailed"), (e as IpcError).message);
  }
}

function openSnapshots(name: string): void {
  later(() => {
    snapshotsFor.value = {
      service: props.service.service,
      db: name,
      restoreBlocked: isProtectedDatabase(props.service, name),
    };
  });
}

function forgetCount(name: string): void {
  countSeq[name] = (countSeq[name] ?? 0) + 1;
  const { [name]: _gone, ...rest } = snapshotCounts.value;
  snapshotCounts.value = rest;
}

function setCount(name: string, count: number): void {
  countSeq[name] = (countSeq[name] ?? 0) + 1;
  snapshotCounts.value = { ...snapshotCounts.value, [name]: count };
}

/** Fetch `name`'s snapshot count for its row menu. Nothing shows while it loads
 *  or when it fails, and a reply older than a newer fetch or update is dropped. */
async function loadCount(name: string): Promise<void> {
  forgetCount(name);
  const seq = countSeq[name];
  try {
    const r = await listDbSnapshots(props.service.service, name);
    if (countSeq[name] === seq) setCount(name, r.snapshots.length);
  } catch {
    if (countSeq[name] === seq) forgetCount(name);
  }
}

function onMenuOpen(name: string, open: boolean): void {
  if (!open) return;
  void loadCount(name);
  void refreshTools();
}

/** Drop the pending inputs of a service the inspector has switched away from:
 *  the Snapshots dialog, a restore or drop confirm, the create and import rows. */
function resetForService(): void {
  stateService.value = props.service.service;
  snapshotsFor.value = null;
  confirm.value = null;
  creating.value = false;
  newName.value = "";
  importing.value = null;
  importName.value = "";
}

watch(
  () => props.service.service,
  () => {
    for (const name of Object.keys(countSeq)) countSeq[name] = (countSeq[name] ?? 0) + 1;
    snapshotCounts.value = {};
    if (!jobRunning.value) resetForService();
  },
);

watch([running, jobRunning], ([isRunning, hasJob]) => {
  if (hasJob) return;
  if (stateService.value !== props.service.service) resetForService();
  else if (!isRunning) snapshotsFor.value = null;
});

function onSnapshotsLoaded(count: number): void {
  const open = snapshotsFor.value;
  if (open && open.service === props.service.service) setCount(open.db, count);
}

async function startImport(): Promise<void> {
  const path = await pickOpenFile();
  if (!path) return;
  importing.value = { path };
  importName.value = "";
  await nextTick();
  importInput.value?.focus();
}

function cancelImport(): void {
  if (importRunning.value) return;
  importing.value = null;
  importName.value = "";
}

async function doImport(): Promise<void> {
  const pending = importing.value;
  const name = importName.value.trim();
  if (!pending || !name || locked.value) return;
  const file = fileName(pending.path);
  importRunning.value = true;
  try {
    const { state, warnings } = await runJob(() => importDatabase(props.service.service, name, pending.path));
    if (state === "succeeded") {
      toast.success(t("services.databases.import.done", { name, file }));
      importing.value = null;
      importName.value = "";
    } else if (state === "cancelled") {
      toast.info(t("services.databases.import.cancelled"), warningDetail(warnings));
    }
  } catch (e) {
    toast.error(t("services.databases.import.failed"), (e as IpcError).message);
  } finally {
    importRunning.value = false;
  }
  emit("changed");
}
</script>

<template>
  <section :class="cn(CARD, 'flex min-w-0 flex-col')" data-testid="databases-card">
    <header class="flex h-[54px] shrink-0 items-center gap-2 px-4">
      <h3 class="text-sm font-semibold">{{ $t("services.groups.databases") }}</h3>
      <span
        v-if="names"
        class="inline-flex h-[18px] items-center rounded bg-muted px-1.5 font-mono text-[11px] text-muted-foreground"
        data-testid="databases-count"
      >
        {{ all.length }}
      </span>
      <button
        v-if="importable"
        type="button"
        class="ml-auto inline-flex size-[30px] shrink-0 items-center justify-center rounded-md border text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
        :aria-label="$t('services.databases.import.button')"
        :title="$t('services.databases.import.button')"
        :disabled="!running || locked || importing !== null"
        data-testid="databases-import"
        @click="startImport"
      >
        <FileUp class="size-3.5" aria-hidden="true" />
      </button>
      <button
        type="button"
        class="inline-flex h-[30px] shrink-0 items-center whitespace-nowrap gap-1.5 rounded-md border border-brand/30 bg-brand/15 px-3 text-[13px] font-medium text-brand transition-colors hover:bg-brand/25 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
        :disabled="!running || locked"
        @click="openCreate"
      >
        <Plus class="size-3.5" aria-hidden="true" /> {{ $t("services.databases.new") }}
      </button>
    </header>

    <div v-if="creating && ownState" class="px-4 pb-3" @keydown.esc.stop="cancelCreate">
      <div class="flex gap-2">
        <input
          ref="createInput"
          v-model="newName"
          :class="cn(FIELD, 'min-w-0 flex-1')"
          placeholder="my_app"
          :aria-label="$t('services.databases.newName')"
          spellcheck="false"
          autocomplete="off"
          :disabled="busy"
          @keydown.enter="doCreateDb"
        />
        <Button variant="ghost" size="sm" :disabled="busy" @click="cancelCreate">{{ $t("common.cancel") }}</Button>
        <Button size="sm" :disabled="!isValidDbName(trimmedName) || locked" @click="doCreateDb">
          <Spinner v-if="busy" class="size-4" />
          {{ $t("services.databases.create") }}
        </Button>
      </div>
      <p v-if="nameInvalid" class="mt-1.5 text-xs text-destructive">{{ dbNameHint() }}</p>
    </div>

    <div v-if="importing && (importRunning || (running && ownState))" class="px-4 pb-3" data-testid="import-row" @keydown.esc.stop="cancelImport">
      <p class="mb-1.5 truncate text-xs text-muted-foreground" :title="importing.path">
        <i18n-t scope="global" keypath="services.databases.import.from" tag="span">
          <template #file><span class="font-mono">{{ fileName(importing.path) }}</span></template>
        </i18n-t>
      </p>
      <div v-if="importRunning" class="flex items-center gap-2" data-testid="import-progress">
        <Spinner class="size-3.5 shrink-0" />
        <span class="min-w-0 flex-1 truncate text-xs text-muted-foreground">
          {{ jobDetail || $t("services.databases.import.started") }}
        </span>
        <Button variant="ghost" size="sm" data-testid="import-cancel" @click="cancelJob">
          {{ $t("common.cancel") }}
        </Button>
      </div>
      <div v-else class="flex gap-2">
        <input
          ref="importInput"
          v-model="importName"
          :class="cn(FIELD, 'min-w-0 flex-1')"
          :aria-label="$t('services.databases.import.nameLabel')"
          :placeholder="$t('services.databases.import.nameLabel')"
          spellcheck="false"
          autocomplete="off"
          @keydown.enter="doImport"
        />
        <Button variant="ghost" size="sm" @click="cancelImport">{{ $t("common.cancel") }}</Button>
        <Button size="sm" :disabled="!importName.trim() || locked" data-testid="import-go" @click="doImport">
          {{ $t("services.databases.import.confirm") }}
        </Button>
      </div>
      <p v-if="!importRunning" class="mt-1.5 text-[11px] text-faint">{{ $t("services.databases.import.hint") }}</p>
    </div>

    <template v-if="!running">
      <p class="border-t px-4 py-6 text-center text-[13px] text-muted-foreground">
        {{ $t("services.databases.startToSee", { name: service.display_name }) }}
      </p>
    </template>

    <template v-else>
      <div class="flex shrink-0 items-center gap-2 px-2.5 pb-2.5">
        <div class="relative min-w-0 flex-1">
          <Search
            class="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-faint"
            aria-hidden="true"
          />
          <input
            v-model="filter"
            :class="cn(FIELD, 'w-full pl-8 font-sans')"
            :placeholder="$t('services.databases.filter')"
            :aria-label="$t('services.databases.filter')"
            spellcheck="false"
            autocomplete="off"
            :disabled="jobRunning"
            @keydown.esc="clearFilter"
          />
        </div>
        <label class="flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-md border bg-background px-2.5 text-xs text-muted-foreground">
          <Switch
            v-model="hideCopies"
            :aria-label="$t('services.databases.hideCopies')"
            :disabled="jobRunning"
            class="scale-90"
          />
          {{ $t("services.databases.hideCopies") }}
        </label>
      </div>

      <div v-if="loading && !names" class="flex justify-center border-t py-8">
        <Spinner class="size-5" />
      </div>
      <p v-else-if="error" class="border-t px-4 py-6 text-center text-[13px] text-muted-foreground">
        {{ error }}
      </p>
      <p v-else-if="!all.length" class="border-t px-4 py-6 text-center text-[13px] text-muted-foreground">
        {{ $t("services.connect.noDatabases") }}
      </p>
      <p
        v-else-if="!grouped.rows.length"
        class="border-t px-4 py-6 text-center text-[13px] text-muted-foreground"
      >
        {{ $t("services.databases.noMatch", { filter: filter.trim() }) }}
      </p>
      <ul v-else class="max-h-[470px] overflow-y-auto border-t py-1" data-testid="databases-list">
        <li v-for="row in grouped.rows" :key="row.name" :data-db="row.name">
          <div
            v-if="ownState && confirm?.name === row.name && confirm.kind === 'drop'"
            class="mx-1.5 flex min-h-12 items-center gap-2 rounded-md border border-destructive/40 bg-destructive/10 px-3 py-1.5"
            data-testid="confirm-drop"
            @keydown.esc.stop="cancelConfirm"
          >
            <span class="min-w-0 flex-1 text-xs text-destructive">
              <i18n-t scope="global" keypath="services.databases.confirmDrop" tag="span">
                <template #name><span class="font-mono">{{ row.name }}</span></template>
              </i18n-t>
            </span>
            <button
              :ref="setCancelButton"
              type="button"
              :class="cn(CONFIRM_BTN, 'text-muted-foreground hover:bg-accent hover:text-foreground')"
              @click="cancelConfirm"
            >
              {{ $t("common.cancel") }}
            </button>
            <button
              type="button"
              :class="cn(CONFIRM_BTN, 'bg-destructive text-destructive-foreground hover:bg-destructive/90')"
              :disabled="locked"
              @click="doDropDb(row.name)"
            >
              {{ $t("common.delete") }}
            </button>
          </div>
          <div
            v-else-if="ownState && confirm?.name === row.name && confirm.kind === 'restore'"
            class="mx-1.5 flex min-h-12 items-center gap-2 rounded-md border border-warning/40 bg-warning/15 px-3 py-1.5"
            data-testid="confirm-restore"
            @keydown.esc.stop="cancelConfirm"
          >
            <span class="min-w-0 flex-1 truncate text-xs text-warning" :title="confirm.path">
              <i18n-t scope="global" keypath="services.databases.confirmRestore" tag="span">
                <template #name><span class="font-mono">{{ row.name }}</span></template>
                <template #file><span class="font-mono">{{ fileName(confirm.path ?? "") }}</span></template>
              </i18n-t>
            </span>
            <button
              :ref="setCancelButton"
              type="button"
              :class="cn(CONFIRM_BTN, 'text-muted-foreground hover:bg-accent hover:text-foreground')"
              @click="cancelConfirm"
            >
              {{ $t("common.cancel") }}
            </button>
            <button
              type="button"
              :class="cn(CONFIRM_BTN, 'bg-warning text-background hover:bg-warning/90')"
              :disabled="locked"
              @click="doRestoreDb"
            >
              {{ $t("services.databases.restore") }}
            </button>
          </div>
          <div
            v-else
            role="button"
            tabindex="0"
            :aria-pressed="row.name === connectDb"
            :aria-label="$t('services.databases.useInConnectFor', { name: row.name })"
            data-testid="database-row"
            :class="
              cn(
                ROW,
                'mx-1.5 cursor-pointer rounded-md transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring',
                row.name === connectDb ? 'bg-brand/[0.08]' : 'hover:bg-accent/60',
              )
            "
            @click="selectForConnect(row.name)"
            @keydown.enter.self.prevent="selectForConnect(row.name)"
            @keydown.space.self.prevent="selectForConnect(row.name)"
          >
            <span class="min-w-0 flex-1 truncate font-mono text-[13px]">{{ row.name }}</span>
            <span
              v-if="row.copies"
              :class="cn('shrink-0 text-[11px]', row.name === connectDb ? 'text-brand' : 'text-faint')"
              :title="$t('services.databases.copiesTitle', { count: row.copies }, row.copies)"
            >
              {{ $t("services.databases.copiesBadge", { count: row.copies }) }}
            </span>
            <DropdownMenu
              v-model:open="menuOpen[row.name]"
              @update:open="(open: boolean) => onMenuOpen(row.name, open)"
              @vue:before-unmount="forgetMenu(row.name)"
            >
              <DropdownMenuTrigger as-child>
                <button
                  type="button"
                  @click.stop
                  class="flex size-6 shrink-0 items-center justify-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
                  :aria-label="$t('services.databases.actionsFor', { name: row.name })"
                >
                  <Ellipsis class="size-4" />
                </button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end" class="w-[220px]">
                <DropdownMenuItem :disabled="locked" data-action="backup" @select="doBackupDb(row.name)">
                  <Download class="size-4" /> {{ $t("services.databases.backup") }}
                </DropdownMenuItem>
                <DropdownMenuItem
                  :disabled="locked || isProtectedDatabase(service, row.name)"
                  :title="isProtectedDatabase(service, row.name) ? $t('services.databases.defaultProtected') : undefined"
                  data-action="restore"
                  @select="startRestoreDb(row.name)"
                >
                  <Upload class="size-4" /> {{ $t("services.databases.restoreFrom") }}
                </DropdownMenuItem>
                <DropdownMenuItem :disabled="locked" data-action="snapshots" @select="openSnapshots(row.name)">
                  <Camera class="size-4" /> {{ $t("services.databases.snapshots.open") }}
                  <span
                    v-if="snapshotCounts[row.name] !== undefined"
                    class="ml-auto font-mono text-[11px] text-faint"
                    data-testid="snapshot-count"
                  >
                    {{ snapshotCounts[row.name] }}
                  </span>
                </DropdownMenuItem>
                <DropdownMenuItem
                  :disabled="busy"
                  data-action="use"
                  @select="emit('useInConnect', row.name)"
                >
                  <Plug class="size-4" /> {{ $t("services.databases.useInConnect") }}
                </DropdownMenuItem>
                <DropdownMenuItem
                  v-if="adminerReady && importable"
                  :disabled="busy"
                  data-action="adminer"
                  @select="doOpenAdminer(row.name)"
                >
                  <ExternalLink class="size-4" /> {{ $t("services.databases.openInAdminer") }}
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                  :disabled="locked || isProtectedDatabase(service, row.name)"
                  :title="isProtectedDatabase(service, row.name) ? $t('services.databases.defaultProtected') : undefined"
                  class="text-destructive focus:bg-destructive/10 focus:text-destructive"
                  data-action="drop"
                  @select="askDrop(row.name)"
                >
                  <Trash2 class="size-4" /> {{ $t("services.databases.delete") }}
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        </li>
      </ul>

      <footer
        v-if="all.length"
        class="mt-auto flex h-[42px] shrink-0 items-center border-t px-4 text-xs text-faint"
        data-testid="databases-footer"
      >
        {{ footer }}
      </footer>
    </template>

    <DatabaseSnapshotsDialog
      v-if="snapshotsFor !== null"
      :service="snapshotsFor.service"
      :db="snapshotsFor.db"
      :restore-blocked="snapshotsFor.restoreBlocked"
      :job-running="jobRunning"
      :locked="locked"
      :job-detail="jobDetail"
      :run-job="runJob"
      @update:open="(open: boolean) => !open && (snapshotsFor = null)"
      @loaded="onSnapshotsLoaded"
      @changed="emit('changed')"
      @cancel="cancelJob"
    />
  </section>
</template>
