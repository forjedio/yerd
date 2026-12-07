import type { Tone } from "@/components/StatusPill.vue";
import { t } from "@/i18n";
import type {
  ProcessKind,
  ProcessMode,
  ProcessRunState,
  Readiness,
  SiteProcessPhase,
  SiteProcessSpec,
  StopSignal,
} from "@/ipc/types";

/** A run state's label in the current language. */
function stateLabel(state: ProcessRunState): string {
  switch (state) {
    case "stopped":
      return t("sites.processes.state.stopped");
    case "starting":
      return t("sites.processes.state.starting");
    case "running":
      return t("sites.processes.state.running");
    case "exited":
      return t("sites.processes.state.exited");
    case "failed":
      return t("sites.processes.state.failed");
    case "stopping":
      return t("sites.processes.state.stopping");
  }
}

const PHASE_STATE: Record<SiteProcessPhase, ProcessRunState> = {
  cold: "stopped",
  warming_up: "starting",
  ready: "running",
  failed: "failed",
  stopping: "stopping",
};

const STATE_TONE: Record<ProcessRunState, Tone> = {
  stopped: "muted",
  starting: "warn",
  running: "ok",
  exited: "muted",
  failed: "bad",
  stopping: "warn",
};

/** How the site inspector labels and colours a site's warm-up phase. */
export function phaseDisplay(phase: SiteProcessPhase): { label: string; tone: Tone } {
  return stateDisplay(PHASE_STATE[phase]);
}

/** How a process row labels and colours its run state. */
export function stateDisplay(state: ProcessRunState): { label: string; tone: Tone } {
  return { label: stateLabel(state), tone: STATE_TONE[state] };
}

/** A process kind's label in the current language. */
export function kindLabel(kind: ProcessKind): string {
  return kind === "run" ? t("sites.processes.kind.run") : t("sites.processes.kind.daemon");
}

/** A start mode's label in the current language. */
export function modeLabel(mode: ProcessMode): string {
  switch (mode) {
    case "on_request":
      return t("sites.processes.mode.onRequest");
    case "always":
      return t("sites.processes.mode.always");
    case "manual":
      return t("sites.processes.mode.manual");
  }
}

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
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const n = Number(trimmed);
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
  if ("tcp" in readiness) return t("sites.processes.readiness.port", { port: readiness.tcp });
  if ("file" in readiness) return t("sites.processes.readiness.file", { file: readiness.file });
  return t("sites.processes.readiness.after", { secs: readiness.delay });
}

/** A common process the add dialog offers as a starting point. */
export interface ProcessPreset {
  id: string;
  /** A product name shown verbatim, or a function giving the translated label. */
  label: string | (() => string);
  spec: SiteProcessSpec;
}

/** A preset's display label in the current language. */
export function presetLabel(preset: ProcessPreset): string {
  return typeof preset.label === "function" ? preset.label() : preset.label;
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
function preset(id: string, label: ProcessPreset["label"], command: string, extra: Partial<SiteProcessSpec> = {}): ProcessPreset {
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
  preset("queue", () => t("sites.processes.presets.queue"), "php artisan queue:work", { stop_grace_secs: QUEUE_STOP_GRACE_SECS }),
  preset("schedule", () => t("sites.processes.presets.scheduler"), "php artisan schedule:work"),
  preset("reverb", "Reverb", "php artisan reverb:start"),
  preset("migrate", () => t("sites.processes.presets.migrations"), "php artisan migrate --force", { kind: "run" }),
];
