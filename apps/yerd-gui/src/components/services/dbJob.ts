import type { JobState } from "@/ipc/types";

/** How a database job ended, with the `warning:` lines its log carried (prefix
 *  stripped), e.g. the daemon's partial-restore warning. */
export interface DbJobResult {
  state: JobState;
  warnings: string[];
}

const WARNING_PREFIX = "warning:";

/** The `warning:` lines among `lines`, without the prefix. */
export function jobWarnings(lines: string[]): string[] {
  return lines
    .filter((l) => l.startsWith(WARNING_PREFIX))
    .map((l) => l.slice(WARNING_PREFIX.length).trim());
}

/** `message` with each warning on its own line after it. */
export function withWarnings(message: string, warnings: string[]): string {
  return [message, ...warnings].join("\n");
}

/** The warnings as a toast detail, or `undefined` when there are none. */
export function warningDetail(warnings: string[]): string | undefined {
  return warnings.length ? warnings.join("\n") : undefined;
}
