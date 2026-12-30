import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

const openUrl = vi.fn();
const revealItemInDir = vi.fn();
vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: (...args: unknown[]) => openUrl(...args),
  revealItemInDir: (...args: unknown[]) => revealItemInDir(...args),
}));

const openSiteInEditor = vi.fn();
vi.mock("@/composables/useSiteEditor", () => ({
  openSiteInEditor: (...args: unknown[]) => openSiteInEditor(...args),
}));

const storage = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (k: string) => storage.get(k) ?? null,
  setItem: (k: string, v: string) => void storage.set(k, v),
  removeItem: (k: string) => void storage.delete(k),
  clear: () => storage.clear(),
});

import TrayPanelView from "./TrayPanelView.vue";
import { useToast } from "@/composables/useToast";
import type { SiteEntry, StatusReport } from "@/ipc/types";

const REPORT = {
  tld: "test",
  http: { requested: 80, bound: 80, fell_back: false },
  https: { requested: 443, bound: 443, fell_back: false },
  ca: { trusted_system: true },
  resolver_installed: true,
} as unknown as StatusReport;

const SITES = [
  { name: "alpha", document_root: "/Users/me/Code/alpha", php: "8.4", secure: false, kind: "parked" },
  { name: "beta", document_root: "/Users/me/Code/beta", php: "8.4", secure: true, kind: "parked" },
] as SiteEntry[];

let report: StatusReport = REPORT;
let statusFails = false;
let sitesFail = false;
let statusPending = false;
let terminalOutcome: { app: string | null; missing: string | null } = { app: null, missing: null };
const mounted: VueWrapper[] = [];

function calls(cmd: string): unknown[][] {
  return invokeMock.mock.calls.filter(([name]) => name === cmd);
}

async function mountView(): Promise<VueWrapper> {
  const wrapper = mount(TrayPanelView, { attachTo: document.body });
  mounted.push(wrapper);
  await flushPromises();
  return wrapper;
}

async function key(w: VueWrapper, name: string): Promise<void> {
  await w.get('[data-testid="tray-filter"]').trigger("keydown", { key: name });
  await flushPromises();
}

function row(w: VueWrapper, name: string) {
  return w.get(`[data-site="${name}"]`);
}

beforeEach(() => {
  storage.clear();
  report = REPORT;
  statusFails = false;
  sitesFail = false;
  statusPending = false;
  terminalOutcome = { app: null, missing: null };
  openUrl.mockReset();
  openUrl.mockResolvedValue(undefined);
  revealItemInDir.mockReset();
  openSiteInEditor.mockReset();
  openSiteInEditor.mockResolvedValue(true);
  invokeMock.mockReset();
  invokeMock.mockImplementation((cmd: string) => {
    switch (cmd) {
      case "status":
        if (statusPending) return new Promise(() => undefined);
        return statusFails
          ? Promise.reject(new Error("daemon unreachable"))
          : Promise.resolve({ type: "status", report });
      case "list_sites":
        return sitesFail
          ? Promise.reject(new Error("boom"))
          : Promise.resolve({ type: "sites", sites: SITES });
      case "host_platform":
        return Promise.resolve("macos");
      case "set_site_favourite":
        return Promise.resolve({ type: "ok" });
      case "open_terminal":
        return Promise.resolve(terminalOutcome);
      default:
        return Promise.resolve(undefined);
    }
  });
});

afterEach(() => {
  mounted.forEach((w) => w.unmount());
  mounted.length = 0;
  document.body.innerHTML = "";
  for (const toast of [...useToast().toasts.value]) useToast().dismiss(toast.id);
  vi.useRealTimers();
});

describe("TrayPanelView", () => {
  it("opens the highlighted site on Enter, remembers it and hides the panel", async () => {
    const w = await mountView();
    await key(w, "ArrowDown");
    await key(w, "Enter");
    expect(openUrl).toHaveBeenCalledWith("https://beta.test");
    expect(JSON.parse(storage.get("yerd.trayPanel.recent") ?? "[]")).toEqual(["beta"]);
    expect(calls("hide_tray_panel")).toHaveLength(1);
  });

  it("keeps the panel open and toasts when opening fails", async () => {
    openUrl.mockRejectedValue(new Error("no browser"));
    const w = await mountView();
    await key(w, "Enter");
    expect(useToast().toasts.value.map((t) => t.title)).toContain("Couldn't open site");
    expect(calls("hide_tray_panel")).toHaveLength(0);
  });

  it("keeps the order after a failed open so Enter retries the same site", async () => {
    openUrl.mockRejectedValue(new Error("no browser"));
    const w = await mountView();
    await key(w, "ArrowDown");
    await key(w, "Enter");
    await key(w, "Enter");
    expect(openUrl.mock.calls).toEqual([["https://beta.test"], ["https://beta.test"]]);
    expect(storage.has("yerd.trayPanel.recent")).toBe(false);
  });

  it("shows a loading state until the first poll result", async () => {
    statusPending = true;
    const w = await mountView();
    expect(w.find('[data-testid="tray-loading"]').exists()).toBe(true);
    expect(w.find('[data-testid="tray-health"]').exists()).toBe(false);
    expect(w.text()).not.toContain("No sites yet");
    expect(w.text()).not.toContain("Yerd isn't running");
  });

  it("shows a failure line instead of the spinner when the first poll fails", async () => {
    sitesFail = true;
    const w = await mountView();
    expect(w.find('[data-testid="tray-loading"]').exists()).toBe(false);
    expect(w.get('[data-testid="tray-load-failed"]').text()).toBe("Couldn't load your sites");
    expect(w.text()).not.toContain("Yerd isn't running");
    await w.get('[data-testid="tray-dashboard"]').trigger("click");
    await flushPromises();
    expect(invokeMock).toHaveBeenCalledWith("open_main_from_panel", { route: null });
  });

  it("keeps the last good state when a poll fails without the daemon being down", async () => {
    vi.useFakeTimers();
    const w = await mountView();
    sitesFail = true;
    await vi.advanceTimersByTimeAsync(4500);
    await flushPromises();
    expect(w.get('[data-testid="tray-health"]').attributes("data-tone")).toBe("ok");
    expect(w.findAll("[data-site]")).toHaveLength(2);
  });

  it("keeps the keyboard selection across a poll refresh", async () => {
    vi.useFakeTimers();
    const w = await mountView();
    await key(w, "ArrowDown");
    await vi.advanceTimersByTimeAsync(4500);
    await flushPromises();
    expect(calls("status").length).toBeGreaterThan(1);
    await key(w, "Enter");
    expect(openUrl).toHaveBeenCalledWith("https://beta.test");
  });

  it("shows the daemon-down strip when a poll fails after a good one", async () => {
    vi.useFakeTimers();
    const w = await mountView();
    expect(w.get('[data-testid="tray-health"]').attributes("data-tone")).toBe("ok");
    statusFails = true;
    await vi.advanceTimersByTimeAsync(4500);
    await flushPromises();
    expect(w.get('[data-testid="tray-health"]').attributes("data-tone")).toBe("down");
    expect(w.get('[data-testid="tray-health"]').text()).toBe("Yerd isn't running");
    expect(w.findAll("[data-site]")).toHaveLength(0);
    expect(w.text()).not.toContain("No sites yet");
  });

  it("hides on Escape", async () => {
    const w = await mountView();
    await key(w, "Escape");
    expect(calls("hide_tray_panel")).toHaveLength(1);
  });

  it("hides on Escape while an action button has focus", async () => {
    const w = await mountView();
    const button = row(w, "alpha").get('[data-action="terminal"]');
    (button.element as HTMLElement).focus();
    await button.trigger("keydown", { key: "Escape" });
    await flushPromises();
    expect(calls("hide_tray_panel")).toHaveLength(1);
  });

  it("scrolls the highlighted row into view on ArrowDown", async () => {
    const scrolled: string[] = [];
    const original = HTMLElement.prototype.scrollIntoView;
    HTMLElement.prototype.scrollIntoView = function (this: HTMLElement) {
      scrolled.push(this.dataset.site ?? "");
    };
    try {
      const w = await mountView();
      await key(w, "ArrowDown");
      expect(scrolled).toEqual(["beta"]);
      expect(document.activeElement).toBe(w.get('[data-testid="tray-filter"]').element);
    } finally {
      HTMLElement.prototype.scrollIntoView = original;
    }
  });

  it("stars a site with the toggled flag", async () => {
    const w = await mountView();
    await row(w, "alpha").get('[data-action="favourite"]').trigger("click");
    await flushPromises();
    expect(invokeMock).toHaveBeenCalledWith("set_site_favourite", { site: "alpha", favourite: true });
  });

  it("opens a terminal in the site's document root", async () => {
    const w = await mountView();
    await row(w, "beta").get('[data-action="terminal"]').trigger("click");
    await flushPromises();
    expect(invokeMock).toHaveBeenCalledWith("open_terminal", { path: "/Users/me/Code/beta" });
  });

  it("hides the panel once the preferred terminal opened", async () => {
    const w = await mountView();
    await row(w, "alpha").get('[data-action="terminal"]').trigger("click");
    await flushPromises();
    expect(calls("hide_tray_panel")).toHaveLength(1);
  });

  it("keeps the panel open with a toast when the terminal fell back", async () => {
    terminalOutcome = { app: null, missing: "Ghostty" };
    const w = await mountView();
    await row(w, "alpha").get('[data-action="terminal"]').trigger("click");
    await flushPromises();
    expect(useToast().toasts.value.map((t) => t.title)).toContain(
      "Ghostty isn't installed, so the system default opened instead",
    );
    expect(calls("hide_tray_panel")).toHaveLength(0);
  });

  it("opens the site in its editor", async () => {
    const w = await mountView();
    await row(w, "alpha").get('[data-action="editor"]').trigger("click");
    await flushPromises();
    expect(openSiteInEditor).toHaveBeenCalledWith("alpha");
  });

  it("links the health strip to Doctor when the CA is untrusted", async () => {
    report = { ...REPORT, ca: { trusted_system: false } } as unknown as StatusReport;
    const w = await mountView();
    await w.get('[data-testid="tray-health"]').trigger("click");
    await flushPromises();
    expect(invokeMock).toHaveBeenCalledWith("open_main_from_panel", { route: "/doctor" });
  });

  it("opens the dashboard with no route", async () => {
    const w = await mountView();
    await w.get('[data-testid="tray-dashboard"]').trigger("click");
    await flushPromises();
    expect(invokeMock).toHaveBeenCalledWith("open_main_from_panel", { route: null });
  });
});
