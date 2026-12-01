import type { Tone } from "@/components/StatusPill.vue";
import type {
  ProcessKind,
  ProcessMode,
  ProcessRunState,
  Readiness,
  SiteProcessPhase,
  SiteProcessSpec,
  StopSignal,
} from "@/ipc/types";

/** How the site inspector labels and colours a site's warm-up phase. */
export const PHASE_DISPLAY: Record<SiteProcessPhase, { label: string; tone: Tone }> = {
  cold: { label: "Stopped", tone: "muted" },
  warming_up: { label: "Starting", tone: "warn" },
  ready: { label: "Running", tone: "ok" },
  failed: { label: "Failed", tone: "bad" },
  stopping: { label: "Stopping", tone: "warn" },
};

/** How a process row labels and colours its run state. */
export const STATE_DISPLAY: Record<ProcessRunState, { label: string; tone: Tone }> = {
  stopped: { label: "Stopped", tone: "muted" },
  starting: { label: "Starting", tone: "warn" },
  running: { label: "Running", tone: "ok" },
  exited: { label: "Exited", tone: "muted" },
  failed: { label: "Failed", tone: "bad" },
  stopping: { label: "Stopping", tone: "warn" },
};

export const KIND_LABELS: Record<ProcessKind, string> = { daemon: "Daemon", run: "Run once" };

export const MODE_LABELS: Record<ProcessMode, string> = {
  on_request: "On request",
  always: "Always",
  manual: "Manual",
};

export const SIGNAL_LABELS: Record<StopSignal, string> = {
  term: "SIGTERM",
  int: "SIGINT",
  quit: "SIGQUIT",
};

/** Whether a process in `state` is live, so its row offers Stop rather than Start. */
export function isLive(state: ProcessRunState): boolean {
  return state === "running" || state === "starting" || state === "stopping";
}

/** The readiness picker's choices; `default` means no explicit check. */
export type ReadinessKind = "default" | "tcp" | "file" | "delay";

/** Split a readiness check into the dialog's kind picker and value field. */
export function readinessParts(readiness: Readiness | undefined): { kind: ReadinessKind; value: string } {
  if (!readiness) return { kind: "default", value: "" };
  if ("tcp" in readiness) return { kind: "tcp", value: String(readiness.tcp) };
  if ("file" in readiness) return { kind: "file", value: readiness.file };
  return { kind: "delay", value: String(readiness.delay) };
}

/** A whole number from `text` within `[min, max]`, or null. */
export function wholeNumber(text: string, min = 1, max = 4294967295): number | null {
  const t = text.trim();
  if (!/^\d+$/.test(t)) return null;
  const n = Number(t);
  return n >= min && n <= max ? n : null;
}

/** Build a readiness check from the dialog's fields, or `undefined` for the
 *  default; null when the value does not fit the kind. */
export function readinessFrom(kind: ReadinessKind, value: string): Readiness | undefined | null {
  switch (kind) {
    case "default":
      return undefined;
    case "tcp": {
      const port = wholeNumber(value, 1, 65535);
      return port === null ? null : { tcp: port };
    }
    case "file":
      return value.trim() === "" ? null : { file: value.trim() };
    case "delay": {
      const secs = wholeNumber(value);
      return secs === null ? null : { delay: secs };
    }
  }
}

/** A short description of a readiness check for a process row. */
export function readinessLabel(readiness: Readiness | undefined): string | null {
  if (!readiness) return null;
  if ("tcp" in readiness) return `port ${readiness.tcp}`;
  if ("file" in readiness) return `file ${readiness.file}`;
  return `after ${readiness.delay}s`;
}

/** A common process the add dialog offers as a starting point. */
export interface ProcessPreset {
  id: string;
  label: string;
  spec: SiteProcessSpec;
}

/**
 * Starting points for the add dialog. Picking one fills the form, and every
 * field stays editable. Vite waits for `public/hot`, which Laravel's Vite
 * plugin writes once the dev server is listening.
 *
 * Horizon and `queue:work` treat SIGTERM as "finish the current job, then
 * exit", and Horizon waits up to its longest supervisor `timeout` for that.
 * Both default to 60 seconds, so their stop grace covers it with some margin
 * rather than killing a job part way through. An idle worker still exits at
 * once.
 */
function preset(id: string, label: string, command: string, extra: Partial<SiteProcessSpec> = {}): ProcessPreset {
  return {
    id,
    label,
    spec: { name: id, command, kind: "daemon", mode: "on_request", stop_signal: "term", ...extra },
  };
}

/** Stop grace for queue workers: Laravel's 60-second default job timeout plus margin. */
export const QUEUE_STOP_GRACE_SECS = 70;

export const PROCESS_PRESETS: readonly ProcessPreset[] = [
  preset("vite", "Vite", "npm run dev", { readiness: { file: "public/hot" } }),
  preset("horizon", "Horizon", "php artisan horizon", { stop_grace_secs: QUEUE_STOP_GRACE_SECS }),
  preset("queue", "Queue worker", "php artisan queue:work", { stop_grace_secs: QUEUE_STOP_GRACE_SECS }),
  preset("schedule", "Scheduler", "php artisan schedule:work"),
  preset("reverb", "Reverb", "php artisan reverb:start"),
  preset("migrate", "Migrations", "php artisan migrate --force", { kind: "run" }),
];
