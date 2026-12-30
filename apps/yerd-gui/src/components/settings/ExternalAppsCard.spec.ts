import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { PrefsView, PrefView } from "@/ipc/types";

const mocks = vi.hoisted(() => ({
  getExternalApps: vi.fn(),
  getExternalAppPrefs: vi.fn(),
  setExternalApp: vi.fn(),
  chooseAppBundle: vi.fn(),
  listDesktopApps: vi.fn(),
  setDesktopApp: vi.fn(),
  success: vi.fn(),
  error: vi.fn(),
  info: vi.fn(),
  platform: { value: "macos" },
}));

vi.mock("@/ipc/client", () => ({
  getExternalApps: (...a: unknown[]) => mocks.getExternalApps(...a),
  getExternalAppPrefs: (...a: unknown[]) => mocks.getExternalAppPrefs(...a),
  setExternalApp: (...a: unknown[]) => mocks.setExternalApp(...a),
  chooseAppBundle: (...a: unknown[]) => mocks.chooseAppBundle(...a),
  listDesktopApps: (...a: unknown[]) => mocks.listDesktopApps(...a),
  setDesktopApp: (...a: unknown[]) => mocks.setDesktopApp(...a),
  IpcError: class IpcError extends Error {},
}));

vi.mock("@/composables/usePlatform", async () => {
  const { computed } = await import("vue");
  return {
    usePlatform: () => ({
      isMac: computed(() => mocks.platform.value === "macos"),
      isLinux: computed(() => mocks.platform.value === "linux"),
    }),
  };
});

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: mocks.success, error: mocks.error, info: mocks.info }),
}));

import { resetApps } from "@/composables/useExternalApps";

import ExternalAppsCard from "./ExternalAppsCard.vue";

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

function prefs(editor: PrefView | null = null, terminal: PrefView | null = null): PrefsView {
  return { editor, terminal, site_editors: {} };
}

async function mountCard(disabled = false) {
  const w = mount(ExternalAppsCard, {
    props: { disabled },
    attachTo: document.body,
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

function select(w: VueWrapper, kind: "editor" | "terminal") {
  return w.get<HTMLSelectElement>(`[data-testid="external-app-${kind}"]`);
}

function optionLabels(w: VueWrapper, kind: "editor" | "terminal"): string[] {
  return select(w, kind)
    .findAll("option")
    .map((o) => o.text());
}

beforeEach(() => {
  for (const fn of Object.values(mocks)) if (typeof fn === "function") fn.mockReset();
  resetApps();
  mocks.platform.value = "macos";
  mocks.getExternalApps.mockResolvedValue({
    editors: [{ id: "phpstorm", label: "PhpStorm" }],
    terminals: [{ id: "iterm2", label: "iTerm2" }],
  });
  mocks.getExternalAppPrefs.mockResolvedValue(prefs());
  mocks.setExternalApp.mockResolvedValue(undefined);
  mocks.chooseAppBundle.mockResolvedValue(null);
  mocks.listDesktopApps.mockResolvedValue([]);
  mocks.setDesktopApp.mockResolvedValue(undefined);
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("ExternalAppsCard", () => {
  it("lists the detected apps with a single System default terminal entry", async () => {
    const w = await mountCard();
    expect(optionLabels(w, "editor")).toEqual(["Auto-detect", "PhpStorm", "Open folder"]);
    expect(optionLabels(w, "terminal")).toEqual(["System default", "iTerm2"]);
  });

  it("keeps a missing stored app selected and marks it not installed", async () => {
    mocks.getExternalAppPrefs.mockResolvedValue(
      prefs(null, { kind: "custom", id: null, label: "Ghostty", installed: false }),
    );
    const w = await mountCard();
    expect(select(w, "terminal").element.value).toBe("custom");
    expect(optionLabels(w, "terminal")).toContain("Ghostty (not installed)");
  });

  it("stores a picked app and clears the slot for the unset entry", async () => {
    mocks.getExternalAppPrefs.mockResolvedValue(
      prefs({ kind: "known", id: "phpstorm", label: "PhpStorm", installed: true }),
    );
    const w = await mountCard();
    await select(w, "terminal").setValue("iterm2");
    await flushPromises();
    expect(mocks.setExternalApp).toHaveBeenCalledWith("terminal", null, "iterm2");
    await select(w, "editor").setValue("default");
    await flushPromises();
    expect(mocks.setExternalApp).toHaveBeenLastCalledWith("editor", null, null);
    expect(mocks.getExternalAppPrefs).toHaveBeenCalledTimes(3);
  });

  it("ignores a preferences read superseded by a newer one", async () => {
    let releaseFirst!: (value: PrefsView) => void;
    mocks.getExternalAppPrefs.mockReturnValueOnce(
      new Promise<PrefsView>((resolve) => {
        releaseFirst = resolve;
      }),
    );
    mocks.getExternalAppPrefs.mockResolvedValue(
      prefs({ kind: "known", id: "phpstorm", label: "PhpStorm", installed: true }),
    );
    const w = await mountCard();
    await select(w, "editor").setValue("phpstorm");
    await flushPromises();
    expect(select(w, "editor").element.value).toBe("phpstorm");

    releaseFirst(prefs());
    await flushPromises();
    expect(select(w, "editor").element.value).toBe("phpstorm");
  });

  it("rolls a failed change back and toasts", async () => {
    mocks.setExternalApp.mockRejectedValue(new Error("daemon said no"));
    const w = await mountCard();
    await select(w, "editor").setValue("system");
    await flushPromises();
    expect(select(w, "editor").element.value).toBe("default");
    expect(mocks.error).toHaveBeenCalledWith("Couldn't change the app preference", "daemon said no");
  });

  it("picks an app bundle on macOS and reloads the preferences", async () => {
    mocks.chooseAppBundle.mockResolvedValue({ kind: "custom", id: null, label: "Warp", installed: true });
    const w = await mountCard();
    await w.get('[data-testid="choose-app-terminal"]').trigger("click");
    await flushPromises();
    expect(mocks.chooseAppBundle).toHaveBeenCalledWith("terminal", null);
    expect(mocks.getExternalAppPrefs).toHaveBeenCalledTimes(2);
  });

  it("opens the application list on Linux", async () => {
    mocks.platform.value = "linux";
    mocks.listDesktopApps.mockResolvedValue([{ id: "org.gnome.Ptyxis.desktop", name: "Ptyxis" }]);
    const w = await mountCard();
    await w.get('[data-testid="choose-app-terminal"]').trigger("click");
    await flushPromises();
    expect(mocks.chooseAppBundle).not.toHaveBeenCalled();
    await w.get('[data-desktop-app="org.gnome.Ptyxis.desktop"]').trigger("click");
    await flushPromises();
    expect(mocks.setDesktopApp).toHaveBeenCalledWith("terminal", null, "org.gnome.Ptyxis.desktop");
    expect(mocks.getExternalAppPrefs).toHaveBeenCalledTimes(2);
  });

  it("rescans and reports the count", async () => {
    const w = await mountCard();
    await w.get('[data-testid="rescan-apps"]').trigger("click");
    await flushPromises();
    expect(mocks.getExternalApps).toHaveBeenLastCalledWith(true);
    expect(mocks.success).toHaveBeenCalledWith("Found 2 apps", undefined, 1500);
  });

  it("stays disabled without loading preferences while the daemon is down", async () => {
    const w = await mountCard(true);
    expect(mocks.getExternalAppPrefs).not.toHaveBeenCalled();
    expect(select(w, "editor").attributes("disabled")).toBeDefined();
    expect(w.get('[data-testid="choose-app-editor"]').attributes("disabled")).toBeDefined();
    expect(w.text()).toContain("Start the daemon to change these preferences.");
    await w.setProps({ disabled: false });
    await flushPromises();
    expect(mocks.getExternalAppPrefs).toHaveBeenCalledTimes(1);
  });
});
