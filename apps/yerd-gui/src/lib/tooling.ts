import type { ToolComponent, ToolStatus } from "@/ipc/types";
import { joinWithAnd } from "@/lib/utils";

/**
 * Pure derivations for the Tooling screen. No I/O; the input is the daemon's
 * `list_tools` reply.
 */

/** Node has its own page (versions, defaults, updates), so Tooling never lists it. */
export const NODE_TOOL = "node";

const DESCRIPTIONS: Record<string, string> = {
  composer: "PHP dependency manager",
  pnpm: "Fast, disk-efficient JavaScript package manager. Needs Node to run scripts.",
  laravel: "Scaffolds new Laravel apps — used by New site",
  bun: "Fast JavaScript runtime and package manager",
  "wp-cli": "The wp command for managing WordPress sites",
  cloudflared: "Cloudflare Tunnel connector - used by Share",
  ngrok: "ngrok agent - public tunnels to your local sites",
  zrok: "zrok (zrok2) - open-source public tunnels to your local sites",
  rustup: "Rust toolchain installer - provides cargo and rustc in ~/.cargo",
  go: "The Go toolchain (go, gofmt). Laravel for Go needs Go 1.27 or newer.",
  "laravel-cli":
    "The official Laravel CLI, used by New site for Laravel Rust and Go. Not on your PATH: laravel stays the Laravel Installer.",
};

/** The oldest version a copy on the user's PATH must have to count, keyed by wire id. */
const MIN_VERSIONS: Record<string, string> = {
  go: "1.27",
};

/** The short description shown for a tool, keyed by wire id; empty for unknown ids. */
export function toolDescription(id: string): string {
  return DESCRIPTIONS[id] ?? "";
}

/**
 * True when the daemon found a copy of `t` on the user's PATH that does not
 * count (currently only a Go older than 1.27), so Yerd's copy is still needed.
 */
export function foundButUnusable(t: ToolStatus): boolean {
  return !t.installed && !t.external && !!t.external_path;
}

/**
 * The line shown for a found-but-unusable copy, e.g. "Go 1.26.1 installed at
 * /usr/local/go/bin/go, needs 1.27 or newer. Install Yerd's Go, which goes
 * ahead of it on your PATH, or run `yerd install tool go`."
 */
export function foundNote(t: ToolStatus): string {
  const version = t.external_version ? ` ${t.external_version}` : " (version unknown)";
  const min = MIN_VERSIONS[t.id];
  const needs = min ? `, needs ${min} or newer` : "";
  return (
    `${t.display_name}${version} installed at ${t.external_path ?? ""}${needs}. ` +
    `Install Yerd's ${t.display_name}, which goes ahead of it on your PATH, or run ` +
    `\`yerd install tool ${t.id}\`.`
  );
}

/** The install button label for an available tool: "Install Go" when an unusable copy was found. */
export function installLabel(t: ToolStatus): string {
  return foundButUnusable(t) ? `Install ${t.display_name}` : "Install";
}

/** Splits the tool list into installed and available, dropping Node and keeping daemon order. */
export function splitTools(tools: ToolStatus[]): {
  installed: ToolStatus[];
  available: ToolStatus[];
} {
  const listed = tools.filter((t) => t.id !== NODE_TOOL);
  return {
    installed: listed.filter((t) => t.installed),
    available: listed.filter((t) => !t.installed),
  };
}

/**
 * True when `t` is the Laravel installer or WP-CLI and Yerd's own Composer is
 * not installed. Managed-only: these installers are built with Yerd's Composer
 * (an external Composer can't build them), so `external` is ignored.
 */
export function needsComposer(t: ToolStatus, tools: ToolStatus[]): boolean {
  if (t.id !== "laravel" && t.id !== "wp-cli") return false;
  return !tools.some((c) => c.id === "composer" && c.installed);
}

/** rustup lives in ~/.cargo, so Yerd never uninstalls it and its Update runs rustup itself. */
const SELF_MANAGED_TOOL = "rustup";

/**
 * True for rustup: Yerd offers no Uninstall, and Update runs rustup's
 * stable-toolchain update, so it is always offered.
 */
export function isSelfManaged(t: ToolStatus): boolean {
  return t.id === SELF_MANAGED_TOOL;
}

/** The version an update moved to: the default `rustc` for rustup (not rustup's own), else the tool's. */
export function updatedVersion(t: ToolStatus): string | undefined {
  if (t.id === SELF_MANAGED_TOOL) {
    return t.components?.find((c) => c.name === "rustc")?.version ?? undefined;
  }
  return t.version ?? undefined;
}

/** A bundled command's chip text, e.g. "cargo 1.96.0", or "cargo -" without a version. */
export function componentLabel(c: ToolComponent): string {
  return `${c.name} ${c.version ?? "-"}`;
}

/** Joins command names for prose: `a`, `a and b`, `a, b and c`. */
export function commandList(bins: string[]): string {
  return joinWithAnd(bins);
}

/** The success toast detail, e.g. "bun and bunx are on your PATH". */
export function onPathNote(bins: string[]): string {
  return `${commandList(bins)} ${bins.length > 1 ? "are" : "is"} on your PATH`;
}

/**
 * The install success toast detail. rustup-init edits shell profiles rather
 * than linking into Yerd's PATH folder, so its commands need a new terminal. A
 * tool with no commands (the Laravel CLI) is kept off PATH.
 */
export function installedNote(t: ToolStatus): string {
  if (t.id === "rustup") return "Open a new terminal to use rustup, cargo and rustc";
  if (t.binaries.length === 0) return "Used by New site; not on your PATH";
  return onPathNote(t.binaries);
}

const ASCII_BAR = /\[[=>\-.#\s]*\]/g;

/**
 * A log line made readable for one-line status text (the sidebar operations
 * indicator and an installing card): ASCII progress bars such as Composer's
 * `3/5 [====>---]  60%` become `3/5 · 60%`, and list markers are dropped.
 * Returns null when nothing readable is left.
 */
export function statusText(line: string): string | null {
  const text = line
    .replace(ASCII_BAR, "·")
    .replace(/^\s*[-*]\s+/, "")
    .replace(/\s+/g, " ")
    .trim();
  return text && text !== "·" ? text : null;
}
