import { customRef, type Ref } from "vue";

/**
 * Expanded/collapsed state for a collapsible panel, remembered across visits
 * and app restarts. It is view cosmetics, so it lives in `localStorage` like
 * the theme preference in `lib/theme.ts` rather than in the daemon. One ref is
 * shared per key, so every mounted copy of a panel stays in sync. Storage
 * failures never throw: an unreadable or unrecognised value gives the default,
 * and a failed write keeps the in-memory value for this session.
 */

const states = new Map<string, Ref<boolean>>();

/** Map a stored value to a boolean: `"true"` and `"false"` as written, anything else to `fallback`. */
export function parseExpanded(raw: string | null, fallback: boolean): boolean {
  if (raw === "true") return true;
  if (raw === "false") return false;
  return fallback;
}

function read(key: string, fallback: boolean): boolean {
  try {
    return parseExpanded(localStorage.getItem(key), fallback);
  } catch {
    return fallback;
  }
}

function write(key: string, value: boolean): void {
  try {
    localStorage.setItem(key, String(value));
  } catch {
    return;
  }
}

/**
 * The shared ref holding a panel's expanded state, read from `key` on first use
 * and written to storage on every set. It writes from the ref's setter rather
 * than a `watch`, because a watcher would belong to the first component that
 * called this and stop when that component unmounts. Nothing is stored until
 * the first set, so an untouched panel keeps following `fallback`.
 */
export function useStoredExpanded(key: string, fallback: boolean): Ref<boolean> {
  const existing = states.get(key);
  if (existing) return existing;
  let value = read(key, fallback);
  const state = customRef<boolean>((track, trigger) => ({
    get() {
      track();
      return value;
    },
    set(next) {
      if (next === value) return;
      value = next;
      write(key, next);
      trigger();
    },
  }));
  states.set(key, state);
  return state;
}

/** Test-only: forget every shared ref so the next use reads storage again. */
export function resetStoredExpanded(): void {
  states.clear();
}
