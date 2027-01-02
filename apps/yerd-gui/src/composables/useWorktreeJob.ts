import { computed, onUnmounted, ref } from "vue";

import { t } from "@/i18n";
import { phaseLabel } from "@/composables/useCreateSiteJob";
import { useOperations } from "@/composables/useOperations";
import { invalidate } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import { IpcError, jobCancel, jobStatus, worktreeAdd, worktreeSetup } from "@/ipc/client";
import type { JobState, WorktreeAddSpec } from "@/ipc/types";

/** What `worktree_setup` does, in the daemon's phase names (wire tokens). */
const SETUP_PHASES = [
  "Registering",
  "Copying files",
  "Configuring",
  "Preparing database",
  "Installing dependencies",
  "Migrating",
  "Building",
];

/** The phase the daemon reports just before the job succeeds. It is no step of
 *  its own, so the last real one stays active until the job ends. */
const DONE_PHASE = "Done";

/** What the dialog needs to redraw a job it didn't start. */
export interface WorktreeJobSnapshot {
  kind: "add" | "setup";
  /** The main checkout's site, when it is known. */
  parent?: string;
  branch: string;
  /** The worktree's folder, known up front for a setup only. */
  path?: string;
  phases: string[];
}

export interface WorktreeJobOptions {
  /** Whether the dialog showing the job is open (a finish it shows isn't toasted). */
  isOpen: () => boolean;
  /** Refreshes the site list once the job has ended, whatever the outcome. */
  onFinished: () => Promise<void>;
}

const OPERATION_ID = "worktree-setup";
const POLL_MS = 600;
/** Failed polls in a row before the job counts as lost. */
const MAX_POLL_FAILURES = 5;

const state = ref<JobState>("running");
const phase = ref("Starting");
const log = ref<string[]>([]);
const error = ref<string | null>(null);
/** The daemon's code when it refused to start the job, else null. */
const refusal = ref<string | null>(null);
const cancelRequested = ref(false);
const started = ref(false);
const jobId = ref<string | null>(null);
const startedAt = ref<number | null>(null);
const finishedAt = ref<number | null>(null);
const snapshot = ref<WorktreeJobSnapshot | null>(null);
let cursor = 0;
let pollFailures = 0;
let pollTimer: ReturnType<typeof setTimeout> | null = null;
let generation = 0;
let viewer: WorktreeJobOptions | null = null;

const inFlight = computed(() => started.value && state.value === "running");

function stop(): void {
  if (pollTimer !== null) {
    clearTimeout(pollTimer);
    pollTimer = null;
  }
}

function clear(): void {
  stop();
  generation += 1;
  started.value = false;
  jobId.value = null;
  cursor = 0;
  pollFailures = 0;
  state.value = "running";
  phase.value = "Starting";
  log.value = [];
  error.value = null;
  refusal.value = null;
  cancelRequested.value = false;
  startedAt.value = null;
  finishedAt.value = null;
  snapshot.value = null;
}

function reset(): void {
  if (!inFlight.value) clear();
}

/** Record the end of the job. The site list is refreshed first, so a dialog
 *  that turns to its Done screen already knows the new site's address. */
async function finish(final: JobState, message: string | null): Promise<void> {
  const gen = generation;
  finishedAt.value = Date.now();
  await (viewer ? viewer.onFinished() : invalidate("sites")).catch(() => undefined);
  if (gen !== generation) return;
  error.value = message;
  state.value = final;
  useOperations().end(OPERATION_ID);
  if (viewer?.isOpen()) return;
  const branch = snapshot.value?.branch ?? "";
  const toast = useToast();
  if (final === "succeeded") toast.success(t("sites.worktree.ready", { branch }));
  else if (final === "failed") {
    toast.error(t("sites.worktree.setupFailed", { branch }), message ?? undefined);
  }
}

/** Follow the job. A poll that fails is tried again, since the job goes on
 *  without it, unless the daemon no longer knows the job. */
async function poll(): Promise<void> {
  const id = jobId.value;
  if (!id) return;
  try {
    const r = await jobStatus(id, cursor);
    if (jobId.value !== id) return;
    pollFailures = 0;
    log.value.push(...r.log);
    cursor = r.next_cursor;
    if (r.phase !== DONE_PHASE) phase.value = r.phase;
    if (r.state === "running") {
      useOperations().update(OPERATION_ID, { detail: phaseLabel(phase.value) });
      pollTimer = setTimeout(() => void poll(), POLL_MS);
      return;
    }
    await finish(r.state, r.error);
  } catch (e) {
    if (jobId.value !== id) return;
    pollFailures += 1;
    if ((e as IpcError).code !== "not_found" && pollFailures < MAX_POLL_FAILURES) {
      pollTimer = setTimeout(() => void poll(), POLL_MS);
      return;
    }
    await finish("failed", (e as IpcError).message);
  }
}

/** Start a job with `begin`, which returns its id. Only one runs at a time: a
 *  start while one is in flight is ignored. */
async function start(snap: WorktreeJobSnapshot, begin: () => Promise<string>): Promise<void> {
  if (inFlight.value) return;
  clear();
  const gen = generation;
  started.value = true;
  startedAt.value = Date.now();
  snapshot.value = snap;
  useOperations().begin({
    id: OPERATION_ID,
    kind: "site-create",
    label: t("sites.worktree.settingUp", { branch: snap.branch }),
  });
  try {
    const id = await begin();
    if (gen !== generation) return;
    jobId.value = id;
  } catch (e) {
    if (gen !== generation) return;
    refusal.value = (e as IpcError).code;
    await finish("failed", (e as IpcError).message);
    return;
  }
  await poll();
}

/** Create a worktree and follow its setup. */
function add(spec: WorktreeAddSpec): Promise<void> {
  const snap: WorktreeJobSnapshot = {
    kind: "add",
    parent: spec.site,
    branch: spec.branch ?? "",
    phases: ["Creating worktree", ...SETUP_PHASES],
  };
  return start(snap, async () => {
    const provision = await worktreeAdd({ ...spec, wait: false });
    if (!provision.job_id) throw new IpcError("no job in the reply to worktree_add");
    return provision.job_id;
  });
}

/** Set up the worktree at `path` as its unfinished setup asked for. */
function setUp(path: string, branch: string, parent?: string): Promise<void> {
  return start({ kind: "setup", parent, branch, path, phases: SETUP_PHASES }, () =>
    worktreeSetup(path),
  );
}

/** Ask the daemon to stop the job. When it can't be asked, the button works
 *  again. */
async function cancel(): Promise<void> {
  const id = jobId.value;
  if (!id || cancelRequested.value) return;
  cancelRequested.value = true;
  try {
    await jobCancel(id);
  } catch (e) {
    if (jobId.value !== id || !inFlight.value) return;
    cancelRequested.value = false;
    useToast().error(t("sites.worktree.cancelFailed"), (e as IpcError).message);
  }
}

/**
 * The app's one worktree job: add or set up a worktree, poll its progress and
 * log, cancel it. Like `useCreateSiteJob`, its state is module-level, so the
 * job outlives the dialog and the Sites view, and a finish nobody is watching
 * is toasted.
 *
 * `opts` registers the calling dialog as the job's viewer until it unmounts.
 */
export function useWorktreeJob(opts: WorktreeJobOptions) {
  viewer = opts;
  onUnmounted(() => {
    if (viewer === opts) viewer = null;
  });

  return {
    state,
    phase,
    log,
    error,
    refusal,
    cancelRequested,
    /** True from a start until the job ends, including before the daemon returns its id. */
    inFlight,
    startedAt,
    finishedAt,
    snapshot,
    add,
    setUp,
    cancel,
    reset,
  };
}

/** Test-only: forget any job so specs start from a clean slate. */
export function resetWorktreeJob(): void {
  clear();
  viewer = null;
}
