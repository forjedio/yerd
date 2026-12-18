/**
 * Installs the single window-level keydown dispatcher for a given window scope
 * and wires the registry's injected context to the real app singletons (router,
 * theme, daemon IPC, Tauri window). Returns the palette/cheat-sheet open refs so
 * the app shell can render those overlays.
 *
 * The listener runs in the capture phase so it sees the chord before the
 * webview's own handling; on a registry match it prevents default (e.g. stops a
 * ⌘R page reload) and runs the command.
 */
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onMounted, onUnmounted, ref, watch, type Ref } from "vue";
import { useRouter } from "vue-router";

import { useDaemon } from "@/composables/useDaemon";
import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import { isEditable } from "@/lib/desktop";
import { setTheme } from "@/lib/theme";
import { IpcError, restartDaemon, showDumpsWindow, showMailsWindow } from "@/ipc/client";

import { matchChord } from "./chord";
import { isMac } from "./platform";
import {
  buildCommands,
  commandsForScope,
  type Command,
  type ShortcutCtx,
  type WindowScope,
} from "./registry";
import { phpSelectIntent } from "./phpIntent";
import { servicesSelectIntent } from "./servicesIntent";
import { sitesIntent, sitesSelectIntent } from "./sitesIntent";
import { getViewActions } from "./useViewActions";

export interface UseShortcuts {
  paletteOpen: Ref<boolean>;
  cheatSheetOpen: Ref<boolean>;
  /** Commands active in this window, for the palette and cheat-sheet. */
  commands: Command[];
  /** Execute a command against the wired context. */
  run: (cmd: Command) => void;
  /** Open the command palette (closing the cheat-sheet), as the ⌘K chord does. */
  openPalette: () => void;
}

export function useShortcuts(scope: WindowScope): UseShortcuts {
  const router = useRouter();
  const toast = useToast();
  const { unreachable } = useDaemon();
  const paletteOpen = ref(false);
  const cheatSheetOpen = ref(false);

  const ctx: ShortcutCtx = {
    push: (path) => void router.push(path),
    openPalette: () => {
      cheatSheetOpen.value = false;
      paletteOpen.value = true;
    },
    toggleCheatSheet: () => {
      paletteOpen.value = false;
      cheatSheetOpen.value = !cheatSheetOpen.value;
    },
    toggleTheme: () => {
      const dark = document.documentElement.classList.contains("dark");
      setTheme(dark ? "light" : "dark");
    },
    restartDaemon: async () => {
      try {
        await restartDaemon();
        toast.success(t("shortcuts.toasts.daemonRestarted"));
      } catch (e) {
        toast.error(t("shortcuts.toasts.restartFailed"), (e as IpcError).message);
      }
    },
    closeWindow: () => void getCurrentWindow().close(),
    openLinkSite: () => {
      if (!unreachable.value) sitesIntent.value = "link";
      void router.push("/sites");
    },
    parkFolder: () => {
      if (!unreachable.value) sitesIntent.value = "park";
      void router.push("/sites");
    },
    openMailWindow: async () => {
      try {
        await showMailsWindow();
      } catch (e) {
        toast.error(t("shortcuts.toasts.openMailFailed"), (e as IpcError).message);
      }
    },
    openDumpsWindow: async () => {
      try {
        await showDumpsWindow();
      } catch (e) {
        toast.error(t("shortcuts.toasts.openDumpsFailed"), (e as IpcError).message);
      }
    },
    view: getViewActions,
  };

  watch(
    () => router.currentRoute.value.fullPath,
    () => {
      paletteOpen.value = false;
      cheatSheetOpen.value = false;
      if (router.currentRoute.value.path !== "/sites") {
        sitesIntent.value = null;
        sitesSelectIntent.value = null;
      }
      if (router.currentRoute.value.path !== "/php") phpSelectIntent.value = null;
      if (router.currentRoute.value.path !== "/services") servicesSelectIntent.value = null;
    },
  );

  const mac = isMac();
  const commands = commandsForScope(buildCommands(), scope, mac);

  function onKey(e: KeyboardEvent): void {
    if (paletteOpen.value) return;
    const editable = isEditable(e.target);
    for (const cmd of commands) {
      if (!cmd.chord) continue;
      if (editable && !cmd.chord.mod && !cmd.chord.ctrl) continue;
      if (!matchChord(e, cmd.chord, mac)) continue;
      e.preventDefault();
      e.stopPropagation();
      cmd.run(ctx);
      return;
    }
  }

  onMounted(() => globalThis.addEventListener("keydown", onKey, { capture: true }));
  onUnmounted(() =>
    globalThis.removeEventListener("keydown", onKey, { capture: true }),
  );

  return {
    paletteOpen,
    cheatSheetOpen,
    commands,
    run: (cmd: Command) => cmd.run(ctx),
    openPalette: ctx.openPalette,
  };
}
