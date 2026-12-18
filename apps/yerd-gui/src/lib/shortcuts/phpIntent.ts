/**
 * A one-shot request to open the PHP page on one version (the Overview's
 * Runtimes & services chevron). Set it to the version, then navigate to `/php`;
 * PhpView clears it once its list has loaded, selecting the version if it is
 * listed, and leaving `/php` clears it too, so an interrupted trip never fires
 * later.
 *
 * Module-level singleton, like `sitesSelectIntent`.
 */
import { ref } from "vue";

import type { PhpVersion } from "@/ipc/types";

export const phpSelectIntent = ref<PhpVersion | null>(null);
