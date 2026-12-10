/**
 * Recent Tinker snippets per site, kept in `localStorage` under
 * `yerd.tinker.<site>` as a JSON array, newest first. History is a view
 * convenience (the daemon keeps none), so a missing or malformed entry simply
 * reads as empty.
 */

/** How many snippets are kept per site. */
export const TINKER_HISTORY_LIMIT = 20;

function key(site: string): string {
  return `yerd.tinker.${site}`;
}

/** Add `code` to the front of `history`, dropping an earlier copy and trimming to the limit. */
export function withSnippet(history: readonly string[], code: string): string[] {
  const trimmed = code.trim();
  if (!trimmed) return [...history];
  return [code, ...history.filter((h) => h.trim() !== trimmed)].slice(0, TINKER_HISTORY_LIMIT);
}

/** The stored snippets for `site`, newest first. */
export function loadTinkerHistory(site: string): string[] {
  try {
    const raw = localStorage.getItem(key(site));
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter((v): v is string => typeof v === "string").slice(0, TINKER_HISTORY_LIMIT);
  } catch {
    return [];
  }
}

/**
 * Record `code` as the most recent snippet for `site`; returns the new history.
 * Saving is best-effort: if storage refuses it, the returned list still
 * applies for this session.
 */
export function rememberTinkerSnippet(site: string, code: string): string[] {
  const next = withSnippet(loadTinkerHistory(site), code);
  try {
    localStorage.setItem(key(site), JSON.stringify(next));
  } catch {
    return next;
  }
  return next;
}

/** The first line of a snippet, shortened for a history list. */
export function snippetLabel(code: string, max = 60): string {
  const first = code.trim().split("\n")[0] ?? "";
  const more = code.trim().includes("\n");
  if (first.length > max) return `${first.slice(0, max - 1)}…`;
  return more ? `${first} …` : first;
}
