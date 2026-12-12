/**
 * The command catalog: the single source of truth for the keyboard dispatcher,
 * the command palette, and the cheat-sheet. Commands reference only the injected
 * `ShortcutCtx`, never app singletons directly, so the registry stays free of
 * Tauri/IPC imports and is unit-testable with a fake context.
 *
 * `scopes` lists the windows a command is active in ("main" is the app shell;
 * "dumps"/"mails" are the standalone viewer windows). `linuxOnly` commands are
 * skipped on macOS, where the native app menu already owns them (e.g. Close).
 *
 * There is intentionally no Quit chord: closing the window hides it to the tray
 * (the daemon keeps running), so a JS Quit would only duplicate Close. macOS
 * keeps a real Cmd+Q via its native menu.
 */
import type { InjectionKey } from "vue";

import { t } from "@/i18n";

import type { Chord } from "./chord";
import type { ViewActions } from "./useViewActions";

export type WindowScope = "main" | "dumps" | "mails";

/** Opens the main window's command palette; provided by the app shell, injected by the toolbar. */
export const OPEN_PALETTE_KEY: InjectionKey<() => void> = Symbol("openPalette");

const ALL: WindowScope[] = ["main", "dumps", "mails"];

/** Everything a command needs to act, injected by the dispatcher. */
export interface ShortcutCtx {
  /** Navigate the main window's router. */
  push: (path: string) => void;
  openPalette: () => void;
  toggleCheatSheet: () => void;
  toggleTheme: () => void;
  restartDaemon: () => void;
  closeWindow: () => void;
  /** Open the standalone Mail viewer window. */
  openMailWindow: () => void;
  /** Open the standalone Dumps viewer window. */
  openDumpsWindow: () => void;
  /** Go to the Sites page and open the Link-site dialog. */
  openLinkSite: () => void;
  /** Go to the Sites page and open the Park-folder picker. */
  parkFolder: () => void;
  /** Live contextual handlers for the active view. */
  view: () => ViewActions;
}

export interface Command {
  id: string;
  /** Catalog key of the title, translated at render time by {@link commandTitle}. */
  titleKey?: string;
  /** Title params; each value is itself a catalog key, translated with the title. */
  titleParams?: Record<string, string>;
  /** Title params passed through verbatim, e.g. a site's domain. */
  titleArgs?: Record<string, string>;
  /** A literal title, for entries that have no catalog key. */
  title?: string;
  /** Stable group id; known ids render through {@link groupLabel}, others (site domains) verbatim. */
  group: string;
  /** The key chord, when bound. Some palette entries have none, e.g. the dynamic per-site commands. */
  chord?: Chord;
  scopes: WindowScope[];
  /** Skipped on macOS (the native menu provides it there). */
  linuxOnly?: boolean;
  /** Listed in the command palette (navigation + global actions). */
  inPalette?: boolean;
  run: (ctx: ShortcutCtx) => void;
}

/** Main-window palette navigation targets (not in sidebar order). Nine bind
 *  ⌘1…⌘9 via an explicit `digit`; Node, Proxies, Share and LAN have no digit (the
 *  digit slots are full), so they are reachable from the command palette only. */
export const VIEW_TARGETS: { path: string; titleKey: string; digit?: number }[] = [
  { path: "/overview", titleKey: "nav.overview", digit: 1 },
  { path: "/php", titleKey: "nav.php", digit: 2 },
  { path: "/node", titleKey: "nav.node" },
  { path: "/sites", titleKey: "nav.sites", digit: 3 },
  { path: "/tooling", titleKey: "nav.tooling", digit: 4 },
  { path: "/services", titleKey: "nav.services", digit: 5 },
  { path: "/proxies", titleKey: "nav.proxies" },
  { path: "/mail", titleKey: "nav.mail", digit: 6 },
  { path: "/insights", titleKey: "nav.insights", digit: 7 },
  { path: "/integrations", titleKey: "nav.share" },
  { path: "/lan", titleKey: "nav.lan" },
  { path: "/general", titleKey: "nav.settings", digit: 8 },
  { path: "/doctor", titleKey: "nav.doctor", digit: 9 },
];

const GROUP_KEYS: Record<string, string> = {
  "Go to": "shortcuts.groups.goTo",
  General: "shortcuts.groups.general",
  Actions: "shortcuts.groups.actions",
  Sites: "shortcuts.groups.sites",
  View: "shortcuts.groups.view",
  Window: "shortcuts.groups.window",
};

/** The display title of a command or native shortcut in the current language. */
export function commandTitle(
  cmd: Pick<Command, "title" | "titleKey" | "titleParams" | "titleArgs">,
): string {
  if (!cmd.titleKey) return cmd.title ?? "";
  const params = Object.fromEntries(
    Object.entries(cmd.titleParams ?? {}).map(([name, key]) => [name, t(key)]),
  );
  return t(cmd.titleKey, { ...params, ...cmd.titleArgs });
}

/** The display label of a command group id; unknown ids (site domains) are shown as-is. */
export function groupLabel(group: string): string {
  const key = GROUP_KEYS[group];
  return key ? t(key) : group;
}

/** Build the full command catalog. Pure: no side effects until a `run` fires. */
export function buildCommands(): Command[] {
  const nav: Command[] = VIEW_TARGETS.map((v) => ({
    id: `nav:${v.path}`,
    titleKey: "shortcuts.commands.goTo",
    titleParams: { page: v.titleKey },
    group: "Go to",
    ...(v.digit ? { chord: { mod: true, code: `Digit${v.digit}` } } : {}),
    scopes: ["main"],
    inPalette: true,
    run: (ctx) => ctx.push(v.path),
  }));

  const rest: Command[] = [
    {
      id: "palette",
      titleKey: "shortcuts.commands.palette",
      group: "General",
      chord: { mod: true, key: "k" },
      scopes: ["main"],
      run: (ctx) => ctx.openPalette(),
    },
    {
      id: "cheatsheet",
      titleKey: "shortcuts.commands.cheatsheet",
      group: "General",
      chord: { mod: true, key: "/" },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.toggleCheatSheet(),
    },
    {
      id: "settings",
      titleKey: "shortcuts.commands.settings",
      group: "General",
      chord: { mod: true, key: "," },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.push("/general"),
    },
    {
      id: "restart-daemon",
      titleKey: "shortcuts.commands.restartDaemon",
      group: "Actions",
      chord: { mod: true, shift: true, key: "r" },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.restartDaemon(),
    },
    {
      id: "toggle-theme",
      titleKey: "shortcuts.commands.toggleTheme",
      group: "Actions",
      chord: { mod: true, shift: true, key: "l" },
      scopes: ALL,
      inPalette: true,
      run: (ctx) => ctx.toggleTheme(),
    },
    {
      id: "open-mail",
      titleKey: "shortcuts.commands.openMail",
      group: "Actions",
      chord: { mod: true, shift: true, key: "m" },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.openMailWindow(),
    },
    {
      id: "open-dumps",
      titleKey: "shortcuts.commands.openDumps",
      group: "Actions",
      chord: { mod: true, shift: true, key: "d" },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.openDumpsWindow(),
    },
    {
      id: "link-site",
      titleKey: "shortcuts.commands.linkSite",
      group: "Sites",
      chord: { mod: true, shift: true, key: "n" },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.openLinkSite(),
    },
    {
      id: "park-folder",
      titleKey: "shortcuts.commands.parkFolder",
      group: "Sites",
      chord: { mod: true, shift: true, key: "p" },
      scopes: ["main"],
      inPalette: true,
      run: (ctx) => ctx.parkFolder(),
    },
    {
      id: "find",
      titleKey: "shortcuts.commands.find",
      group: "Actions",
      chord: { mod: true, key: "f" },
      scopes: ["main", "dumps"],
      run: (ctx) => ctx.view().find?.(),
    },
    {
      id: "new",
      titleKey: "shortcuts.commands.new",
      group: "Actions",
      chord: { mod: true, key: "n" },
      scopes: ["main"],
      run: (ctx) => ctx.view().create?.(),
    },
    {
      id: "refresh",
      titleKey: "shortcuts.commands.refresh",
      group: "Actions",
      chord: { mod: true, key: "r" },
      scopes: ALL,
      run: (ctx) => ctx.view().refresh?.(),
    },
    {
      id: "dumps-prev-tab",
      titleKey: "shortcuts.commands.prevTab",
      group: "View",
      chord: { ctrl: true, shift: true, code: "Tab" },
      scopes: ["dumps"],
      run: (ctx) => ctx.view().prevTab?.(),
    },
    {
      id: "dumps-next-tab",
      titleKey: "shortcuts.commands.nextTab",
      group: "View",
      chord: { ctrl: true, code: "Tab" },
      scopes: ["dumps"],
      run: (ctx) => ctx.view().nextTab?.(),
    },
    {
      id: "close-window",
      titleKey: "shortcuts.commands.closeWindow",
      group: "Window",
      chord: { mod: true, key: "w" },
      scopes: ALL,
      linuxOnly: true,
      run: (ctx) => ctx.closeWindow(),
    },
  ];

  return [...nav, ...rest];
}

/**
 * OS-provided shortcuts shown in the cheat-sheet for discoverability but handled
 * by the native macOS menu, not the JS dispatcher. Linux has no native app menu,
 * so it returns nothing (its Ctrl+W close is a real dispatched command).
 */
export interface NativeShortcut {
  /** Catalog key of the title. */
  titleKey: string;
  chord: Chord;
  group: string;
}

/** The native macOS window shortcuts to display in the cheat-sheet (none on Linux). */
export function nativeShortcuts(isMac: boolean): NativeShortcut[] {
  if (!isMac) return [];
  return [
    { titleKey: "shortcuts.commands.minimiseWindow", chord: { mod: true, key: "m" }, group: "Window" },
    { titleKey: "shortcuts.commands.closeWindow", chord: { mod: true, key: "w" }, group: "Window" },
    { titleKey: "shortcuts.commands.quit", chord: { mod: true, key: "q" }, group: "Window" },
  ];
}

/** Commands active in `scope` on this platform (drops macOS-native duplicates). */
export function commandsForScope(
  commands: Command[],
  scope: WindowScope,
  isMac: boolean,
): Command[] {
  return commands.filter(
    (c) => c.scopes.includes(scope) && !(c.linuxOnly && isMac),
  );
}
