import { flushPromises } from "@vue/test-utils";
import { effectScope, ref } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const getExternalApps = vi.fn();
const getExternalAppPrefs = vi.fn();
const setExternalApp = vi.fn();
const chooseAppBundle = vi.fn();
const openSiteInEditor = vi.fn();
vi.mock("@/ipc/client", () => ({
  getExternalApps: (...a: unknown[]) => getExternalApps(...a),
  getExternalAppPrefs: (...a: unknown[]) => getExternalAppPrefs(...a),
  setExternalApp: (...a: unknown[]) => setExternalApp(...a),
  chooseAppBundle: (...a: unknown[]) => chooseAppBundle(...a),
  openSiteInEditor: (...a: unknown[]) => openSiteInEditor(...a),
  openInTerminal: vi.fn(),
  IpcError: class IpcError extends Error {},
}));

const toastError = vi.fn();
const toastInfo = vi.fn();
vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: vi.fn(), error: toastError, info: toastInfo }),
}));

import { resetApps } from "@/composables/useExternalApps";
import type { AppOption, PrefsView, PrefView, SiteEntry } from "@/ipc/types";
import { openSiteInEditor as openSite, useSiteEditor } from "./useSiteEditor";

function site(name = "blog"): SiteEntry {
  return { name, document_root: `/srv/${name}`, php: "8.3", secure: true, kind: "linked" };
}

function known(id: string, label: string, installed = true): PrefView {
  return { kind: "known", id, label, installed };
}

function prefs(editor: PrefView | null, siteEditors: Record<string, PrefView> = {}): PrefsView {
  return { editor, terminal: null, site_editors: siteEditors };
}

function editors(...apps: AppOption[]) {
  getExternalApps.mockResolvedValue({ editors: apps, terminals: [] });
}

const vscode = { id: "vscode", label: "VS Code" };
const zed = { id: "zed", label: "Zed" };
const phpstorm = { id: "phpstorm", label: "PhpStorm" };

const scopes: ReturnType<typeof effectScope>[] = [];

async function setup(initial: SiteEntry | null = site()) {
  const current = ref<SiteEntry | null>(initial);
  const scope = effectScope();
  scopes.push(scope);
  const editor = scope.run(() => useSiteEditor(() => current.value));
  if (!editor) throw new Error("composable did not run");
  await flushPromises();
  return { current, editor };
}

beforeEach(() => {
  resetApps();
  editors();
  getExternalAppPrefs.mockReset().mockResolvedValue(prefs(null));
  setExternalApp.mockReset().mockResolvedValue(undefined);
  chooseAppBundle.mockReset().mockResolvedValue(null);
  openSiteInEditor.mockReset().mockResolvedValue({ app: null, missing: null });
  toastError.mockReset();
  toastInfo.mockReset();
});

afterEach(() => {
  scopes.splice(0).forEach((s) => s.stop());
});

describe("useSiteEditor", () => {
  it("labels the folder opener when no editor is detected and opens via the host", async () => {
    const { editor } = await setup();
    expect(editor.ideOptions.value.map((o) => o.label)).toEqual([
      "Use default (Open folder)",
      "Open folder",
    ]);
    await editor.openEditor(site());
    expect(openSiteInEditor).toHaveBeenCalledWith("blog");
  });

  it("labels the first detected editor", async () => {
    editors(zed);
    const { editor } = await setup();
    expect(editor.editorLabel.value).toBe("Zed");
  });

  it("stores a picked override and clears it when the default entry is picked", async () => {
    editors(vscode, zed);
    const { editor } = await setup();
    expect(editor.ideOptions.value.map((o) => o.label)).toEqual([
      "Use default (VS Code)",
      "VS Code",
      "Zed",
      "Open folder",
    ]);
    await editor.changeIde(site(), "zed");
    expect(setExternalApp).toHaveBeenCalledWith("editor", "blog", "zed");
    expect(editor.editorLabel.value).toBe("Zed");
    await editor.changeIde(site(), "default");
    expect(setExternalApp).toHaveBeenLastCalledWith("editor", "blog", null);
  });

  it("does nothing when the stored custom entry is picked again", async () => {
    getExternalAppPrefs.mockResolvedValue(
      prefs(null, { blog: { kind: "custom", id: null, label: "Nova", installed: true } }),
    );
    const { editor } = await setup();
    expect(editor.selectedIde.value).toBe("custom");
    await editor.changeIde(site(), "custom");
    expect(setExternalApp).not.toHaveBeenCalled();
  });

  it("honours a stored per-site override and names the global default", async () => {
    editors(phpstorm, zed);
    getExternalAppPrefs.mockResolvedValue(prefs(known("zed", "Zed"), { blog: known("phpstorm", "PhpStorm") }));
    const { editor } = await setup();
    expect(editor.ideOptions.value[0]?.label).toBe("Use default (Zed)");
    expect(editor.selectedIde.value).toBe("phpstorm");
    expect(editor.editorLabel.value).toBe("PhpStorm");
  });

  it("keeps a missing custom override selected, marked not installed", async () => {
    editors(zed);
    getExternalAppPrefs.mockResolvedValue(
      prefs(null, { blog: { kind: "custom", id: null, label: "Nova", installed: false } }),
    );
    const { editor } = await setup();
    expect(editor.selectedIde.value).toBe("custom");
    expect(editor.ideOptions.value).toContainEqual({ value: "custom", label: "Nova (not installed)" });
    expect(editor.editorLabel.value).toBe("Zed");
  });

  it("drops the previous site's override while the next site's preferences load", async () => {
    editors(phpstorm, zed);
    getExternalAppPrefs.mockResolvedValue(prefs(null, { blog: known("zed", "Zed") }));
    const { current, editor } = await setup();
    expect(editor.selectedIde.value).toBe("zed");

    let release: (value: PrefsView) => void = () => {};
    getExternalAppPrefs.mockReturnValue(
      new Promise<PrefsView>((resolve) => {
        release = resolve;
      }),
    );
    current.value = site("shop");
    await flushPromises();
    expect(editor.selectedIde.value).toBe("default");
    expect(editor.editorLabel.value).toBe("PhpStorm");

    release(prefs(null, { shop: known("zed", "Zed") }));
    await flushPromises();
    expect(editor.selectedIde.value).toBe("zed");
  });

  it("does not roll a failed override write back onto another site", async () => {
    editors(phpstorm, zed);
    getExternalAppPrefs.mockResolvedValue(prefs(null, { blog: known("zed", "Zed") }));
    const { current, editor } = await setup();

    let fail: (error: unknown) => void = () => {};
    setExternalApp.mockReturnValue(
      new Promise((_resolve, reject) => {
        fail = reject;
      }),
    );
    const pending = editor.changeIde(site(), "phpstorm");

    getExternalAppPrefs.mockResolvedValue(prefs(null));
    current.value = site("shop");
    await flushPromises();

    fail(new Error("write failed"));
    await pending;
    expect(editor.selectedIde.value).toBe("default");
  });

  it("rolls a failed write back on the same site", async () => {
    editors(zed);
    getExternalAppPrefs.mockResolvedValue(prefs(null, { blog: known("zed", "Zed") }));
    setExternalApp.mockRejectedValue(new Error("write failed"));
    const { editor } = await setup();
    await editor.changeIde(site(), "system");
    expect(editor.selectedIde.value).toBe("zed");
    expect(toastError).toHaveBeenCalledWith("Couldn't change the editor", "write failed");
  });

  it("shows a bundle picked as the site's editor", async () => {
    chooseAppBundle.mockResolvedValue({ kind: "custom", id: null, label: "Nova", installed: true });
    const { editor } = await setup();
    await editor.chooseBundle(site());
    expect(chooseAppBundle).toHaveBeenCalledWith("editor", "blog");
    expect(editor.selectedIde.value).toBe("custom");
    expect(editor.editorLabel.value).toBe("Nova");
  });

  it("loads nothing while no site is in view", async () => {
    await setup(null);
    expect(getExternalAppPrefs).not.toHaveBeenCalled();
  });
});

describe("openSiteInEditor", () => {
  it("opens via the host and toasts a fallback", async () => {
    openSiteInEditor.mockResolvedValue({ app: "Zed", missing: "Nova" });
    await expect(openSite("blog")).resolves.toBe(true);
    expect(openSiteInEditor).toHaveBeenCalledWith("blog");
    expect(toastInfo).toHaveBeenCalledWith("Nova isn't installed, so Zed opened instead");
  });

  it("toasts a failure", async () => {
    openSiteInEditor.mockRejectedValue(new Error("no handler"));
    await expect(openSite("blog")).resolves.toBe(false);
    expect(toastError).toHaveBeenCalledWith("Couldn't open the site folder", "no handler");
  });
});
