import type { Ref } from "vue";

import { IpcError, restartDaemon } from "@/ipc/client";
import type { StatusReport } from "@/ipc/types";

/** The daemon store's pieces a restart waits on (see `useDaemon`). */
export interface DaemonHandle {
  report: Ref<StatusReport | null>;
  connected: Readonly<Ref<boolean | null>>;
  refresh: () => Promise<void>;
  setRestarting: (on: boolean) => void;
}

/** The outcome of {@link restartAndAwait}. */
export type RestartResult = { ok: true } | { ok: false; message: string | null };

const POLL_MS = 500;
const CEILING_MS = 20_000;

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/**
 * Restart the daemon and wait until the new process answers. The shared
 * status poller runs every 4 s, so a fast re-exec can finish inside one gap and
 * `connected` reads true at both ends: completion is keyed on a change in the
 * per-process `boot_id` instead (the re-exec keeps the pid, and `uptime_secs`
 * has one-second granularity), with `uptime_secs` only for an older daemon
 * that omits it. A dropped connection from the restart itself is expected; any
 * other refusal is returned with its message. `message: null` means the
 * daemon did not come back within the ceiling. The store is marked as
 * restarting for the whole wait, so the socket gap doesn't swap the current
 * view for the daemon-down screen.
 */
export async function restartAndAwait(daemon: DaemonHandle): Promise<RestartResult> {
  daemon.setRestarting(true);
  try {
    return await awaitRestart(daemon);
  } finally {
    daemon.setRestarting(false);
  }
}

async function awaitRestart(daemon: DaemonHandle): Promise<RestartResult> {
  const { report, connected, refresh } = daemon;
  const baselineBootId = report.value?.boot_id ?? null;
  const baselineUptime = report.value?.uptime_secs ?? Number.MAX_SAFE_INTEGER;

  try {
    await restartDaemon();
  } catch (e) {
    const err = e as IpcError;
    if (!err.unreachable) return { ok: false, message: err.message };
  }

  let elapsed = 0;
  while (elapsed < CEILING_MS) {
    await sleep(POLL_MS);
    elapsed += POLL_MS;
    await refresh();
    if (connected.value !== true || !report.value) continue;
    const restarted =
      baselineBootId !== null
        ? report.value.boot_id != null && report.value.boot_id !== baselineBootId
        : report.value.uptime_secs < baselineUptime;
    if (restarted) return { ok: true };
  }
  return { ok: false, message: null };
}
