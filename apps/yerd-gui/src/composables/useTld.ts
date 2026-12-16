import { computed, type ComputedRef } from "vue";

import { useDaemon } from "@/composables/useDaemon";

/** The TLD Yerd serves until the daemon reports its configured one. */
export const DEFAULT_TLD = "test";

/**
 * The TLD the daemon serves sites on, without a leading dot. Read from the
 * shared status store, so every view shows the same value and follows a
 * change once the next status report arrives.
 */
export function useTld(): ComputedRef<string> {
  const { report } = useDaemon();
  return computed(() => report.value?.tld ?? DEFAULT_TLD);
}
