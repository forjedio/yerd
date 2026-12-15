/**
 * Dynamic command-palette entries for the user's sites: per site an "Open
 * {domain}" and a "Secure/Unsecure {domain}" action, grouped by domain and
 * ordered by name descending. These carry no key chord and are appended after
 * the static commands, so they sit at the bottom of the palette.
 *
 * The list is fetched lazily when the palette opens (sites aren't in the daemon
 * report, only counts), and falls back to empty when the daemon is unreachable.
 *
 * The command list keys off the `tld` string rather than the whole report
 * object: the daemon poll replaces the report by identity every few seconds, so
 * depending on it directly would churn the list and reset the palette selection
 * while it is open.
 */
import { computed, watch, type Ref } from "vue";

import { useDaemon } from "@/composables/useDaemon";
import { useResource } from "@/composables/useResource";
import { useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import { IpcError, openInBrowser, setSecure, sitesAndParked } from "@/ipc/client";
import { siteUrl } from "@/lib/siteUrl";
import type { Site, SiteEntry } from "@/ipc/types";
import type { Command } from "./registry";

export interface SiteCommandHandlers {
  onOpen: (site: Site) => void;
  onToggleSecure: (site: Site) => void;
}

/** Pure: build the per-site palette commands. Sorted by name descending. Labels
 *  and groups by the site's primary domain (its customised address), falling back
 *  to the default `{name}.{tld}` apex. */
export function buildSiteCommands(
  sites: SiteEntry[],
  tld: string,
  handlers: SiteCommandHandlers,
): Command[] {
  const ordered = [...sites].sort((a, b) => b.name.localeCompare(a.name));
  return ordered.flatMap((s): Command[] => {
    const domain = s.primary_domain ?? `${s.name}.${tld}`;
    return [
      {
        id: `site-open:${s.name}`,
        titleKey: "palette.siteOpen",
        titleArgs: { domain },
        group: domain,
        scopes: ["main"],
        inPalette: true,
        run: () => handlers.onOpen(s),
      },
      {
        id: `site-secure:${s.name}`,
        titleKey: s.secure ? "palette.siteUnsecure" : "palette.siteSecure",
        titleArgs: { domain },
        group: domain,
        scopes: ["main"],
        inPalette: true,
        run: () => handlers.onToggleSecure(s),
      },
    ];
  });
}

/**
 * Live per-site palette commands. Backed by the shared `"sites"` resource (same
 * key + fetcher as the Sites view and Overview), so the palette renders from the
 * same data with no clear-then-load flash. `immediate:false` because the palette
 * is always mounted - it only revalidates when it opens. A toggle invalidates the
 * shared cache via `Promise.all([refresh(), reloadSites()])` so the Sites view and
 * Overview reflect the change too.
 */
export function useSiteCommands(paletteOpen: Ref<boolean>): Ref<Command[]> {
  const { report, refresh } = useDaemon();
  const toast = useToast();
  const { data, refresh: reloadSites } = useResource("sites", sitesAndParked, {
    immediate: false,
  });
  const sites = computed(() => data.value?.sites ?? []);

  watch(paletteOpen, (open) => {
    if (open) void reloadSites();
  });

  const handlers: SiteCommandHandlers = {
    onOpen: (s) => void openInBrowser(siteUrl(s, report.value)),
    onToggleSecure: async (s) => {
      try {
        await setSecure(s.name, !s.secure);
        toast.success(t("palette.siteUpdated", { name: s.name }));
        await Promise.all([refresh(), reloadSites({ force: true })]);
      } catch (e) {
        toast.error(t("palette.siteUpdateFailed"), (e as IpcError).message);
      }
    },
  };

  const tld = useTld();
  return computed(() => buildSiteCommands(sites.value, tld.value, handlers));
}
