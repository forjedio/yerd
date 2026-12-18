import type { MigrationPreview, MigrationTool, ProjectConfig } from "@/ipc/types";

/** The tools' product names; never translated. */
const TOOL_LABELS: Record<MigrationTool, string> = {
  herd: "Herd",
  valet: "Valet",
  lerd: "Lerd",
  flock: "Flock",
  envkit: "EnvKit",
};

/** The tools a bulk import can read, in display order. */
export const BULK_TOOLS: readonly MigrationTool[] = ["herd", "valet", "lerd", "flock"];

export function toolLabel(tool: MigrationTool): string {
  return TOOL_LABELS[tool];
}

/** The tools' product names, comma-separated. */
export function toolsLabel(tools: readonly MigrationTool[]): string {
  return tools.map(toolLabel).join(", ");
}

/**
 * The top-level `name` an imported `.yerd.toml` declares, or null when it has
 * none. Only the lines before the first table header count, so a process's
 * `name` is never read as the site's.
 */
export function declaredName(contents: string | null): string | null {
  const topLevel = contents?.split(/^\s*\[/m)[0];
  const match = topLevel?.match(/^name\s*=\s*"([^"]+)"\s*$/m);
  return match?.[1] ?? null;
}

/** A preview as the `.yerd.toml` draft the process-trust dialog asks about. */
export function asProjectConfig(preview: MigrationPreview): ProjectConfig {
  return {
    file: preview.file,
    exists: false,
    site: preview.site,
    name: declaredName(preview.contents),
    contents: preview.contents ?? "",
    processes: preview.processes,
    processes_digest: preview.processes_digest,
    processes_trusted: preview.processes_trusted,
  };
}

/** What the Sites view applies for an accepted import. */
export interface MigrationChoice {
  contents: string;
  preview: MigrationPreview;
}
