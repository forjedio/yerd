/**
 * A one-shot request to open a Services-page dialog from elsewhere (the
 * Overview's "Add service"). Set it, then navigate to `/services`; ServicesView
 * consumes and clears it on mount (or while already mounted).
 */
import { ref } from "vue";

export type ServicesIntent = "add";

export const servicesIntent = ref<ServicesIntent | null>(null);

/**
 * A one-shot request to open the Services page on one service (the Overview's
 * Runtimes & services chevron). Set it to the service id, then navigate to
 * `/services`; ServicesView clears it once its list has loaded, selecting the
 * service if it is listed, and leaving `/services` clears it too.
 */
export const servicesSelectIntent = ref<string | null>(null);
