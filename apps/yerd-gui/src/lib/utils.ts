import { type ClassValue, clsx } from "clsx";
import { twMerge } from "tailwind-merge";

import { currentLanguage, t } from "@/i18n";
import type { PoolRunState, ServiceRunState } from "@/ipc/types";

/** shadcn-vue's `cn`: merge conditional class lists, de-duping Tailwind utils. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}

/** Joins names for prose in the current language: `a`, `a and b`, `a, b and c`. */
export function joinWithAnd(names: readonly string[]): string {
  if (names.length <= 1) return names[0] ?? "";
  const separator = currentLanguage() === "zh" ? "、" : ", ";
  return t("common.joinAnd", { head: names.slice(0, -1).join(separator), last: names[names.length - 1] });
}

/** The colour family of a tinted chip or tag, mapped to theme tokens by {@link CHIP_TONE}. */
export type ChipTone = "neutral" | "brand" | "success" | "warning" | "danger";

/** Tailwind background and text classes per chip tone. */
export const CHIP_TONE: Record<ChipTone, string> = {
  neutral: "bg-muted text-muted-foreground",
  brand: "bg-brand/15 text-brand",
  success: "bg-success/15 text-success",
  warning: "bg-warning/15 text-warning",
  danger: "bg-destructive/15 text-destructive",
};

/** The status dot's colour for an FPM pool or a service: green running, red
 *  failed, faint otherwise (stopped or not yet reported). */
export function runStateDotClass(state: PoolRunState | ServiceRunState | null | undefined): string {
  if (state === "running") return "bg-success";
  if (state === "failed") return "bg-destructive";
  return "bg-faint";
}

/**
 * Human label for an FPM pool's run state. PHP-FPM is started **on demand** when
 * a site first uses a version, so an installed-but-not-serving version is
 * `stopped` on the wire - which reads as alarming. Show it as "idle" instead;
 * reserve "failed" (red) for a pool that actually crashed. A version not yet in
 * the status report (e.g. just installed, before the next poll) is also "idle"
 * rather than a transient "not started".
 */
export function poolStateLabel(state: PoolRunState | null | undefined): string {
  switch (state) {
    case "running":
      return t("php.poolState.running");
    case "failed":
      return t("php.poolState.failed");
    default:
      return t("php.poolState.idle");
  }
}

/** Humanise a duration given in whole seconds (e.g. `90061` -> `1d 1h 1m`). */
export function humaniseUptime(secs: number): string {
  if (!Number.isFinite(secs) || secs < 0) return "-";
  const d = Math.floor(secs / 86_400);
  const h = Math.floor((secs % 86_400) / 3_600);
  const m = Math.floor((secs % 3_600) / 60);
  const s = secs % 60;
  const parts: string[] = [];
  if (d) parts.push(`${d}d`);
  if (h) parts.push(`${h}h`);
  if (m) parts.push(`${m}m`);
  if (!d && !h) parts.push(`${s}s`);
  return parts.join(" ");
}

/** Render a past Unix-epoch (seconds) as a coarse, single-unit "… ago" string
 *  in the current language (e.g. "5 minutes ago", "2 hours ago", "3 days ago").
 *  Each unit is floored so age isn't overstated (59m31s stays minutes), and
 *  anything under 45 seconds is "just now". */
export function humaniseAgo(epochSecs: number, nowSecs: number = Date.now() / 1000): string {
  const diff = Math.floor(nowSecs - epochSecs);
  if (!Number.isFinite(diff) || diff < 45) return t("time.justNow");
  const mins = Math.max(1, Math.floor(diff / 60));
  if (mins < 60) return t("time.minutesAgo", { count: mins }, mins);
  const hours = Math.floor(diff / 3_600);
  if (hours < 24) return t("time.hoursAgo", { count: hours }, hours);
  const days = Math.floor(diff / 86_400);
  return t("time.daysAgo", { count: days }, days);
}

/** Render bytes as a short human string (e.g. `1536` -> `1.5 MB` base-2). */
export function humaniseBytes(bytes: number | null | undefined): string {
  if (bytes == null || !Number.isFinite(bytes)) return "-";
  const units = ["B", "KB", "MB", "GB"];
  let v = bytes;
  let u = 0;
  while (v >= 1024 && u < units.length - 1) {
    v /= 1024;
    u += 1;
  }
  return `${u === 0 ? v : v.toFixed(1)} ${units[u]}`;
}

/**
 * Render the daemon's `load_avg` (each value is load × 100, i.e. hundredths -
 * see yerd-ipc status.rs) back to the conventional `x.xx` triple.
 */
export function formatLoadAvg(load: [number, number, number] | null): string {
  if (!load) return "-";
  return load.map((h) => (h / 100).toFixed(2)).join("  ");
}
