import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const migrationPreview = vi.fn();
vi.mock("@/ipc/client", () => ({
  migrationPreview: (...args: unknown[]) => migrationPreview(...args),
}));

import type { MigrationPreview, SiteEntry } from "@/ipc/types";

import ImportSettingsDialog from "./ImportSettingsDialog.vue";

const site: SiteEntry = {
  name: "acme",
  document_root: "/srv/acme",
  php: "8.4",
  secure: false,
  kind: "parked",
};

function preview(overrides: Partial<MigrationPreview> = {}): MigrationPreview {
  return {
    file: "/srv/acme/.yerd.toml",
    project_file_exists: false,
    site: "acme",
    detected: ["lerd"],
    tool: "lerd",
    contents: 'php = "8.3"\n',
    unmapped: [],
    processes: [],
    processes_digest: null,
    processes_trusted: false,
    ...overrides,
  };
}

function mountDialog() {
  return mount(ImportSettingsDialog, {
    props: { open: true, site },
    global: { stubs: { teleport: true, DialogPortal: { template: "<div><slot /></div>" } } },
  });
}

beforeEach(() => {
  migrationPreview.mockReset();
});

describe("ImportSettingsDialog", () => {
  it("previews the site's folder and emits the accepted file", async () => {
    const found = preview();
    migrationPreview.mockResolvedValue(found);
    const w = mountDialog();
    await flushPromises();
    expect(migrationPreview).toHaveBeenCalledWith("/srv/acme", undefined);
    expect(w.get('[data-testid="migration-contents"]').text()).toContain('php = "8.3"');
    await w.get('[data-testid="import-accept"]').trigger("click");
    expect(w.emitted("import")?.[0]).toEqual([site, { contents: found.contents, preview: found }]);
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("re-requests the preview for a picked tool", async () => {
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: null, contents: null }))
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "herd" }));
    const w = mountDialog();
    await flushPromises();
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeDefined();
    const herd = w.findAll('[role="radio"]').find((r) => r.text() === "Herd");
    await herd?.trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/acme", "herd");
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeUndefined();
  });

  it("blocks the import when a re-pick fails", async () => {
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "lerd" }))
      .mockRejectedValueOnce(new Error("refused"));
    const w = mountDialog();
    await flushPromises();
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeUndefined();
    const herd = w.findAll('[role="radio"]').find((r) => r.text() === "Herd");
    await herd?.trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="import-error"]').text()).toContain("refused");
    expect(w.findAll('[role="radio"]').map((r) => r.text())).toEqual(["Herd", "Lerd"]);
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeDefined();
    await w.get('[data-testid="import-accept"]').trigger("click");
    expect(w.emitted("import")).toBeUndefined();
  });

  it("gets back to the earlier tool after a failed pick", async () => {
    const lerd = preview({ detected: ["herd", "lerd"], tool: "lerd" });
    migrationPreview
      .mockResolvedValueOnce(lerd)
      .mockRejectedValueOnce(new Error("refused"))
      .mockResolvedValueOnce(lerd);
    const w = mountDialog();
    await flushPromises();
    await w.findAll('[role="radio"]').find((r) => r.text() === "Herd")?.trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="migration-contents"]').exists()).toBe(false);
    await w.findAll('[role="radio"]').find((r) => r.text() === "Lerd")?.trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/acme", "lerd");
    expect(w.find('[data-testid="import-error"]').exists()).toBe(false);
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeUndefined();
    await w.get('[data-testid="import-accept"]').trigger("click");
    expect(w.emitted("import")?.[0]).toEqual([site, { contents: lerd.contents, preview: lerd }]);
  });

  it("retries the last request from the error banner", async () => {
    const herd = preview({ detected: ["herd", "lerd"], tool: "herd" });
    migrationPreview
      .mockResolvedValueOnce(preview({ detected: ["herd", "lerd"], tool: "lerd" }))
      .mockRejectedValueOnce(new Error("refused"))
      .mockResolvedValueOnce(herd);
    const w = mountDialog();
    await flushPromises();
    const pick = w.findAll('[role="radio"]').find((r) => r.text() === "Herd");
    await pick?.trigger("click");
    await flushPromises();
    await w.get('[data-testid="import-retry"]').trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/acme", "herd");
    expect(w.find('[data-testid="import-error"]').exists()).toBe(false);
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeUndefined();
    await w.get('[data-testid="import-accept"]').trigger("click");
    expect(w.emitted("import")?.[0]).toEqual([site, { contents: herd.contents, preview: herd }]);
  });

  it("refuses to import over an existing .yerd.toml", async () => {
    migrationPreview.mockResolvedValue(preview({ project_file_exists: true, contents: null }));
    const w = mountDialog();
    await flushPromises();
    expect(w.find('[data-testid="import-has-file"]').exists()).toBe(true);
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeDefined();
  });

  it("shows the notes and offers no import when nothing maps to .yerd.toml", async () => {
    migrationPreview.mockResolvedValue(
      preview({ contents: null, unmapped: [{ setting: "integrations", value: "", reason: "no key" }] }),
    );
    const w = mountDialog();
    await flushPromises();
    expect(w.find('[data-testid="import-nothing-to-write"]').exists()).toBe(true);
    expect(w.get('[data-testid="migration-unmapped"]').text()).toContain("integrations");
    expect(w.get('[data-testid="import-accept"]').attributes("disabled")).toBeDefined();
  });

  it("shows a failed preview", async () => {
    migrationPreview.mockRejectedValue(new Error("refused"));
    const w = mountDialog();
    await flushPromises();
    expect(w.get('[data-testid="import-error"]').text()).toContain("refused");
    migrationPreview.mockResolvedValue(preview());
    await w.get('[data-testid="import-retry"]').trigger("click");
    await flushPromises();
    expect(migrationPreview).toHaveBeenLastCalledWith("/srv/acme", undefined);
    expect(w.find('[data-testid="import-error"]').exists()).toBe(false);
  });
});
