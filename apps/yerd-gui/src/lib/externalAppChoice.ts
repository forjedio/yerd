import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import { openInTerminal } from "@/ipc/client";
import type { AppKind, AppOption, LaunchOutcome, PrefView } from "@/ipc/types";
import { toastOnError } from "@/lib/toastActions";

/** What an editor button resolves to, for its label and tooltip. The host
 *  makes the real decision when it launches; this mirrors it for display. */
export interface EditorLabel {
  system: boolean;
  label: string;
}

/** One entry of an editor or terminal selector. */
export interface AppSelectOption {
  value: string;
  label: string;
}

/** Selector value for "no stored choice": auto-detect for the global editor,
 *  the global choice for a site, the system default for the terminal. */
export const UNSET = "default";

/** Selector value for the system default. */
export const SYSTEM = "system";

/** Selector value for a stored custom app. Picking it again changes nothing. */
export const CUSTOM = "custom";

/** Button/tooltip wording, in the current language, for the system editor arm;
 *  also the name shown by the Sites inspector's `Use default (…)` editor entry
 *  when nothing is detected, and by the system entry in both editor pickers. */
export function systemLabel(): string {
  return t("ide.openFolder");
}

function storedLabel(pref: PrefView | null): EditorLabel | null {
  if (!pref) return null;
  if (pref.kind === "system") return { system: true, label: systemLabel() };
  return pref.installed ? { system: false, label: pref.label } : null;
}

/**
 * The editor label for the preference chain: per-site override, then the
 * global preference, then the best-ranked detected editor, then the system
 * default. A stored editor that is not installed falls through to the next
 * link, as it does when the host launches.
 */
export function resolveEditorLabel(
  override: PrefView | null,
  global: PrefView | null,
  detected: AppOption[],
): EditorLabel {
  const best = detected[0];
  return (
    storedLabel(override) ??
    storedLabel(global) ??
    (best ? { system: false, label: best.label } : { system: true, label: systemLabel() })
  );
}

/** The selector value a stored slot shows. A terminal has no separate system
 *  entry: its unset entry already is the system default. */
export function selectedValue(kind: AppKind, stored: PrefView | null): string {
  if (!stored) return UNSET;
  if (stored.kind === "system") return kind === "terminal" ? UNSET : SYSTEM;
  if (stored.kind === "custom") return CUSTOM;
  return stored.id ?? UNSET;
}

/**
 * The selector entries for `kind`: the unset entry (labelled `unsetLabel` for
 * editors), the detected apps, the stored choice when it is custom or no
 * longer installed, and for editors the system default. A stored choice that
 * is not installed stays selectable and visible, marked as such, so the user
 * sees why it is not used.
 */
export function optionsFor(
  kind: AppKind,
  stored: PrefView | null,
  detected: AppOption[],
  unsetLabel: string,
): AppSelectOption[] {
  const missing = stored && stored.kind !== "system" && !stored.installed ? stored : null;
  const apps = detected
    .filter((app) => !(missing && app.id === missing.id))
    .map((app) => ({ value: app.id, label: app.label }));
  const extra: AppSelectOption[] = [];
  if (missing) {
    extra.push({
      value: missing.id ?? CUSTOM,
      label: t("externalApps.notInstalled", { app: missing.label }),
    });
  } else if (stored?.kind === "custom") {
    extra.push({ value: CUSTOM, label: stored.label });
  } else if (stored?.kind === "known" && stored.id && !apps.some((app) => app.value === stored.id)) {
    extra.push({ value: stored.id, label: stored.label });
  }
  if (kind === "terminal") {
    return [{ value: UNSET, label: t("externalApps.systemTerminal") }, ...apps, ...extra];
  }
  return [{ value: UNSET, label: unsetLabel }, ...apps, ...extra, { value: SYSTEM, label: systemLabel() }];
}

/** Toast that a stored app was skipped as not installed and what opened. */
export function notifyOutcome(outcome: LaunchOutcome, toast = useToast()): void {
  if (!outcome.missing) return;
  toast.info(
    t("externalApps.fellBack", {
      missing: outcome.missing,
      app: outcome.app ?? t("externalApps.systemDefault"),
    }),
  );
}

/**
 * Open the preferred terminal at `path`, toasting `failure` over an error and
 * a fallback over a missing terminal. Resolves to the outcome, or null when
 * the open failed.
 */
export async function openTerminalAt(path: string, failure: string): Promise<LaunchOutcome | null> {
  const result: { outcome: LaunchOutcome | null } = { outcome: null };
  const ok = await toastOnError(failure, async () => {
    result.outcome = await openInTerminal(path);
  });
  if (!ok || !result.outcome) return null;
  notifyOutcome(result.outcome);
  return result.outcome;
}
