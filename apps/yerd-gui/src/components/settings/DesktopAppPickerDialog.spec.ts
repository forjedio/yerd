import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  listDesktopApps: vi.fn(),
  setDesktopApp: vi.fn(),
  error: vi.fn(),
}));

vi.mock("@/ipc/client", () => ({
  listDesktopApps: (...a: unknown[]) => mocks.listDesktopApps(...a),
  setDesktopApp: (...a: unknown[]) => mocks.setDesktopApp(...a),
  IpcError: class IpcError extends Error {},
}));

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: vi.fn(), error: mocks.error, info: vi.fn() }),
}));

import DesktopAppPickerDialog from "./DesktopAppPickerDialog.vue";

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

async function mountPicker(site: string | null = null) {
  const w = mount(DesktopAppPickerDialog, {
    props: { open: true, kind: "editor", site },
    attachTo: document.body,
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

function names(w: VueWrapper): string[] {
  return w.findAll("[data-desktop-app]").map((b) => b.text());
}

beforeEach(() => {
  mocks.listDesktopApps.mockReset().mockResolvedValue([
    { id: "org.gnome.TextEditor.desktop", name: "Text Editor" },
    { id: "org.kde.kate.desktop", name: "Kate" },
  ]);
  mocks.setDesktopApp.mockReset().mockResolvedValue(undefined);
  mocks.error.mockReset();
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("DesktopAppPickerDialog", () => {
  it("filters the listed applications by name", async () => {
    const w = await mountPicker();
    expect(names(w)).toEqual(["Text Editor", "Kate"]);
    await w.get('[data-testid="desktop-app-filter"]').setValue("KA");
    expect(names(w)).toEqual(["Kate"]);
    await w.get('[data-testid="desktop-app-filter"]').setValue("vim");
    expect(names(w)).toEqual([]);
    expect(w.text()).toContain("No applications match");
  });

  it("stores the picked entry for the site and closes", async () => {
    const w = await mountPicker("blog");
    await w.get('[data-desktop-app="org.kde.kate.desktop"]').trigger("click");
    await flushPromises();
    expect(mocks.setDesktopApp).toHaveBeenCalledWith("editor", "blog", "org.kde.kate.desktop");
    expect(w.emitted("chosen")).toHaveLength(1);
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("stays open and toasts when storing fails", async () => {
    mocks.setDesktopApp.mockRejectedValue(new Error("unknown application"));
    const w = await mountPicker();
    await w.get('[data-desktop-app="org.kde.kate.desktop"]').trigger("click");
    await flushPromises();
    expect(w.emitted("chosen")).toBeUndefined();
    expect(mocks.error).toHaveBeenCalledWith("Couldn't use the chosen application", "unknown application");
  });
});
