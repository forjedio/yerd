import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const pickDirectory = vi.fn();
const migrationPreview = vi.fn();
const projectConfigDraft = vi.fn();
const suggestSiteName = vi.fn();
vi.mock("@/ipc/client", () => {
  class IpcError extends Error {
    readonly code: string;
    constructor(message: string, code = "internal") {
      super(message);
      this.code = code;
    }
  }
  return {
    IpcError,
    migrationPreview: (...args: unknown[]) => migrationPreview(...args),
    pickDirectory: (...args: unknown[]) => pickDirectory(...args),
    projectConfigDraft: (...args: unknown[]) => projectConfigDraft(...args),
    suggestSiteName: (...args: unknown[]) => suggestSiteName(...args),
  };
});

import { IpcError } from "@/ipc/client";
import type { MigrationPreview, ProjectConfig } from "@/ipc/types";
import { slugifySiteName } from "@/lib/siteName";

import LinkFolderDialog from "./LinkFolderDialog.vue";

function mountDialog(props: Record<string, unknown> = {}) {
  return mount(LinkFolderDialog, {
    props: {
      open: true,
      tld: "test",
      home: "/Users/a",
      phpVersions: ["8.4", "8.3"],
      defaultPhp: "8.3",
      ...props,
    },
    global: { stubs: { teleport: true, DialogPortal: { template: "<div><slot /></div>" } } },
  });
}

type Dialog = ReturnType<typeof mountDialog>;

function button(w: Dialog, text: string) {
  const b = w.findAll("button").find((x) => x.text().includes(text));
  if (!b) throw new Error(`no "${text}" button`);
  return b;
}

function nameInput(w: Dialog) {
  return w.get('[aria-label="Site name"]');
}

function pathInput(w: Dialog) {
  return w.get('[aria-label="Project folder"]');
}

function draft(overrides: Partial<ProjectConfig> = {}): ProjectConfig {
  return {
    file: "/srv/app/.yerd.toml",
    exists: false,
    site: null,
    name: "app",
    contents: "",
    processes: [],
    processes_digest: null,
    processes_trusted: false,
    ...overrides,
  };
}

function preview(overrides: Partial<MigrationPreview> = {}): MigrationPreview {
  return {
    file: "/srv/app/.yerd.toml",
    project_file_exists: false,
    site: null,
    detected: ["herd"],
    tool: "herd",
    contents: 'name = "shop"\nphp = "8.3"\n',
    unmapped: [],
    processes: [],
    processes_digest: null,
    processes_trusted: false,
    ...overrides,
  };
}

function nothingDetected(): MigrationPreview {
  return preview({ detected: [], tool: null, contents: null });
}

function deferredDraft(): { resolve: (value: ProjectConfig) => void } {
  const out = { resolve: (_value: ProjectConfig) => undefined as void };
  projectConfigDraft.mockReturnValue(
    new Promise<ProjectConfig>((resolve) => {
      out.resolve = resolve;
    }),
  );
  return out;
}

beforeEach(() => {
  pickDirectory.mockReset();
  migrationPreview.mockReset().mockResolvedValue(nothingDetected());
  projectConfigDraft.mockReset().mockResolvedValue(draft());
  suggestSiteName.mockReset().mockImplementation((folder: string) => Promise.resolve(slugifySiteName(folder)));
});

describe("LinkFolderDialog", () => {
  it("prefills the name from the chosen folder and shows it relative to home", async () => {
    pickDirectory.mockResolvedValue("/Users/a/Code/Billing_API");
    const w = mountDialog();
    expect((pathInput(w).element as HTMLInputElement).value).toBe("");
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect((pathInput(w).element as HTMLInputElement).value).toBe("~/Code/Billing_API");
    expect((nameInput(w).element as HTMLInputElement).value).toBe("billing-api");
    expect(button(w, "Change").exists()).toBe(true);
  });

  it("prefills the suffix-stripped name the bridge suggests", async () => {
    pickDirectory.mockResolvedValue("/srv/laravel.com");
    suggestSiteName.mockResolvedValue("laravel");
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(suggestSiteName).toHaveBeenCalledWith("laravel.com");
    expect((nameInput(w).element as HTMLInputElement).value).toBe("laravel");
  });

  it("fills the suggested name before a slow draft lookup finishes", async () => {
    const pending = deferredDraft();
    pickDirectory.mockResolvedValue("/srv/laravel.com");
    suggestSiteName.mockResolvedValue("laravel");
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect((nameInput(w).element as HTMLInputElement).value).toBe("laravel");
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    pending.resolve(draft());
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
  });

  it("applies a nameless .yerd.toml under the suggested name", async () => {
    pickDirectory.mockResolvedValue("/srv/laravel.com");
    suggestSiteName.mockResolvedValue("laravel");
    projectConfigDraft.mockResolvedValue(draft({ exists: true, name: null }));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="project-file-name"]').text()).toBe("laravel.test");
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({ name: "laravel", applyProjectFile: true });
  });

  it("does not overwrite a typed name with the suggestion", async () => {
    pickDirectory.mockResolvedValue("/srv/laravel.com");
    suggestSiteName.mockResolvedValue("laravel");
    const w = mountDialog();
    await nameInput(w).setValue("mine");
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect((nameInput(w).element as HTMLInputElement).value).toBe("mine");
  });

  it("still links under the suggested name when the draft lookup fails", async () => {
    pickDirectory.mockResolvedValue("/srv/laravel.com");
    suggestSiteName.mockResolvedValue("laravel");
    projectConfigDraft.mockRejectedValue(new IpcError("no such folder", "invalid_path"));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({
      name: "laravel",
      path: "/srv/laravel.com",
      applyProjectFile: false,
    });
  });

  it("falls back to the plain slug when the suggestion fails", async () => {
    pickDirectory.mockResolvedValue("/srv/My_App");
    suggestSiteName.mockRejectedValue(new Error("bridge down"));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect((nameInput(w).element as HTMLInputElement).value).toBe("my-app");
  });

  it("keeps a name the user typed when the folder changes", async () => {
    pickDirectory.mockResolvedValue("/srv/other");
    const w = mountDialog();
    await nameInput(w).setValue("mine");
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect((nameInput(w).element as HTMLInputElement).value).toBe("mine");
  });

  it("enables Link only with a folder and a name that slugifies", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const w = mountDialog();
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    await nameInput(w).setValue("---");
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
  });

  it("emits the slugified name, the folder, the PHP and HTTPS, then closes", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await nameInput(w).setValue("My App");
    const radio = w.findAll('[role="radio"]').find((r) => r.text() === "8.4");
    await radio?.trigger("click");
    await w.get('[aria-label="Serve over HTTPS"]').trigger("click");
    expect(w.text()).toContain("On");
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")).toEqual([
      [
        {
          name: "my-app",
          path: "/srv/app",
          php: "8.4",
          secure: true,
          applyProjectFile: false,
          migration: null,
        },
      ],
    ]);
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("preselects the default PHP in ascending order", () => {
    const w = mountDialog();
    const radios = w.findAll('[role="radio"]');
    expect(radios.map((r) => r.text())).toEqual(["8.3", "8.4"]);
    expect(radios[0]?.attributes("aria-checked")).toBe("true");
  });

  it("resets when closed", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await w.setProps({ open: false });
    await w.setProps({ open: true });
    expect((pathInput(w).element as HTMLInputElement).value).toBe("");
    expect((nameInput(w).element as HTMLInputElement).value).toBe("");
  });

  it("shows the .yerd.toml banner for a chosen folder and emits an apply request", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    projectConfigDraft.mockResolvedValue(draft({ exists: true, name: "acme" }));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(projectConfigDraft).toHaveBeenCalledWith("/srv/app");
    expect(w.find('[data-testid="project-file-banner"]').exists()).toBe(true);
    expect(w.get('[data-testid="project-file-name"]').text()).toBe("acme.test");
    expect(w.find('[aria-label="Site name"]').exists()).toBe(false);
    expect(w.find('[aria-label="Serve over HTTPS"]').exists()).toBe(false);
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({
      name: "acme",
      path: "/srv/app",
      applyProjectFile: true,
    });
  });

  it("detects a .yerd.toml in a typed path once the field changes", async () => {
    projectConfigDraft.mockResolvedValue(draft({ exists: true, name: null }));
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "~/Code/My_Shop";
    await pathInput(w).trigger("input");
    expect(projectConfigDraft).not.toHaveBeenCalled();
    await pathInput(w).trigger("change");
    await flushPromises();
    expect(projectConfigDraft).toHaveBeenCalledWith("/Users/a/Code/My_Shop");
    expect(w.get('[data-testid="project-file-name"]').text()).toBe("my-shop.test");
  });

  it("disables Link while the folder's lookup is in flight", async () => {
    const pending = deferredDraft();
    pickDirectory.mockResolvedValue("/srv/app");
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    pending.resolve(draft({ exists: true, name: "acme" }));
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    expect(w.get('[data-testid="project-file-name"]').text()).toBe("acme.test");
  });

  it("looks up a typed path that was never committed before emitting", async () => {
    const pending = deferredDraft();
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "/srv/app";
    await pathInput(w).trigger("input");
    await nameInput(w).setValue("typed");
    expect(projectConfigDraft).not.toHaveBeenCalled();
    await button(w, "Link site").trigger("click");
    expect(projectConfigDraft).toHaveBeenCalledWith("/srv/app");
    expect(w.emitted("link")).toBeUndefined();
    pending.resolve(draft());
    await flushPromises();
    expect(w.emitted("link")).toEqual([
      [{ name: "typed", path: "/srv/app", php: "8.3", secure: false, applyProjectFile: false, migration: null }],
    ]);
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("stops at the banner when the awaited lookup finds an unseen .yerd.toml", async () => {
    const pending = deferredDraft();
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "/srv/app";
    await pathInput(w).trigger("input");
    await nameInput(w).setValue("typed");
    await button(w, "Link site").trigger("click");
    pending.resolve(draft({ exists: true, name: "acme" }));
    await flushPromises();
    expect(w.emitted("link")).toBeUndefined();
    expect(w.emitted("update:open")).toBeUndefined();
    expect(w.find('[data-testid="project-file-banner"]').exists()).toBe(true);
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")).toEqual([
      [{ name: "acme", path: "/srv/app", php: "8.3", secure: false, applyProjectFile: true, migration: null }],
    ]);
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("stops at the error when the awaited lookup finds an invalid .yerd.toml", async () => {
    projectConfigDraft.mockRejectedValue(new IpcError("unknown field `phpp`", "project_file_invalid"));
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "/srv/app";
    await pathInput(w).trigger("input");
    await nameInput(w).setValue("typed");
    await button(w, "Link site").trigger("click");
    await flushPromises();
    expect(w.emitted("link")).toBeUndefined();
    expect(w.find('[data-testid="project-file-error"]').exists()).toBe(true);
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({ name: "typed", applyProjectFile: false });
  });

  it("emits once when Link is clicked again while the lookup runs", async () => {
    const pending = deferredDraft();
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "/srv/app";
    await pathInput(w).trigger("input");
    await nameInput(w).setValue("typed");
    const link = button(w, "Link site").element as HTMLButtonElement;
    link.click();
    link.click();
    pending.resolve(draft());
    await flushPromises();
    expect(projectConfigDraft).toHaveBeenCalledTimes(1);
    expect(w.emitted("link")).toEqual([
      [{ name: "typed", path: "/srv/app", php: "8.3", secure: false, applyProjectFile: false, migration: null }],
    ]);
  });

  it("drops a waiting submit when another folder is chosen meanwhile", async () => {
    let resolveFirst = (_value: ProjectConfig) => undefined as void;
    projectConfigDraft
      .mockReturnValueOnce(
        new Promise<ProjectConfig>((resolve) => {
          resolveFirst = resolve;
        }),
      )
      .mockResolvedValueOnce(draft({ file: "/srv/other/.yerd.toml" }));
    pickDirectory.mockResolvedValue("/srv/other");
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "/srv/app";
    await pathInput(w).trigger("input");
    await nameInput(w).setValue("typed");
    await button(w, "Link site").trigger("click");
    await button(w, "Change").trigger("click");
    await flushPromises();
    resolveFirst(draft());
    await flushPromises();
    expect(w.emitted("link")).toBeUndefined();
    expect(w.emitted("update:open")).toBeUndefined();
  });

  it("drops a waiting submit when the dialog closes and reopens", async () => {
    let resolveFirst = (_value: ProjectConfig) => undefined as void;
    projectConfigDraft
      .mockReturnValueOnce(
        new Promise<ProjectConfig>((resolve) => {
          resolveFirst = resolve;
        }),
      )
      .mockResolvedValueOnce(draft());
    const w = mountDialog();
    (pathInput(w).element as HTMLInputElement).value = "/srv/app";
    await pathInput(w).trigger("input");
    await nameInput(w).setValue("typed");
    await button(w, "Link site").trigger("click");
    await w.setProps({ open: false });
    await w.setProps({ open: true });
    await pathInput(w).setValue("/srv/app");
    await pathInput(w).trigger("change");
    await nameInput(w).setValue("typed");
    await flushPromises();
    resolveFirst(draft());
    await flushPromises();
    expect(w.emitted("link")).toBeUndefined();
  });

  it("falls back to the site already at the folder for the read-only name", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    projectConfigDraft.mockResolvedValue(draft({ exists: true, name: null, site: "legacy" }));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="project-file-name"]').text()).toBe("legacy.test");
  });

  it("links the plain way when the apply switch is off", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    projectConfigDraft.mockResolvedValue(draft({ exists: true, name: "acme" }));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await w.get('[aria-label="Apply .yerd.toml after linking"]').trigger("click");
    expect(w.find('[aria-label="Site name"]').exists()).toBe(true);
    expect(w.find('[aria-label="Serve over HTTPS"]').exists()).toBe(false);
    expect(w.get('[data-testid="project-file-defaults"]').text()).toContain(
      "saved to .yerd.local.toml",
    );
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toEqual({
      name: "app",
      path: "/srv/app",
      php: null,
      secure: null,
      applyProjectFile: false,
      migration: null,
    });
  });

  it("shows no banner for a folder without a .yerd.toml", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="project-file-banner"]').exists()).toBe(false);
    expect(w.find('[aria-label="Site name"]').exists()).toBe(true);
  });

  it("reports an invalid file inline and keeps the plain link available", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    projectConfigDraft.mockRejectedValue(new IpcError("unknown field `phpp`", "project_file_invalid"));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="project-file-error"]').text()).toContain("unknown field `phpp`");
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({ applyProjectFile: false });
  });

  it("ignores other draft failures", async () => {
    projectConfigDraft.mockRejectedValue(new IpcError("no such folder", "invalid_path"));
    const w = mountDialog();
    await pathInput(w).setValue("/nope");
    await flushPromises();
    expect(w.find('[data-testid="project-file-error"]').exists()).toBe(false);
  });

  it("offers another tool's settings and emits their contents with the preview", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const found = preview();
    migrationPreview.mockResolvedValue(found);
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenCalledWith("/srv/app");
    expect(w.get('[data-testid="migration-banner"]').text()).toContain("settings from Herd");
    expect(w.get('[data-testid="project-file-name"]').text()).toBe("shop.test");
    expect(w.find('[aria-label="Serve over HTTPS"]').exists()).toBe(false);
    await w.get('[data-testid="migration-details-toggle"]').trigger("click");
    expect(w.get('[data-testid="migration-contents"]').text()).toContain('php = "8.3"');
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toEqual({
      name: "shop",
      path: "/srv/app",
      php: null,
      secure: null,
      applyProjectFile: false,
      migration: { contents: found.contents, preview: found },
    });
  });

  it("links the plain way with PHP and HTTPS when the import switch is off", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    migrationPreview.mockResolvedValue(preview());
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await w.get('[data-testid="migration-switch"]').trigger("click");
    expect(w.find('[aria-label="Serve over HTTPS"]').exists()).toBe(true);
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({
      name: "app",
      php: "8.3",
      secure: false,
      migration: null,
    });
  });

  it("waits for a tool to be picked when two tools know the folder", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: null, contents: null }))
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "lerd" }));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    const lerd = w.findAll('[role="radio"]').find((r) => r.text() === "Lerd");
    await lerd?.trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/app", "lerd");
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
  });

  it("blocks Link while a re-pick is pending or after it fails", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    let fail = (_e: Error) => undefined as void;
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "herd" }))
      .mockReturnValueOnce(
        new Promise<MigrationPreview>((_resolve, reject) => {
          fail = reject;
        }),
      );
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    await w.get('[data-testid="migration-details-toggle"]').trigger("click");
    const lerd = w.findAll('[role="radio"]').find((r) => r.text() === "Lerd");
    await lerd?.trigger("click");
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/app", "lerd");
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    fail(new Error("refused"));
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")).toBeUndefined();
  });

  it("blocks Link on a pending or failed pick from a notes-only preview until import is off", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    let fail = (_e: Error) => undefined as void;
    migrationPreview
      .mockResolvedValueOnce(
        preview({
          detected: ["herd", "lerd"],
          tool: "herd",
          contents: null,
          unmapped: [{ setting: "integrations", value: "", reason: "no key" }],
        }),
      )
      .mockReturnValueOnce(
        new Promise<MigrationPreview>((_resolve, reject) => {
          fail = reject;
        }),
      );
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    const lerd = w.findAll('[role="radio"]').find((r) => r.text() === "Lerd");
    await lerd?.trigger("click");
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    fail(new Error("refused"));
    await flushPromises();
    expect(w.get('[data-testid="migration-pick-error"]').text()).toContain("refused");
    expect(button(w, "Link site").attributes("disabled")).toBeDefined();
    await w.get('[data-testid="migration-switch"]').trigger("click");
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({ name: "app", migration: null });
  });

  it("gets back to the earlier tool after a failed pick", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const herd = preview({ detected: ["herd", "lerd"], tool: "herd" });
    migrationPreview
      .mockResolvedValueOnce(herd)
      .mockRejectedValueOnce(new Error("refused"))
      .mockResolvedValueOnce(herd);
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await w.get('[data-testid="migration-details-toggle"]').trigger("click");
    await w.findAll('[role="radio"]').find((r) => r.text() === "Lerd")?.trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="migration-pick-error"]').text()).toContain("refused");
    expect(w.find('[data-testid="migration-contents"]').exists()).toBe(false);
    await w.findAll('[role="radio"]').find((r) => r.text() === "Herd")?.trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/app", "herd");
    expect(w.find('[data-testid="migration-pick-error"]').exists()).toBe(false);
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({
      name: "shop",
      migration: { contents: herd.contents, preview: herd },
    });
  });

  it("retries a failed pick", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const lerd = preview({ detected: ["herd", "lerd"], tool: "lerd" });
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "herd" }))
      .mockRejectedValueOnce(new Error("refused"))
      .mockResolvedValueOnce(lerd);
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    await w.get('[data-testid="migration-details-toggle"]').trigger("click");
    await w.findAll('[role="radio"]').find((r) => r.text() === "Lerd")?.trigger("click");
    await flushPromises();
    await w.get('[data-testid="migration-pick-retry"]').trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/app", "lerd");
    expect(button(w, "Link site").attributes("disabled")).toBeUndefined();
  });

  it("links the plain way after a notes-only pick succeeds", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    const notes = { contents: null, unmapped: [{ setting: "integrations", value: "", reason: "no key" }] };
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "herd", ...notes }))
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "lerd", ...notes }));
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    const lerd = w.findAll('[role="radio"]').find((r) => r.text() === "Lerd");
    await lerd?.trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="migration-pick-error"]').exists()).toBe(false);
    expect(w.find('[data-testid="migration-switch"]').exists()).toBe(false);
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({ name: "app", migration: null });
  });

  it("shows the notes and links the plain way when nothing maps to .yerd.toml", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    migrationPreview.mockResolvedValue(
      preview({
        contents: null,
        unmapped: [{ setting: "integrations", value: "", reason: "no key" }],
      }),
    );
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="migration-nothing-to-write"]').exists()).toBe(true);
    expect(w.find('[data-testid="migration-switch"]').exists()).toBe(false);
    expect(w.get('[data-testid="migration-unmapped"]').text()).toContain("integrations");
    expect(w.find('[aria-label="Serve over HTTPS"]').exists()).toBe(true);
    await button(w, "Link site").trigger("click");
    expect(w.emitted("link")?.[0]?.[0]).toMatchObject({ name: "app", php: "8.3", migration: null });
  });

  it("does not look for other tools when the folder has a .yerd.toml", async () => {
    pickDirectory.mockResolvedValue("/srv/app");
    projectConfigDraft.mockResolvedValue(draft({ exists: true, name: "acme" }));
    migrationPreview.mockResolvedValue(preview());
    const w = mountDialog();
    await button(w, "Choose folder").trigger("click");
    await flushPromises();
    expect(migrationPreview).not.toHaveBeenCalled();
    expect(w.find('[data-testid="migration-banner"]').exists()).toBe(false);
  });

  it("stops at the banner when the awaited lookup finds another tool's settings", async () => {
    migrationPreview.mockResolvedValue(preview());
    const w = mountDialog();
    await pathInput(w).setValue("/srv/app");
    await button(w, "Link site").trigger("click");
    await flushPromises();
    expect(w.emitted("link")).toBeUndefined();
    expect(w.find('[data-testid="migration-banner"]').exists()).toBe(true);
  });
});
