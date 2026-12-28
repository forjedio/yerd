import { t } from "@/i18n";
import type { ToolComponent, ToolStatus } from "@/ipc/types";
import { joinWithAnd } from "@/lib/utils";

/**
 * Pure derivations for the Tooling screen. No I/O; the input is the daemon's
 * `list_tools` reply.
 */

/** Node has its own page (versions, defaults, updates), so Tooling never lists it. */
export const NODE_TOOL = "node";

/** The oldest version a copy on the user's PATH must have to count, keyed by wire id. */
const MIN_VERSIONS: Record<string, string> = {
  go: "1.27",
};

/** The short description shown for a tool, keyed by wire id; empty for unknown ids. */
export function toolDescription(id: string): string {
  switch (id) {
    case "composer":
      return t("tooling.descriptions.composer");
    case "pnpm":
      return t("tooling.descriptions.pnpm");
    case "laravel":
      return t("tooling.descriptions.laravel");
    case "bun":
      return t("tooling.descriptions.bun");
    case "wp-cli":
      return t("tooling.descriptions.wpCli");
    case "cloudflared":
      return t("tooling.descriptions.cloudflared");
    case "ngrok":
      return t("tooling.descriptions.ngrok");
    case "zrok":
      return t("tooling.descriptions.zrok");
    case "rustup":
      return t("tooling.descriptions.rustup");
    case "go":
      return t("tooling.descriptions.go");
    case "laravel-cli":
      return t("tooling.descriptions.laravelCli");
    case "adminer":
      return t("tooling.descriptions.adminer");
    default:
      return "";
  }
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
export function foundNote(tool: ToolStatus): string {
  const min = MIN_VERSIONS[tool.id];
  return t("tooling.foundNote", {
    name: tool.display_name,
    version: tool.external_version || t("tooling.versionUnknown"),
    path: tool.external_path ?? "",
    needs: min ? t("tooling.needsMin", { min }) : "",
    id: tool.id,
  });
}

/** The install button label for an available tool: "Install Go" when an unusable copy was found. */
export function installLabel(tool: ToolStatus): string {
  return foundButUnusable(tool) ? t("tooling.installName", { name: tool.display_name }) : t("common.install");
}

/** A Tooling section. Every tool falls into exactly one. */
export type ToolCategory = "php" | "javascript" | "languages" | "tunnels" | "general";

/** The Tooling sections, in the one fixed order the page renders them. */
export const TOOL_CATEGORIES: readonly ToolCategory[] = [
  "php",
  "javascript",
  "languages",
  "tunnels",
  "general",
];

/** Known tool ids in section member order; an id not listed lands in General Tooling. */
const CATEGORY_ORDER: readonly (readonly [string, ToolCategory])[] = [
  ["composer", "php"],
  ["laravel", "php"],
  ["laravel-cli", "php"],
  ["wp-cli", "php"],
  ["pnpm", "javascript"],
  ["bun", "javascript"],
  ["rustup", "languages"],
  ["go", "languages"],
  ["cloudflared", "tunnels"],
  ["ngrok", "tunnels"],
  ["zrok", "tunnels"],
  ["adminer", "general"],
];

const CATEGORY_OF: Record<string, ToolCategory> = Object.fromEntries(CATEGORY_ORDER);

const MEMBER_ORDER: Record<string, number> = Object.fromEntries(
  CATEGORY_ORDER.map(([id], i) => [id, i]),
);

/** The section a tool id belongs to; unknown or future ids fall back to General Tooling. */
export function categoryOf(id: string): ToolCategory {
  return CATEGORY_OF[id] ?? "general";
}

/** The heading of a Tooling section. */
export function categoryLabel(c: ToolCategory): string {
  switch (c) {
    case "php":
      return t("tooling.categories.php");
    case "javascript":
      return t("tooling.categories.javascript");
    case "languages":
      return t("tooling.categories.languages");
    case "tunnels":
      return t("tooling.categories.tunnels");
    case "general":
      return t("tooling.categories.general");
  }
}

/** A Tooling tab. */
export type ToolTab = "installed" | "updates" | "available" | "all";

const TOOL_TABS: readonly ToolTab[] = ["installed", "updates", "available", "all"];

/** Narrows a segmented-control value to a Tooling tab. */
export function isToolTab(v: string): v is ToolTab {
  return (TOOL_TABS as readonly string[]).includes(v);
}

/** Whether `tool` belongs on `tab`. */
export function inTab(tool: ToolStatus, tab: ToolTab): boolean {
  switch (tab) {
    case "installed":
      return tool.installed;
    case "updates":
      return tool.installed && !!tool.update_available;
    case "available":
      return !tool.installed;
    case "all":
      return true;
  }
}

/** The tools the page lists: everything but Node, in daemon order. */
export function listedTools(tools: ToolStatus[]): ToolStatus[] {
  return tools.filter((tool) => tool.id !== NODE_TOOL);
}

/** The number of tools on each tab. The text filter is ignored. */
export function tabCounts(tools: ToolStatus[]): Record<ToolTab, number> {
  const listed = listedTools(tools);
  const count = (tab: ToolTab) => listed.filter((tool) => inTab(tool, tab)).length;
  return {
    installed: count("installed"),
    updates: count("updates"),
    available: count("available"),
    all: count("all"),
  };
}

/** The name on a tile: rustup shows as "Rust", everything else its display name. */
export function tileName(tool: ToolStatus): string {
  return tool.id === SELF_MANAGED_TOOL ? "Rust" : tool.display_name;
}

/** Whether `tool` matches the filter text: a case-insensitive substring of its names. */
export function matchesFilter(tool: ToolStatus, query: string): boolean {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return (
    tool.display_name.toLowerCase().includes(q) || tileName(tool).toLowerCase().includes(q)
  );
}

/** One rendered Tooling section. */
export type ToolSection = { category: ToolCategory; tools: ToolStatus[] };

/**
 * The sections for `tab` and `query`, in `TOOL_CATEGORIES` order with members
 * in the known order (unknown ids last, in daemon order). Empty sections are
 * dropped, so there are at most five.
 */
export function toolSections(tools: ToolStatus[], tab: ToolTab, query: string): ToolSection[] {
  const shown = listedTools(tools).filter((tool) => inTab(tool, tab) && matchesFilter(tool, query));
  const rank = (id: string) => MEMBER_ORDER[id] ?? CATEGORY_ORDER.length;
  return TOOL_CATEGORIES.map((category) => ({
    category,
    tools: shown
      .filter((tool) => categoryOf(tool.id) === category)
      .map((tool, i) => ({ tool, i }))
      .sort((a, b) => rank(a.tool.id) - rank(b.tool.id) || a.i - b.i)
      .map(({ tool }) => tool),
  })).filter((section) => section.tools.length > 0);
}

/** Two-letter tile marks, so `laravel` ("La") and `laravel-cli` ("LC") stay apart. */
const MONOGRAMS: Record<string, string> = {
  composer: "Co",
  laravel: "La",
  "laravel-cli": "LC",
  "wp-cli": "WP",
  pnpm: "pn",
  bun: "Bu",
  rustup: "Rs",
  go: "Go",
  cloudflared: "cf",
  ngrok: "ng",
  zrok: "zr",
  adminer: "Ad",
};

/** The tile monogram: a fixed mark for known tools, else the first two letters of the name. */
export function monogram(tool: ToolStatus): string {
  return MONOGRAMS[tool.id] ?? tool.display_name.slice(0, 2);
}

/**
 * Why an installed tool's Update is (or is not) available: Composer missing,
 * a known newer version, a pinned or nightly default Rust toolchain (the daemon
 * reports no stable update for it), or up to date.
 * `blocked` is `needsComposer` for the tool.
 */
export function updateReason(tool: ToolStatus, blocked: boolean): string {
  if (blocked) return t("tooling.view.composerRequired");
  if (tool.update_available) return t("tooling.view.updateTo", { version: tool.update_available });
  if (pinnedDefault(tool)) return t("tooling.view.rustPinned");
  return t("tooling.view.upToDate");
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
 * True for rustup: Yerd offers no Uninstall, and its Update runs rustup's
 * stable-toolchain update rather than a download.
 */
export function isSelfManaged(t: ToolStatus): boolean {
  return t.id === SELF_MANAGED_TOOL;
}

/**
 * True when `t` is rustup and the daemon reports a default toolchain, which it
 * does only when that default isn't a stable channel, so
 * `rustup update stable` never moves it.
 */
export function pinnedDefault(t: ToolStatus): boolean {
  return t.id === SELF_MANAGED_TOOL && !!t.default_toolchain;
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
  return t("tooling.onPath", { list: commandList(bins) }, bins.length);
}

/**
 * The install success toast detail. rustup-init edits shell profiles rather
 * than linking into Yerd's PATH folder, so its commands need a new terminal. A
 * web tool (Adminer) says where to open it, or which site or proxy shadows its
 * domain and where to change it. Any other tool with no commands
 * (the Laravel CLI) is kept off PATH.
 */
export function installedNote(tool: ToolStatus): string {
  if (tool.id === "rustup") return t("tooling.rustupNote");
  if (tool.web_tool?.conflict) {
    return t("tooling.webToolConflictNote", {
      domain: tool.web_tool.domain,
      owner: tool.web_tool.conflict,
      name: tool.display_name,
    });
  }
  if (tool.web_tool) return t("tooling.webToolNote", { domain: tool.web_tool.domain });
  if (tool.binaries.length === 0) return t("tooling.offPath");
  return onPathNote(tool.binaries);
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
