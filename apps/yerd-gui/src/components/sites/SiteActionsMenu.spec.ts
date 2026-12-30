import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { defineComponent, h, nextTick, ref } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const phpLogsMock = vi.hoisted(() => vi.fn());
const openSiteOnLanMock = vi.hoisted(() => vi.fn());
const closeSiteOnLanMock = vi.hoisted(() => vi.fn());

vi.mock("@/ipc/client", () => ({
  openSiteOnLan: openSiteOnLanMock,
  closeSiteOnLan: closeSiteOnLanMock,
  qrSvg: vi.fn().mockResolvedValue("<svg data-qr></svg>"),
  IpcError: class IpcError extends Error {},
  showDumpsWindow: vi.fn(),
  listRoutes: vi.fn().mockResolvedValue([]),
  addRouteRule: vi.fn(),
  removeRouteRule: vi.fn(),
  pickDirectory: vi.fn(),
  openInBrowser: vi.fn(),
  mintWordPressLoginToken: vi.fn(),
  phpLogs: phpLogsMock,
  runTinker: vi.fn(),
  pollJobToEnd: vi.fn(),
  jobCancel: vi.fn(),
}));

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: vi.fn(), error: vi.fn(), info: vi.fn() }),
}));

import type { MigrationTool, SiteEntry } from "@/ipc/types";
import SiteActionsMenu from "./SiteActionsMenu.vue";

const SITE: SiteEntry = {
  name: "blog",
  document_root: "/srv/blog",
  php: "8.3",
  secure: false,
  kind: "linked",
  is_laravel: false,
  uses_front_controller: true,
};

const layer = ref(false);
const shown = ref(true);
const mounted: VueWrapper[] = [];

const imported = vi.fn();

function mountMenu(
  site: SiteEntry = SITE,
  importTools: MigrationTool[] = [],
  extra: Record<string, unknown> = {},
) {
  const Host = defineComponent({
    setup() {
      return () =>
        shown.value
          ? h(SiteActionsMenu, {
              site,
              report: null,
              tld: "test",
              home: null,
              groups: { order: ["Work"], members: {} },
              currentGroup: "",
              parentDir: null,
              editorAvailable: false,
              ideOptions: [],
              selectedIde: "",
              importTools,
              onImportSettings: imported,
              layerOpen: layer.value,
              "onUpdate:layerOpen": (v: boolean) => {
                layer.value = v;
              },
              ...extra,
            })
          : null;
    },
  });
  const w = mount(Host, { attachTo: document.body });
  mounted.push(w);
  return w;
}

function el(selector: string): HTMLElement {
  const found = document.querySelector<HTMLElement>(selector);
  if (!found) throw new Error(`no ${selector}`);
  return found;
}

function byText(selector: string, text: string): HTMLElement {
  const found = Array.from(document.querySelectorAll<HTMLElement>(selector)).find((e) =>
    e.textContent?.includes(text),
  );
  if (!found) throw new Error(`no ${selector} with "${text}"`);
  return found;
}

async function settle(ms = 0): Promise<void> {
  await flushPromises();
  await new Promise((resolve) => setTimeout(resolve, ms));
  await nextTick();
}

async function openMenu(): Promise<void> {
  el('[aria-label="More actions for blog"]').dispatchEvent(
    new KeyboardEvent("keydown", { key: "Enter", bubbles: true }),
  );
  await settle();
}

beforeEach(() => {
  imported.mockReset();
  layer.value = false;
  shown.value = true;
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("SiteActionsMenu with real reka components", () => {
  it("keeps the New group popover open after the menu closes", async () => {
    mountMenu();
    await openMenu();
    const sub = byText('[role="menuitem"]', "Move to group");
    sub.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }));
    await settle();
    byText('[role="menuitem"]', "New group…").click();
    await settle(250);
    expect(document.querySelector('[data-testid="new-group-popover"]')).not.toBeNull();
    expect(document.querySelector('[role="menu"]')).toBeNull();
  });

  it("emits chooseIde from the Editor submenu's Choose another app", async () => {
    const chooseIde = vi.fn();
    const changeIde = vi.fn();
    mountMenu(SITE, [], {
      editorAvailable: true,
      ideOptions: [{ value: "default", label: "Use default (Zed)" }],
      selectedIde: "default",
      onChooseIde: chooseIde,
      onChangeIde: changeIde,
    });
    await openMenu();
    byText('[role="menuitem"]', "Editor").dispatchEvent(
      new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }),
    );
    await settle();
    byText('[role="menuitem"]', "Choose another app…").click();
    await settle(50);
    expect(chooseIde).toHaveBeenCalledTimes(1);
    expect(changeIde).not.toHaveBeenCalled();
  });

  it("opens a live tail of the site's PHP version log", async () => {
    phpLogsMock.mockReset().mockResolvedValue(["PHP Fatal error: boom"]);
    mountMenu();
    await openMenu();
    byText('[role="menuitem"]', "PHP log").click();
    await settle(50);
    expect(phpLogsMock).toHaveBeenCalledWith("8.3", 500);
    expect(el('[data-testid="php-log"]').textContent).toContain("PHP Fatal error: boom");
    expect(document.body.textContent).toContain("PHP 8.3 log");
  });

  it("opens the site on the LAN and shows its URL, QR code and warnings", async () => {
    openSiteOnLanMock.mockReset().mockResolvedValue({
      site: "blog",
      port: 7400,
      url: "http://10.0.0.2:7400",
      listening: true,
      warnings: [{ kind: "vite" }],
    });
    closeSiteOnLanMock.mockReset().mockResolvedValue(undefined);
    mountMenu();
    await openMenu();
    byText('[role="menuitem"]', "Open on LAN").click();
    await settle(50);
    expect(openSiteOnLanMock).toHaveBeenCalledWith("blog");
    const dialog = el('[data-testid="lan-dialog"]');
    expect(dialog.textContent).toContain("http://10.0.0.2:7400");
    expect(dialog.textContent).toContain("Vite");
    expect(dialog.querySelector("svg[data-qr]")).not.toBeNull();

    el('[data-testid="lan-dialog"] [data-action="close"]').click();
    await settle(50);
    expect(closeSiteOnLanMock).toHaveBeenCalledWith("blog");
    expect(document.querySelector('[data-testid="lan-dialog"]')).toBeNull();
  });

  it("shows why a site couldn't be opened on the LAN", async () => {
    openSiteOnLanMock.mockReset().mockRejectedValue(new Error("no free LAN port"));
    mountMenu();
    await openMenu();
    byText('[role="menuitem"]', "Open on LAN").click();
    await settle(50);
    expect(el('[data-testid="lan-error"]').textContent).toContain("no free LAN port");
  });

  it("offers no PHP log for an app site", async () => {
    mountMenu({ ...SITE, framework: "laravel_rust" } as SiteEntry);
    await openMenu();
    expect(document.querySelector('[data-testid="php-log-item"]')).toBeNull();
  });

  it("offers Import settings only when another tool knows the site", async () => {
    mountMenu();
    await openMenu();
    expect(document.querySelector('[data-testid="import-settings-item"]')).toBeNull();
  });

  it("emits importSettings from the Import settings item", async () => {
    mountMenu(SITE, ["herd"]);
    await openMenu();
    const item = el('[data-testid="import-settings-item"]');
    expect(item.textContent).toContain("Import settings from Herd");
    item.click();
    await settle(10);
    expect(imported).toHaveBeenCalledWith(SITE);
  });

  it("offers Tinker only for a Laravel site", async () => {
    mountMenu();
    await openMenu();
    expect(document.querySelector('[data-testid="tinker-item"]')).toBeNull();
  });

  it("opens the Tinker dialog for a Laravel site", async () => {
    mountMenu({ ...SITE, is_laravel: true });
    await openMenu();
    el('[data-testid="tinker-item"]').click();
    await settle(50);
    expect(document.querySelector('[data-testid="tinker-code"]')).not.toBeNull();
    expect(document.body.textContent).toContain("Tinker · blog");
  });

  it("restores focus to the trigger when the menu closes normally", async () => {
    mountMenu();
    await openMenu();
    byText('[role="menuitem"]', "Copy URL").click();
    await settle(50);
    expect(document.activeElement).toBe(el('[aria-label="More actions for blog"]'));
  });

  it.each([
    ["Apply .yerd.toml", "applyProjectFile"],
    ["Export to .yerd.toml", "exportProjectFile"],
  ])("emits %s for the site", async (label, event) => {
    const w = mountMenu();
    await openMenu();
    byText('[role="menuitem"]', label).click();
    await settle();
    expect(w.findComponent(SiteActionsMenu).emitted(event)).toEqual([[SITE]]);
  });

  it.each([
    ["a PHP site", SITE, true],
    ["a Laravel Rust site", { ...SITE, framework: "laravel_rust" } as SiteEntry, false],
    ["a Laravel Go site", { ...SITE, framework: "laravel_go" } as SiteEntry, false],
  ])("offers Change web root and Routing rules only when they apply: %s", async (_label, site, offered) => {
    mountMenu(site);
    await openMenu();
    const items = Array.from(document.querySelectorAll('[role="menuitem"]')).map((e) => e.textContent ?? "");
    expect(items.some((t) => t.includes("Change web root"))).toBe(offered);
    expect(items.some((t) => t.includes("Routing rules"))).toBe(offered);
  });

  it("clears layerOpen when unmounted while the menu is open", async () => {
    mountMenu();
    await openMenu();
    expect(layer.value).toBe(true);
    shown.value = false;
    await settle();
    expect(layer.value).toBe(false);
  });
});
