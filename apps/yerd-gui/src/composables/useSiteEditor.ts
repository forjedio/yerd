import { computed, ref, watch } from "vue";

import { loadApps, useExternalApps } from "@/composables/useExternalApps";
import { t } from "@/i18n";
import { useToast } from "@/composables/useToast";
import {
  chooseAppBundle,
  getExternalAppPrefs,
  IpcError,
  openSiteInEditor as openSiteInEditorOnHost,
  setExternalApp,
} from "@/ipc/client";
import type { PrefView, SiteEntry } from "@/ipc/types";
import {
  CUSTOM,
  notifyOutcome,
  optionsFor,
  resolveEditorLabel,
  selectedValue,
  SYSTEM,
  UNSET,
} from "@/lib/externalAppChoice";

/**
 * The per-site editor choice the Sites inspector shows: the global preference,
 * this site's override, what the Editor button resolves to, the options of the
 * Editor submenu, and the actions to open the site and to change its override.
 * `site` returns the site in view, or `null` while nothing is shown; every change
 * of it drops the previous site's state before loading the next.
 */
export function useSiteEditor(site: () => SiteEntry | null) {
  const toast = useToast();
  const { editors } = useExternalApps();
  const globalEditor = ref<PrefView | null>(null);
  const siteOverride = ref<PrefView | null>(null);
  let editorPreferenceRequestId = 0;

  /** What this site's editor button resolves to right now: its own override,
   *  else the global preference, else the best-ranked detected editor, else the
   *  folder. The host makes the same walk when it opens the site. */
  const editorChoice = computed(() =>
    resolveEditorLabel(siteOverride.value, globalEditor.value, editors.value),
  );

  const editorLabel = computed(() => editorChoice.value.label);

  const editorTooltip = computed(() =>
    editorChoice.value.system
      ? t("sites.editor.openFolder")
      : t("sites.editor.openFolderIn", { editor: editorChoice.value.label }),
  );

  const ideOptions = computed(() =>
    optionsFor(
      "editor",
      siteOverride.value,
      editors.value,
      t("sites.editor.useDefault", {
        editor: resolveEditorLabel(null, globalEditor.value, editors.value).label,
      }),
    ),
  );

  const selectedIde = computed(() => selectedValue("editor", siteOverride.value));

  function isCurrent(requestId: number, siteName: string): boolean {
    return requestId === editorPreferenceRequestId && site()?.name === siteName;
  }

  /** Read the global preference and this site's override. The request id guards
   *  against a fast site switch resolving out of order and applying one site's
   *  override to another. */
  async function loadEditorPreferences(siteName: string): Promise<void> {
    const requestId = ++editorPreferenceRequestId;
    try {
      const prefs = await getExternalAppPrefs();
      if (requestId !== editorPreferenceRequestId) return;
      globalEditor.value = prefs.editor;
      siteOverride.value = prefs.site_editors[siteName.toLowerCase()] ?? null;
    } catch (error) {
      if (requestId !== editorPreferenceRequestId) return;
      globalEditor.value = null;
      siteOverride.value = null;
      toast.error(t("sites.editor.loadFailed"), (error as IpcError).message);
    }
  }

  /** The override a picked submenu value stands for, shown until the host
   *  reports back. */
  function optimistic(value: string): PrefView | null {
    if (value === UNSET) return null;
    if (value === SYSTEM) return { kind: "system", id: null, label: "", installed: true };
    const label = editors.value.find((app) => app.id === value)?.label ?? value;
    return { kind: "known", id: value, label, installed: true };
  }

  /** Store this site's override, showing it optimistically. The rollback on
   *  failure is guarded by the same request id (and the site now in view) as
   *  `loadEditorPreferences`: a write that rejects after the user has moved on
   *  must not stamp the old site's value onto the new one. */
  async function changeIde(target: SiteEntry, value: string): Promise<void> {
    if (value === CUSTOM) return;
    const requestId = editorPreferenceRequestId;
    const previous = siteOverride.value;
    siteOverride.value = optimistic(value);
    try {
      await setExternalApp("editor", target.name, value === UNSET ? null : value);
    } catch (error) {
      if (isCurrent(requestId, target.name)) siteOverride.value = previous;
      toast.error(t("sites.editor.changeFailed"), (error as IpcError).message);
    }
  }

  /** macOS: pick any `.app` bundle as this site's editor. */
  async function chooseBundle(target: SiteEntry): Promise<void> {
    const requestId = editorPreferenceRequestId;
    try {
      const picked = await chooseAppBundle("editor", target.name);
      if (picked && isCurrent(requestId, target.name)) siteOverride.value = picked;
    } catch (error) {
      toast.error(t("settings.externalApps.errors.choose"), (error as IpcError).message);
    }
  }

  /** Re-read the preferences of the site in view, after a change made
   *  elsewhere (the Linux app picker). */
  function reload(): void {
    const name = site()?.name;
    if (name) void loadEditorPreferences(name);
  }

  async function openEditor(target: SiteEntry): Promise<void> {
    await openSiteInEditor(target.name);
  }

  /** The request id is invalidated and the previous site's state cleared in the
   *  same tick, so the Editor button never shows the old site's editor for the
   *  new site while its preferences load. */
  watch(
    () => site()?.name,
    (name) => {
      editorPreferenceRequestId += 1;
      globalEditor.value = null;
      siteOverride.value = null;
      if (!name) return;
      void loadApps();
      void loadEditorPreferences(name);
    },
    { immediate: true },
  );

  return {
    globalEditor,
    siteOverride,
    editorChoice,
    editorLabel,
    editorTooltip,
    ideOptions,
    selectedIde,
    changeIde,
    chooseBundle,
    reload,
    openEditor,
  };
}

/**
 * Open `siteName` in its preferred editor without holding any state: used by
 * the inspector's Editor button, the list's ⌘E, the New site dialog's Done
 * screen and the tray panel. The host resolves the site override, the global
 * preference, the best detected editor and the system default; a stored editor
 * that is not installed is toasted. Resolves to whether it opened.
 */
export async function openSiteInEditor(siteName: string): Promise<boolean> {
  const toast = useToast();
  try {
    notifyOutcome(await openSiteInEditorOnHost(siteName), toast);
    return true;
  } catch (error) {
    toast.error(t("sites.editor.openFailed"), (error as IpcError).message);
    return false;
  }
}
