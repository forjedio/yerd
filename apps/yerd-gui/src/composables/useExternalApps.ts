import { computed, ref, type ComputedRef } from "vue";

import { getExternalApps } from "@/ipc/client";
import type { AppOption, AppsView } from "@/ipc/types";

// Module-level singleton (mirrors usePlatform): host editor and terminal
// detection is a filesystem scan, so it runs once per app session and every
// view that offers a picker reads the same lists instead of re-probing.
const EMPTY: AppsView = { editors: [], terminals: [] };
const detected = ref<AppsView>(EMPTY);
let loadPromise: Promise<void> | null = null;

// Monotonic token identifying the newest detection. A request only publishes its
// result while its captured token is still current, so a slow initial load can't
// overwrite a rescan the user triggered after it (or write into reset state).
let generation = 0;

function countOf(apps: AppsView): number {
  return apps.editors.length + apps.terminals.length;
}

/** The newest detection, resolving to the count it leaves cached. A superseded
 *  scan chains onto this rather than reading `detected` directly: when the
 *  older scan is the one that resolves first, the cache still holds the
 *  pre-scan lists, and reporting that would be a count of neither scan. */
let newest: Promise<number> = Promise.resolve(0);

/**
 * Run one detection under a fresh generation token, publishing its result only
 * while it is still the newest, and resolving to the count that ends up cached
 * - the winner's, for a scan that lost the race.
 *
 * `resetApps` bumps the generation without starting a scan, so a superseded run
 * can still be `newest` itself; that case reads the cache (which the reset just
 * emptied) instead of awaiting itself forever. A newer run that fails is
 * likewise no reason to fail this one, so its rejection falls back the same way.
 */
function detect(rescan: boolean): Promise<number> {
  const mine = ++generation;
  const run: Promise<number> = getExternalApps(rescan).then((apps) => {
    if (mine === generation) {
      detected.value = apps;
      return countOf(apps);
    }
    return newest === run
      ? countOf(detected.value)
      : newest.catch(() => countOf(detected.value));
  });
  newest = run;
  return run;
}

/** Detect the host's editors and terminals once; safe to call from multiple
 *  components. A failed call clears the cache so a later call can retry,
 *  rather than leaving the lists permanently empty. */
export function loadApps(): Promise<void> {
  if (!loadPromise) {
    loadPromise = detect(false)
      .then(() => undefined)
      .catch(() => {
        loadPromise = null;
      });
  }
  return loadPromise;
}

/** Re-run host detection and replace the cached lists. Backs the Settings
 *  "Rescan" button, and refreshes the host-side launch-target cache with it.
 *  Returns how many editors and terminals are now cached, so the button can
 *  report the result back; a superseded scan reports the newer lists rather
 *  than its own, since that is what the user is looking at. */
export async function rescanApps(): Promise<number> {
  const count = await detect(true);
  loadPromise = Promise.resolve();
  return count;
}

/** Test-only: drop the singleton so each spec starts from a clean detection. */
export function resetApps(): void {
  generation += 1;
  detected.value = EMPTY;
  loadPromise = null;
}

export interface ExternalAppsInfo {
  /** Detected editors in host rank order, best first. */
  editors: ComputedRef<AppOption[]>;
  /** Detected terminals in host rank order. */
  terminals: ComputedRef<AppOption[]>;
}

export function useExternalApps(): ExternalAppsInfo {
  return {
    editors: computed(() => detected.value.editors),
    terminals: computed(() => detected.value.terminals),
  };
}
