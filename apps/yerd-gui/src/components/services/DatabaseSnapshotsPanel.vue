<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { Camera, RotateCcw, Trash2, X } from "lucide-vue-next";

import { type DbJobResult, warningDetail } from "@/components/services/dbJob";
import { CONFIRM_BTN, FIELD } from "@/components/services/styles";
import Button from "@/components/ui/Button.vue";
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
 * Inline snapshot controls for one database, shown under its row in the
 * Databases card: take (optionally named), list, restore after an in-row
 * confirm, delete, and the global keep-count for unnamed snapshots. The card
 * owns the job state (`jobRunning`, `jobDetail`, `runJob`) so its own row
 * actions and Import share it; this panel emits `cancel` for the card to cancel
 * the running job, and `changed` after a restore so the view re-lists.
 */
const props = defineProps<{
  service: string;
  db: string;
  /** Whether a card job runs: shows the progress row and keeps the panel open. */
  jobRunning: boolean;
  /** Disables the panel's actions: the card is busy or a job runs. */
  locked: boolean;
  /** The running job's latest progress line. */
  jobDetail: string;
  /** Start a job and poll it to the end; throws an `IpcError` when it fails. */
  runJob: (start: () => Promise<string>) => Promise<DbJobResult>;
}>();

const emit = defineEmits<{
  close: [];
  changed: [];
  cancel: [];
}>();

const { t, locale } = useI18n();
const toast = useToast();

const snapshots = ref<DbSnapshotSummary[] | null>(null);
const loadError = ref<string | null>(null);
const keep = ref<number>(10);
const savedKeep = ref<number>(10);
const snapshotName = ref("");
const confirmId = ref<string | null>(null);
const confirmDeleteId = ref<string | null>(null);
const busy = ref(false);
const savingKeep = ref(false);
const cancelButton = ref<HTMLButtonElement | null>(null);

async function load(): Promise<void> {
  try {
    const r = await listDbSnapshots(props.service, props.db);
    snapshots.value = r.snapshots;
    keep.value = r.keep;
    savedKeep.value = r.keep;
    loadError.value = null;
  } catch (e) {
    loadError.value = (e as IpcError).message;
  }
}

onMounted(load);

watch(
  () => [props.service, props.db],
  () => {
    snapshots.value = null;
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
      toast.success(t("services.databases.snapshots.created", { name: props.db }));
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
      toast.success(t("services.databases.snapshots.restored", { name: props.db, id }));
    } else if (state === "cancelled") {
      toast.info(t("services.databases.snapshots.cancelled"), warningDetail(warnings));
    }
  } catch (e) {
    toast.error(t("services.databases.snapshots.restoreFailed"), (e as IpcError).message);
  } finally {
    busy.value = false;
  }
  emit("changed");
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
  if (!Number.isInteger(value) || value < 1) {
    keep.value = savedKeep.value;
    return;
  }
  if (value === savedKeep.value || savingKeep.value) return;
  savingKeep.value = true;
  try {
    await setDbSnapshotKeep(value);
    savedKeep.value = value;
    toast.success(t("services.databases.snapshots.keepSaved", { count: value }, value));
  } catch (e) {
    keep.value = savedKeep.value;
    toast.error(t("services.databases.snapshots.keepFailed"), (e as IpcError).message);
  } finally {
    savingKeep.value = false;
  }
}

/** Escape backs out of an open confirm first, then closes the panel (not while
 *  a job runs, so its progress stays visible). */
function onEscape(): void {
  if (confirmId.value || confirmDeleteId.value) {
    confirmId.value = null;
    confirmDeleteId.value = null;
    return;
  }
  if (!props.jobRunning) emit("close");
}
</script>

<template>
  <div
    class="mx-1.5 mb-1.5 mt-0.5 rounded-md border bg-muted/30 p-2.5"
    data-testid="snapshots-panel"
    @keydown.esc.stop="onEscape"
  >
    <div class="mb-2 flex items-center gap-2">
      <h4 class="min-w-0 flex-1 truncate text-xs font-semibold">
        <i18n-t scope="global" keypath="services.databases.snapshots.title" tag="span">
          <template #name><span class="font-mono">{{ db }}</span></template>
        </i18n-t>
      </h4>
      <button
        type="button"
        class="flex size-6 shrink-0 items-center justify-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
        :aria-label="$t('common.close')"
        :disabled="jobRunning"
        data-testid="snapshots-close"
        @click="emit('close')"
      >
        <X class="size-3.5" />
      </button>
    </div>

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

    <div v-if="!snapshots && !loadError" class="flex justify-center py-4">
      <Spinner class="size-4" />
    </div>
    <p v-else-if="loadError" class="py-3 text-center text-xs text-muted-foreground">{{ loadError }}</p>
    <p v-else-if="!snapshots?.length" class="py-3 text-center text-xs text-muted-foreground">
      {{ $t("services.databases.snapshots.empty") }}
    </p>
    <ul v-else class="mt-2 max-h-[240px] overflow-y-auto" data-testid="snapshots-list">
      <li v-for="s in snapshots" :key="s.id" :data-snapshot="s.id">
        <div
          v-if="confirmId === s.id"
          class="flex min-h-10 items-center gap-2 rounded-md border border-warning/40 bg-warning/15 px-2.5 py-1"
          data-testid="confirm-snapshot-restore"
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
        <div v-else class="flex min-h-10 items-center gap-2 py-1 pl-1 text-xs">
          <div class="min-w-0 flex-1">
            <div class="truncate font-mono" :title="s.id">{{ label(s) }}</div>
            <div class="truncate text-[11px] text-faint">{{ createdAt(s) }} · {{ formatBytes(s.size_bytes) }}</div>
          </div>
          <button
            type="button"
            class="flex size-6 shrink-0 items-center justify-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
            :aria-label="$t('services.databases.snapshots.restoreAria', { id: label(s) })"
            :disabled="locked || busy"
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

    <div class="mt-2 border-t pt-2">
      <label class="flex items-center gap-2 text-xs text-muted-foreground">
        {{ $t("services.databases.snapshots.keepLabel") }}
        <input
          v-model.number="keep"
          type="number"
          min="1"
          step="1"
          :class="cn(FIELD, 'w-16')"
          :disabled="savingKeep"
          data-testid="snapshots-keep"
          @change="saveKeep"
        />
      </label>
      <p class="mt-1 text-[11px] text-faint">{{ $t("services.databases.snapshots.keepHint") }}</p>
    </div>
  </div>
</template>
