<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { Camera, RotateCcw, Trash2 } from "lucide-vue-next";

import { type DbJobResult, warningDetail } from "@/components/services/dbJob";
import { CONFIRM_BTN, FIELD } from "@/components/services/styles";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { useToast } from "@/composables/useToast";
import {
  createDbSnapshot,
  deleteDbSnapshot,
  IpcError,
  listDbSnapshots,
  restoreDbSnapshot,
  setDbSnapshotKeep,
} from "@/ipc/client";
import type { DbSnapshotSummary } from "@/ipc/types";
import { formatBytes } from "@/lib/services";
import { cn } from "@/lib/utils";

/**
 * The Snapshots dialog for one database, opened from its row menu in the
 * Databases card: take (optionally named), list, restore after an in-row
 * confirm, delete, and the global keep-count for unnamed snapshots. The card
 * owns the job state (`jobRunning`, `jobDetail`, `runJob`) so its own row
 * actions and Import share it; this dialog emits `cancel` for the card to cancel
 * the running job, `changed` after a restore so the view re-lists, and `loaded`
 * with the snapshot count after every successful list. It can't be closed while
 * a job runs, so the job's progress and Cancel stay visible. With
 * `restoreBlocked` (ClickHouse's `default`) every Restore is disabled.
 */
const props = defineProps<{
  service: string;
  db: string;
  /** Whether the daemon refuses to restore into this database. */
  restoreBlocked?: boolean;
  /** Whether a card job runs: shows the progress row and keeps the dialog open. */
  jobRunning: boolean;
  /** Disables the dialog's actions: the card is busy or a job runs. */
  locked: boolean;
  /** The running job's latest progress line. */
  jobDetail: string;
  /** Start a job and poll it to the end; throws an `IpcError` when it fails. */
  runJob: (start: () => Promise<string>) => Promise<DbJobResult>;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  changed: [];
  cancel: [];
  loaded: [count: number];
}>();

const { t, locale } = useI18n();
const toast = useToast();

const snapshots = ref<DbSnapshotSummary[] | null>(null);
const loadError = ref<string | null>(null);
const keep = ref<number | null>(null);
const savedKeep = ref<number>(10);
const snapshotName = ref("");
const confirmId = ref<string | null>(null);
const confirmDeleteId = ref<string | null>(null);
const busy = ref(false);
const savingKeep = ref(false);
const keepLoaded = ref(false);
const cancelButton = ref<HTMLButtonElement | null>(null);
/** The daemon stores the keep-count as a `u32`. */
const MAX_KEEP = 4294967295;
let listSeq = 0;
let keepSeq = 0;

/** Re-list the snapshots and the keep-count. A reply older than the latest
 *  load is dropped, and its keep-count is ignored when a save started or ended
 *  after it was sent, so a slow reply can't undo newer state. The keep-count
 *  stays disabled until a load succeeds, rather than offering a default that
 *  may not be the saved value. */
async function load(): Promise<void> {
  const list = ++listSeq;
  const keepAt = keepSeq;
  try {
    const r = await listDbSnapshots(props.service, props.db);
    if (list !== listSeq) return;
    snapshots.value = r.snapshots;
    emit("loaded", r.snapshots.length);
    if (keepAt === keepSeq && !savingKeep.value) {
      if (!keepLoaded.value || keep.value === savedKeep.value) keep.value = r.keep;
      savedKeep.value = r.keep;
      keepLoaded.value = true;
    }
    loadError.value = null;
  } catch (e) {
    if (list !== listSeq) return;
    loadError.value = (e as IpcError).message;
  }
}

onMounted(load);

watch(
  () => [props.service, props.db],
  () => {
    snapshots.value = null;
    loadError.value = null;
    confirmId.value = null;
    confirmDeleteId.value = null;
    void load();
  },
);

watch(
  [confirmId, confirmDeleteId],
  async ([restoreId, deleteId]) => {
    const id = restoreId ?? deleteId;
    if (!id) return;
    await nextTick();
    cancelButton.value?.focus();
  },
  { flush: "post" },
);

function setCancelButton(el: unknown): void {
  cancelButton.value = el instanceof HTMLButtonElement ? el : null;
}

function label(s: DbSnapshotSummary): string {
  return s.name ?? s.id;
}

function createdAt(s: DbSnapshotSummary): string {
  return new Date(s.created_at * 1000).toLocaleString(locale.value, {
    dateStyle: "medium",
    timeStyle: "short",
  });
}

async function take(): Promise<void> {
  if (props.locked || busy.value) return;
  const name = snapshotName.value.trim();
  busy.value = true;
  try {
    const { state, warnings } = await props.runJob(() =>
      createDbSnapshot(props.service, props.db, name || undefined),
    );
    if (state === "succeeded") {
      toast.success(t("services.databases.snapshots.created", { name: props.db }), warningDetail(warnings));
      snapshotName.value = "";
    } else if (state === "cancelled") {
      toast.info(t("services.databases.snapshots.cancelled"), warningDetail(warnings));
    }
  } catch (e) {
    toast.error(t("services.databases.snapshots.createFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
  await load();
}

async function restore(id: string): Promise<void> {
  confirmId.value = null;
  if (props.locked || busy.value) return;
  busy.value = true;
  try {
    const { state, warnings } = await props.runJob(() => restoreDbSnapshot(props.service, props.db, id));
    if (state === "succeeded") {
      toast.success(t("services.databases.snapshots.restored", { name: props.db, id }), warningDetail(warnings));
    } else if (state === "cancelled") {
      toast.info(t("services.databases.snapshots.cancelled"), warningDetail(warnings));
    }
  } catch (e) {
    toast.error(t("services.databases.snapshots.restoreFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
  emit("changed");
  await load();
}

function askRestore(id: string): void {
  confirmDeleteId.value = null;
  confirmId.value = id;
}

function askDelete(id: string): void {
  confirmId.value = null;
  confirmDeleteId.value = id;
}

async function remove(id: string): Promise<void> {
  confirmDeleteId.value = null;
  if (props.locked || busy.value) return;
  busy.value = true;
  try {
    await deleteDbSnapshot(props.service, props.db, id);
    toast.success(t("services.databases.snapshots.deleted", { id }));
  } catch (e) {
    toast.error(t("services.databases.snapshots.deleteFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
  await load();
}

async function saveKeep(): Promise<void> {
  const value = Number(keep.value);
  if (keep.value === null || !Number.isInteger(value) || value < 1 || value > MAX_KEEP) {
    keep.value = savedKeep.value;
    return;
  }
  if (value === savedKeep.value || savingKeep.value) return;
  keepSeq++;
  savingKeep.value = true;
  try {
    await setDbSnapshotKeep(value);
    savedKeep.value = value;
    toast.success(t("services.databases.snapshots.keepSaved", { count: value }, value));
  } catch (e) {
    keep.value = savedKeep.value;
    toast.error(t("services.databases.snapshots.keepFailed"), (e as IpcError).message);
  } finally {
    keepSeq++;
    savingKeep.value = false;
  }
  if (savedKeep.value !== value) void load();
}

/** Escape in an open confirm backs out of it without closing the dialog. */
function cancelConfirms(): void {
  confirmId.value = null;
  confirmDeleteId.value = null;
}

function close(): void {
  if (!props.jobRunning) emit("update:open", false);
}
</script>

<template>
  <DialogFrame
    :open="true"
    :title="$t('services.databases.snapshots.title', { name: db })"
    width="lg"
    :locked="jobRunning"
    @update:open="(v: boolean) => !v && close()"
  >
    <template #title>
      <span class="min-w-0 truncate" data-testid="snapshots-title">
        <i18n-t scope="global" keypath="services.databases.snapshots.title" tag="span">
          <template #name><span class="font-mono">{{ db }}</span></template>
        </i18n-t>
      </span>
    </template>

    <div data-testid="snapshots-dialog">
      <section>
        <h4 class="mb-1.5 text-xs font-medium text-muted-foreground">{{ $t("services.databases.snapshots.newSection") }}</h4>
        <div class="flex gap-2">
          <input
            v-model="snapshotName"
            :class="cn(FIELD, 'min-w-0 flex-1')"
            :placeholder="$t('services.databases.snapshots.namePlaceholder')"
            :aria-label="$t('services.databases.snapshots.nameLabel')"
            spellcheck="false"
            autocomplete="off"
            :disabled="locked"
            @keydown.enter="take"
          />
          <Button size="sm" :disabled="locked || busy" data-testid="snapshots-take" @click="take">
            <Camera class="size-3.5" /> {{ $t("services.databases.snapshots.take") }}
          </Button>
        </div>
      </section>

      <div
        v-if="jobRunning"
        class="mt-2 flex items-center gap-2 rounded-md border bg-background px-2.5 py-1.5"
        data-testid="snapshots-progress"
      >
        <Spinner class="size-3.5 shrink-0" />
        <span class="min-w-0 flex-1 truncate text-xs text-muted-foreground">
          {{ jobDetail || $t("services.databases.snapshots.working") }}
        </span>
        <button
          type="button"
          :class="cn(CONFIRM_BTN, 'text-muted-foreground hover:bg-accent hover:text-foreground')"
          data-testid="snapshots-cancel"
          @click="emit('cancel')"
        >
          {{ $t("common.cancel") }}
        </button>
      </div>

      <section class="mt-4">
        <h4 class="mb-1 text-xs font-medium text-muted-foreground">{{ $t("services.databases.snapshots.listSection") }}</h4>
        <div v-if="!snapshots && !loadError" class="flex justify-center py-4">
          <Spinner class="size-4" />
        </div>
        <p v-else-if="loadError" class="py-3 text-center text-xs text-muted-foreground">{{ loadError }}</p>
        <p v-else-if="!snapshots?.length" class="py-3 text-center text-xs text-muted-foreground">
          {{ $t("services.databases.snapshots.empty") }}
        </p>
        <ul v-else class="max-h-[320px] overflow-y-auto rounded-md border" data-testid="snapshots-list">
          <li v-for="s in snapshots" :key="s.id" :data-snapshot="s.id" class="border-b px-1.5 py-0.5 last:border-b-0">
            <div
              v-if="confirmId === s.id"
              class="flex min-h-10 items-center gap-2 rounded-md border border-warning/40 bg-warning/15 px-2.5 py-1"
              data-testid="confirm-snapshot-restore"
              @keydown.esc.stop="cancelConfirms"
            >
              <span class="min-w-0 flex-1 text-xs text-warning">
                <i18n-t scope="global" keypath="services.databases.snapshots.confirmRestore" tag="span">
                  <template #name><span class="font-mono">{{ db }}</span></template>
                  <template #snapshot><span class="font-mono">{{ label(s) }}</span></template>
                </i18n-t>
              </span>
              <button
                :ref="setCancelButton"
                type="button"
                :class="cn(CONFIRM_BTN, 'text-muted-foreground hover:bg-accent hover:text-foreground')"
                @click="confirmId = null"
              >
                {{ $t("common.cancel") }}
              </button>
              <button
                type="button"
                :class="cn(CONFIRM_BTN, 'bg-warning text-background hover:bg-warning/90')"
                :disabled="locked || busy"
                data-testid="confirm-snapshot-restore-go"
                @click="restore(s.id)"
              >
                {{ $t("services.databases.snapshots.restore") }}
              </button>
            </div>
            <div
              v-else-if="confirmDeleteId === s.id"
              class="flex min-h-10 items-center gap-2 rounded-md border border-destructive/40 bg-destructive/10 px-2.5 py-1"
              data-testid="confirm-snapshot-delete"
              @keydown.esc.stop="cancelConfirms"
            >
              <span class="min-w-0 flex-1 text-xs text-destructive">
                <i18n-t scope="global" keypath="services.databases.snapshots.confirmDelete" tag="span">
                  <template #snapshot><span class="font-mono">{{ label(s) }}</span></template>
                </i18n-t>
              </span>
              <button
                :ref="setCancelButton"
                type="button"
                :class="cn(CONFIRM_BTN, 'text-muted-foreground hover:bg-accent hover:text-foreground')"
                data-testid="confirm-snapshot-delete-cancel"
                @click="confirmDeleteId = null"
              >
                {{ $t("common.cancel") }}
              </button>
              <button
                type="button"
                :class="cn(CONFIRM_BTN, 'bg-destructive text-background hover:bg-destructive/90')"
                :disabled="locked || busy"
                data-testid="confirm-snapshot-delete-go"
                @click="remove(s.id)"
              >
                {{ $t("services.databases.snapshots.delete") }}
              </button>
            </div>
            <div v-else class="flex min-h-11 items-center gap-3 py-1 pl-1 text-xs">
              <div class="min-w-0 flex-1">
                <div class="truncate font-mono text-[13px]" :title="s.id">{{ label(s) }}</div>
                <div v-if="s.name" class="truncate font-mono text-[11px] text-faint">{{ s.id }}</div>
              </div>
              <div class="shrink-0 text-right text-[11px] text-muted-foreground">
                <div>{{ createdAt(s) }}</div>
                <div class="text-faint">{{ formatBytes(s.size_bytes) }}</div>
              </div>
              <button
                type="button"
                class="flex size-6 shrink-0 items-center justify-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
                :aria-label="$t('services.databases.snapshots.restoreAria', { id: label(s) })"
                :title="restoreBlocked ? $t('services.databases.defaultProtected') : undefined"
                :disabled="locked || busy || restoreBlocked"
                data-action="restore-snapshot"
                @click="askRestore(s.id)"
              >
                <RotateCcw class="size-3.5" />
              </button>
              <button
                type="button"
                class="flex size-6 shrink-0 items-center justify-center rounded text-faint transition-colors hover:bg-destructive/10 hover:text-destructive focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
                :aria-label="$t('services.databases.snapshots.deleteAria', { id: label(s) })"
                :disabled="locked || busy"
                data-action="delete-snapshot"
                @click="askDelete(s.id)"
              >
                <Trash2 class="size-3.5" />
              </button>
            </div>
          </li>
        </ul>
      </section>

      <section class="mt-4 border-t pt-3">
        <label class="flex items-center gap-2 text-xs text-muted-foreground">
          {{ $t("services.databases.snapshots.keepLabel") }}
          <input
            v-model.number="keep"
            type="number"
            min="1"
            step="1"
            :class="cn(FIELD, 'w-16')"
            :disabled="savingKeep || !keepLoaded"
            data-testid="snapshots-keep"
            @change="saveKeep"
          />
        </label>
        <p class="mt-1 text-[11px] text-faint">{{ $t("services.databases.snapshots.keepHint") }}</p>
      </section>
    </div>

    <template #footer>
      <Button variant="outline" :disabled="jobRunning" data-testid="snapshots-close" @click="close">
        {{ $t("common.close") }}
      </Button>
    </template>
  </DialogFrame>
</template>
