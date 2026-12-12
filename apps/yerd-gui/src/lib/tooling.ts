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
