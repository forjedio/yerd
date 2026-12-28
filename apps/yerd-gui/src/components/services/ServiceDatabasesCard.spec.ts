import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const client = vi.hoisted(() => ({
  createDatabase: vi.fn(),
  dropDatabase: vi.fn(),
  backupDatabase: vi.fn(),
  restoreDatabase: vi.fn(),
  pickSaveFile: vi.fn(),
  pickOpenFile: vi.fn(),
  importDatabase: vi.fn(),
  pollJobToEnd: vi.fn(),
  jobCancel: vi.fn(),
  listDbSnapshots: vi.fn(),
  createDbSnapshot: vi.fn(),
  restoreDbSnapshot: vi.fn(),
  deleteDbSnapshot: vi.fn(),
  setDbSnapshotKeep: vi.fn(),
  listTools: vi.fn(),
  openAdminer: vi.fn(),
  openInBrowser: vi.fn(),
}));

vi.mock("@/ipc/client", () => ({ IpcError: class IpcError extends Error {}, ...client }));

import ServiceDatabasesCard from "./ServiceDatabasesCard.vue";
import DatabaseSnapshotsDialog from "./DatabaseSnapshotsDialog.vue";
import type { DbJobResult } from "./dbJob";
import { resetResourceCache } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import type { ServiceStatus, ToolStatus } from "@/ipc/types";

const Pass = { template: "<div><slot /></div>" };
const MenuStub = {
  name: "MenuStub",
  props: ["open"],
  emits: ["update:open"],
  template: '<div data-testid="dropdown"><slot /></div>',
};
const ItemStub = {
  props: ["disabled"],
  emits: ["select"],
  template:
    '<div role="menuitem" :data-disabled="disabled ? \'\' : undefined" @click="$emit(\'select\')"><slot /></div>',
};

const mounted: VueWrapper[] = [];

function postgres(overrides: Partial<ServiceStatus> = {}): ServiceStatus {
  return {
    service: "postgres",
    display_name: "PostgreSQL",
    installed_versions: ["18.4"],
    selected_version: "18.4",
    state: "running",
    pid: 1,
    listen: "127.0.0.1:5432",
    port: 5432,
    enabled: true,
    supports_databases: true,
    ...overrides,
  };
}

function clickhouse(): ServiceStatus {
  return postgres({
    service: "clickhouse",
    type_id: "clickhouse",
    display_name: "ClickHouse",
    installed_versions: ["26.8.78.4"],
    selected_version: "26.8.78.4",
    listen: "127.0.0.1:8123",
    port: 8123,
    secondary_port: 9000,
  });
}

const NAMES = ["app", "app_test_1", "app_test_2", "blog", "notes"];

async function mountCard(props: Record<string, unknown> = {}) {
  const w = mount(ServiceDatabasesCard, {
    attachTo: document.body,
    props: { service: postgres(), names: NAMES, loading: false, error: null, connectDb: "app", ...props },
    global: {
      stubs: {
        DropdownMenu: MenuStub,
        DropdownMenuTrigger: Pass,
        DropdownMenuContent: Pass,
        DropdownMenuItem: ItemStub,
        DropdownMenuSeparator: { template: "<hr />" },
        DialogPortal: Pass,
      },
    },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

type Card = Awaited<ReturnType<typeof mountCard>>;

function rows(w: Card): string[] {
  return w.findAll("[data-db]").map((r) => r.attributes("data-db")!);
}

function button(w: Card, text: string) {
  const btn = w.findAll("button").find((b) => b.text().trim() === text);
  if (!btn) throw new Error(`no button "${text}"`);
  return btn;
}

async function openMenu(w: Card, db: string) {
  w.get(`[data-db="${db}"]`).findComponent(MenuStub).vm.$emit("update:open", true);
  await flushPromises();
}

function snapshotCount(w: Card, db: string) {
  return w.find(`[data-db="${db}"] [data-action="snapshots"] [data-testid="snapshot-count"]`);
}

async function menu(w: Card, db: string, action: string) {
  await w.get(`[data-db="${db}"] [data-action="${action}"]`).trigger("click");
  await flushPromises();
}

function toasts() {
  return useToast().toasts.value.map((t) => [t.title, t.detail]);
}

beforeEach(() => {
  for (const fn of Object.values(client)) fn.mockReset().mockResolvedValue(undefined);
  client.listDbSnapshots.mockResolvedValue({ snapshots: [], keep: 10 });
  client.listTools.mockResolvedValue([]);
  resetResourceCache();
  for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
});

function adminer(installed: boolean): ToolStatus {
  return {
    id: "adminer",
    display_name: "Adminer",
    installed,
    version: installed ? "v6.3.2" : null,
    binaries: [],
    web_tool: { domain: "adminer.test", conflict: null },
  };
}

afterEach(() => {
  mounted.forEach((w) => w.unmount());
  mounted.length = 0;
  document.body.innerHTML = "";
});

describe("ServiceDatabasesCard", () => {
  it("folds test copies by default and lists everything with the toggle off", async () => {
    const w = await mountCard();
    expect(rows(w)).toEqual(["app", "blog", "notes"]);
    expect(w.get('[data-db="app"]').text()).toContain("+ 2 test");
    expect(w.get('[data-testid="databases-footer"]').text()).toBe("Showing 3 of 3 · 2 test copies hidden");
    expect(w.get('[data-testid="databases-count"]').text()).toBe("5");

    await w.get('[aria-label="Hide test copies"]').trigger("click");
    expect(rows(w)).toEqual(NAMES);
    expect(w.get('[data-testid="databases-footer"]').text()).toBe("Showing 5 of 5");
  });

  it("filters the rows", async () => {
    const w = await mountCard();
    await w.get('[aria-label="Filter databases"]').setValue("BL");
    expect(rows(w)).toEqual(["blog"]);
    expect(w.get('[data-testid="databases-footer"]').text()).toContain("Showing 1 of 3");
    await w.get('[aria-label="Filter databases"]').setValue("zzz");
    expect(w.text()).toContain('No databases match "zzz".');
  });

  it("validates a new name and creates the database", async () => {
    const w = await mountCard();
    await button(w, "New database").trigger("click");
    const input = w.get('[aria-label="New database name"]');
    await input.setValue("1bad");
    expect(button(w, "Create").attributes("disabled")).toBeDefined();
    expect(w.text()).toContain("Use letters, digits, and underscores");

    await input.setValue("my_app");
    expect(button(w, "Create").attributes("disabled")).toBeUndefined();
    await button(w, "Create").trigger("click");
    await flushPromises();
    expect(client.createDatabase).toHaveBeenCalledWith("postgres", "my_app");
    expect(w.emitted("changed")).toHaveLength(1);
    expect(w.find('[aria-label="New database name"]').exists()).toBe(false);
  });

  it("cancels the create row on Escape without letting it through", async () => {
    const w = await mountCard();
    const outer = vi.fn();
    document.addEventListener("keydown", outer);
    await button(w, "New database").trigger("click");
    await w.get('[aria-label="New database name"]').trigger("keydown", { key: "Escape" });
    document.removeEventListener("keydown", outer);
    expect(w.find('[aria-label="New database name"]').exists()).toBe(false);
    expect(outer).not.toHaveBeenCalled();
  });

  it("confirms a delete in place", async () => {
    const w = await mountCard();
    await menu(w, "blog", "drop");
    const row = w.get('[data-testid="confirm-drop"]');
    expect(row.text()).toContain("Delete blog? This can't be undone.");
    expect(document.activeElement?.textContent?.trim()).toBe("Cancel");

    await button(w, "Cancel").trigger("click");
    expect(w.find('[data-testid="confirm-drop"]').exists()).toBe(false);
    expect(client.dropDatabase).not.toHaveBeenCalled();

    await menu(w, "blog", "drop");
    await button(w, "Delete").trigger("click");
    await flushPromises();
    expect(client.dropDatabase).toHaveBeenCalledWith("postgres", "blog");
    expect(w.emitted("changed")).toHaveLength(1);
  });

  it("cancels a confirm row on Escape without letting it through", async () => {
    const w = await mountCard();
    await menu(w, "blog", "drop");
    const outer = vi.fn();
    document.addEventListener("keydown", outer);
    await w.get('[data-testid="confirm-drop"] button').trigger("keydown", { key: "Escape" });
    document.removeEventListener("keydown", outer);
    expect(w.find('[data-testid="confirm-drop"]').exists()).toBe(false);
    expect(outer).not.toHaveBeenCalled();
  });

  it("restores from a picked file after an amber confirm", async () => {
    const w = await mountCard();
    client.pickOpenFile.mockResolvedValue(null);
    await menu(w, "notes", "restore");
    expect(w.find('[data-testid="confirm-restore"]').exists()).toBe(false);

    client.pickOpenFile.mockResolvedValue("/tmp/dumps/notes-1103.sql");
    await menu(w, "notes", "restore");
    expect(w.get('[data-testid="confirm-restore"]').text()).toContain("Save a snapshot of notes, then drop and recreate it from notes-1103.sql?");
    await button(w, "Restore").trigger("click");
    await flushPromises();
    expect(client.restoreDatabase).toHaveBeenCalledWith("postgres", "notes", "/tmp/dumps/notes-1103.sql");
    expect(w.emitted("changed")).toHaveLength(1);
  });

  it("backs up to the picked path and toasts where it went", async () => {
    const w = await mountCard();
    client.pickSaveFile.mockResolvedValue("/tmp/app.sql");
    await menu(w, "app", "backup");
    expect(client.pickSaveFile).toHaveBeenCalledWith("app.sql");
    expect(client.backupDatabase).toHaveBeenCalledWith("postgres", "app", "/tmp/app.sql");
    expect(toasts()).toContainEqual(["Backed up app", "Saved to /tmp/app.sql"]);
  });

  it("selects a database for Connect by clicking or keying its row, not its menu button", async () => {
    const w = await mountCard();
    const row = w.get('[data-db="blog"] [data-testid="database-row"]');

    await row.trigger("click");
    await row.trigger("keydown", { key: "Enter" });
    await row.trigger("keydown", { key: " " });
    expect(w.emitted("useInConnect")).toEqual([["blog"], ["blog"], ["blog"]]);

    await w.get('[data-db="app"] [aria-label="Actions for app"]').trigger("click");
    expect(w.emitted("useInConnect")).toHaveLength(3);
  });

  it("emits Use in Connect and reports an open row menu as a layer", async () => {
    const w = await mountCard();
    await menu(w, "blog", "use");
    expect(w.emitted("useInConnect")?.[0]).toEqual(["blog"]);

    w.findAllComponents({ name: "MenuStub" })[0]!.vm.$emit("update:open", true);
    await flushPromises();
    const updates = w.emitted("update:layerOpen") ?? [];
    expect(updates[updates.length - 1]).toEqual([true]);
  });

  function lastLayerOpen(w: Card): unknown {
    const updates = w.emitted("update:layerOpen") ?? [];
    return updates[updates.length - 1]?.[0];
  }

  it("hides Open in Adminer until Adminer is installed", async () => {
    client.listTools.mockResolvedValue([adminer(false)]);
    const w = await mountCard();
    expect(w.find('[data-db="blog"] [data-action="adminer"]').exists()).toBe(false);

    resetResourceCache();
    client.listTools.mockResolvedValue([adminer(true)]);
    const installed = await mountCard();
    expect(installed.get('[data-db="blog"] [data-action="adminer"]').text()).toBe("Open in Adminer");
  });

  it("fetches the tool list on mount only while its cache is cold", async () => {
    client.listTools.mockResolvedValue([adminer(true)]);
    await mountCard();
    expect(client.listTools).toHaveBeenCalledTimes(1);

    const again = await mountCard();
    expect(client.listTools).toHaveBeenCalledTimes(1);
    expect(again.get('[data-db="blog"] [data-action="adminer"]').text()).toBe("Open in Adminer");
  });

  it("refreshes a warm tool list when a row menu opens", async () => {
    client.listTools.mockResolvedValue([adminer(true)]);
    await mountCard();
    const w = await mountCard();
    expect(client.listTools).toHaveBeenCalledTimes(1);
    expect(w.find('[data-db="blog"] [data-action="adminer"]').exists()).toBe(true);

    client.listTools.mockResolvedValue([adminer(false)]);
    await openMenu(w, "blog");
    expect(client.listTools).toHaveBeenCalledTimes(2);
    expect(w.find('[data-db="blog"] [data-action="adminer"]').exists()).toBe(false);
  });

  it("opens the row's database in Adminer", async () => {
    client.listTools.mockResolvedValue([adminer(true)]);
    client.openAdminer.mockResolvedValue("http://adminer.test/?yerd_login_token=t");
    const w = await mountCard();
    await menu(w, "blog", "adminer");
    expect(client.openAdminer).toHaveBeenCalledWith("postgres", "blog");
    expect(client.openInBrowser).toHaveBeenCalledWith("http://adminer.test/?yerd_login_token=t");
    expect(toasts()).toEqual([]);
  });

  it("toasts the daemon's reason when Adminer can't be opened", async () => {
    client.listTools.mockResolvedValue([adminer(true)]);
    client.openAdminer.mockRejectedValue(new Error("adminer.test is used by adminer"));
    const w = await mountCard();
    await menu(w, "blog", "adminer");
    expect(client.openInBrowser).not.toHaveBeenCalled();
    expect(toasts()).toEqual([["Couldn't open Adminer", "adminer.test is used by adminer"]]);
  });

  it("drops the layer when an open row menu unmounts with the engine stopping", async () => {
    const w = await mountCard();
    w.findAllComponents({ name: "MenuStub" })[0]!.vm.$emit("update:open", true);
    await flushPromises();
    expect(lastLayerOpen(w)).toBe(true);

    await w.setProps({ service: postgres({ state: "stopped" }), names: null });
    await flushPromises();
    expect(w.findAllComponents({ name: "MenuStub" })).toHaveLength(0);
    expect(lastLayerOpen(w)).toBe(false);
  });

  it("drops the layer when an open row menu's row is filtered out", async () => {
    const w = await mountCard();
    w.findAllComponents({ name: "MenuStub" })[0]!.vm.$emit("update:open", true);
    await flushPromises();
    await w.get('[aria-label="Filter databases"]').setValue("notes");
    await flushPromises();
    expect(lastLayerOpen(w)).toBe(false);
  });

  it("drops the layer when the card unmounts with a menu open", async () => {
    const w = await mountCard();
    w.findAllComponents({ name: "MenuStub" })[0]!.vm.$emit("update:open", true);
    await flushPromises();
    w.unmount();
    mounted.splice(mounted.indexOf(w), 1);
    expect(lastLayerOpen(w)).toBe(false);
  });

  function job(state: string, error: string | null = null) {
    return { type: "job_progress", state, phase: "", log: [], next_cursor: 0, error };
  }

  async function pickImport(w: Card, path = "/tmp/dumps/shop.sql.gz") {
    client.pickOpenFile.mockResolvedValue(path);
    await w.get('[data-testid="databases-import"]').trigger("click");
    await flushPromises();
  }

  it("imports a picked file into the typed database", async () => {
    const w = await mountCard();
    client.importDatabase.mockResolvedValue("j1");
    client.pollJobToEnd.mockResolvedValue(job("succeeded"));
    await pickImport(w);
    const input = w.get<HTMLInputElement>('[aria-label="Database name"]');
    expect(input.element.value).toBe("");
    expect(w.get('[data-testid="import-row"]').text()).toContain("shop.sql.gz");
    expect(w.get('[data-testid="import-go"]').attributes("disabled")).toBeDefined();

    await input.setValue("shop");
    await w.get('[data-testid="import-go"]').trigger("click");
    await flushPromises();
    expect(client.importDatabase).toHaveBeenCalledWith("postgres", "shop", "/tmp/dumps/shop.sql.gz");
    expect(toasts()).toContainEqual(["Imported shop.sql.gz into shop", undefined]);
    expect(w.emitted("changed")).toHaveLength(1);
    expect(w.find('[data-testid="import-row"]').exists()).toBe(false);
  });

  it("shows import progress with Cancel and disables the row actions meanwhile", async () => {
    const w = await mountCard();
    client.importDatabase.mockResolvedValue("j7");
    let finish: (v: unknown) => void = () => {};
    client.pollJobToEnd.mockImplementation((_id: string, onLines: (l: string[]) => void) => {
      onLines(["Read 4.0 MB of 12.0 MB"]);
      return new Promise((resolve) => {
        finish = resolve;
      });
    });
    await pickImport(w);
    await w.get('[aria-label="Database name"]').setValue("shop");
    await w.get('[data-testid="import-go"]').trigger("click");
    await flushPromises();

    expect(w.get('[data-testid="import-progress"]').text()).toContain("Read 4.0 MB of 12.0 MB");
    for (const action of ["backup", "restore", "snapshots", "drop"]) {
      expect(w.get(`[data-db="app"] [data-action="${action}"]`).attributes("data-disabled")).toBeDefined();
    }
    expect(button(w, "New database").attributes("disabled")).toBeDefined();
    expect(w.get('[aria-label="Filter databases"]').attributes("disabled")).toBeDefined();
    expect(w.get('[aria-label="Hide test copies"]').attributes("disabled")).toBeDefined();

    await w.get('[data-testid="import-cancel"]').trigger("click");
    await flushPromises();
    expect(client.jobCancel).toHaveBeenCalledWith("j7");

    finish(job("cancelled"));
    await flushPromises();
    expect(toasts()).toContainEqual(["Import cancelled", undefined]);
    expect(w.get('[data-db="app"] [data-action="backup"]').attributes("data-disabled")).toBeUndefined();
    expect(w.get('[aria-label="Filter databases"]').attributes("disabled")).toBeUndefined();
  });

  it("sends a Cancel pressed while the job is starting once its id arrives", async () => {
    const w = await mountCard();
    let started: (id: string) => void = () => {};
    client.importDatabase.mockImplementation(
      () =>
        new Promise<string>((resolve) => {
          started = resolve;
        }),
    );
    client.pollJobToEnd.mockResolvedValue(job("cancelled"));
    await pickImport(w);
    await w.get('[aria-label="Database name"]').setValue("shop");
    await w.get('[data-testid="import-go"]').trigger("click");
    await flushPromises();

    await w.get('[data-testid="import-cancel"]').trigger("click");
    await flushPromises();
    expect(client.jobCancel).not.toHaveBeenCalled();

    started("j9");
    await flushPromises();
    expect(client.jobCancel).toHaveBeenCalledWith("j9");
    expect(client.jobCancel).toHaveBeenCalledTimes(1);
  });

  function jobWithLog(lines: string[], state: string, error: string | null = null) {
    return (_id: string, onLines: (l: string[]) => void) => {
      onLines(lines);
      return Promise.resolve(job(state, error));
    };
  }

  it("appends a failed job's warnings to its error", async () => {
    const w = await mountCard();
    client.importDatabase.mockResolvedValue("j3");
    client.pollJobToEnd.mockImplementation(
      jobWithLog(["Read 1.0 MB of 2.0 MB", 'warning: "shop" may be partially restored'], "failed", "syntax error"),
    );
    await pickImport(w);
    await w.get('[aria-label="Database name"]').setValue("shop");
    await w.get('[data-testid="import-go"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Couldn't import the file", 'syntax error\n"shop" may be partially restored']);
  });

  it("shows a cancelled import's warnings in the cancel toast", async () => {
    const w = await mountCard();
    client.importDatabase.mockResolvedValue("j4");
    client.pollJobToEnd.mockImplementation(jobWithLog(['warning: "shop" may be partially restored'], "cancelled"));
    await pickImport(w);
    await w.get('[aria-label="Database name"]').setValue("shop");
    await w.get('[data-testid="import-go"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Import cancelled", '"shop" may be partially restored']);
  });

  it("shows a failed job's error in the toast", async () => {
    const w = await mountCard();
    client.importDatabase.mockResolvedValue("j2");
    client.pollJobToEnd.mockResolvedValue(job("failed", "source is not gzip"));
    await pickImport(w);
    await w.get('[aria-label="Database name"]').setValue("shop");
    await w.get('[data-testid="import-go"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Couldn't import the file", "source is not gzip"]);
    expect(w.find('[data-testid="import-row"]').exists()).toBe(true);
  });

  it("opens the snapshots dialog from the row menu", async () => {
    const w = await mountCard();
    await menu(w, "blog", "snapshots");
    await flushPromises();
    expect(w.get('[data-testid="snapshots-title"]').text()).toContain("Snapshots of blog");
    expect(w.find('[data-db="blog"] [data-testid="snapshots-dialog"]').exists()).toBe(false);
    expect(client.listDbSnapshots).toHaveBeenCalledWith("postgres", "blog");

    await w.get('[data-testid="snapshots-close"]').trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(false);
  });

  it("shows the database's snapshot count in its menu once it loads", async () => {
    let finish: (v: unknown) => void = () => {};
    client.listDbSnapshots.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    const w = await mountCard();
    expect(snapshotCount(w, "blog").exists()).toBe(false);
    await openMenu(w, "blog");
    expect(client.listDbSnapshots).toHaveBeenCalledWith("postgres", "blog");
    expect(snapshotCount(w, "blog").exists()).toBe(false);

    finish({ snapshots: [{ id: "20261209T143005000Z", created_at: 1_796_826_605, size_bytes: 1 }], keep: 10 });
    await flushPromises();
    expect(snapshotCount(w, "blog").text()).toBe("1");
    expect(snapshotCount(w, "app").exists()).toBe(false);
  });

  it("shows no snapshot count when the list fails", async () => {
    client.listDbSnapshots.mockRejectedValueOnce(new Error("engine stopped"));
    const w = await mountCard();
    await openMenu(w, "blog");
    expect(snapshotCount(w, "blog").exists()).toBe(false);
  });

  it("refreshes the menu count after a snapshot change in the dialog", async () => {
    const w = await mountCard();
    await openMenu(w, "app");
    expect(snapshotCount(w, "app").text()).toBe("0");

    client.listDbSnapshots.mockResolvedValue({
      snapshots: [{ id: "20261209T143005000Z", created_at: 1_796_826_605, size_bytes: 1 }],
      keep: 10,
    });
    client.createDbSnapshot.mockResolvedValue("j1");
    client.pollJobToEnd.mockResolvedValue(job("succeeded"));
    await menu(w, "app", "snapshots");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(snapshotCount(w, "app").text()).toBe("1");
  });

  it("drops the menu count after a file restore until the menu reopens", async () => {
    const w = await mountCard();
    await openMenu(w, "notes");
    expect(snapshotCount(w, "notes").text()).toBe("0");
    client.pickOpenFile.mockResolvedValue("/tmp/notes.sql");
    await menu(w, "notes", "restore");
    await w.get('[data-testid="confirm-restore"] button:last-child').trigger("click");
    await flushPromises();
    expect(client.restoreDatabase).toHaveBeenCalled();
    expect(snapshotCount(w, "notes").exists()).toBe(false);

    client.listDbSnapshots.mockResolvedValue({
      snapshots: [{ id: "20261209T143005000Z", created_at: 1_796_826_605, size_bytes: 1 }],
      keep: 10,
    });
    await openMenu(w, "notes");
    expect(snapshotCount(w, "notes").text()).toBe("1");
  });

  it("closes the snapshots dialog when the engine stops and keeps it closed on restart", async () => {
    const w = await mountCard();
    await menu(w, "app", "snapshots");
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(true);
    await w.setProps({ service: postgres({ state: "stopped" }) });
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(false);
    await w.setProps({ service: postgres() });
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(false);
  });

  it("keeps the snapshots dialog and its Cancel while a job runs over a stopped engine", async () => {
    let finish: (v: unknown) => void = () => {};
    client.createDbSnapshot.mockResolvedValue("j1");
    client.pollJobToEnd.mockImplementation(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    const w = await mountCard();
    await menu(w, "app", "snapshots");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    await w.setProps({ service: postgres({ state: "stopped" }), names: null });
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(true);
    await w.get('[data-testid="snapshots-cancel"]').trigger("click");
    await flushPromises();
    expect(client.jobCancel).toHaveBeenCalledWith("j1");

    finish(job("cancelled"));
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(false);
  });

  it("closes the snapshots dialog and drops the counts when the service changes", async () => {
    const w = await mountCard();
    await openMenu(w, "app");
    expect(snapshotCount(w, "app").exists()).toBe(true);
    await menu(w, "app", "snapshots");
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(true);
    await w.setProps({ service: postgres({ service: "mysql", display_name: "MySQL" }) });
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(false);
    expect(snapshotCount(w, "app").exists()).toBe(false);
  });

  it("keeps the snapshots dialog on its own service while a job runs across a switch", async () => {
    let finish: (v: unknown) => void = () => {};
    client.createDbSnapshot.mockResolvedValue("j1");
    client.pollJobToEnd.mockImplementation(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    const w = await mountCard();
    await menu(w, "app", "snapshots");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(client.createDbSnapshot).toHaveBeenCalledWith("postgres", "app", undefined);

    await w.setProps({ service: postgres({ service: "mysql", display_name: "MySQL" }) });
    await flushPromises();
    expect(w.findComponent(DatabaseSnapshotsDialog).props("service")).toBe("postgres");
    await w.get('[data-testid="snapshots-cancel"]').trigger("click");
    await flushPromises();
    expect(client.jobCancel).toHaveBeenCalledWith("j1");

    finish(job("cancelled"));
    await flushPromises();
    expect(w.find('[data-testid="snapshots-dialog"]').exists()).toBe(false);
    expect(client.listDbSnapshots).not.toHaveBeenCalledWith("mysql", "app");
  });

  it("drops a pending restore confirm when the service changes", async () => {
    client.pickOpenFile.mockResolvedValue("/tmp/notes.sql");
    const w = await mountCard();
    await menu(w, "notes", "restore");
    expect(w.find('[data-testid="confirm-restore"]').exists()).toBe(true);
    await w.setProps({ service: postgres({ service: "mysql", display_name: "MySQL" }) });
    await flushPromises();
    expect(w.find('[data-testid="confirm-restore"]').exists()).toBe(false);
    expect(client.restoreDatabase).not.toHaveBeenCalled();
  });

  it("locks the open snapshots dialog while a row action is busy", async () => {
    const w = await mountCard();
    await menu(w, "app", "snapshots");
    await flushPromises();
    const take = () => w.get('[data-testid="snapshots-take"]');
    expect(take().attributes("disabled")).toBeUndefined();

    let finish: () => void = () => {};
    client.backupDatabase.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          finish = resolve;
        }),
    );
    client.pickSaveFile.mockResolvedValue("/tmp/app.sql");
    await menu(w, "app", "backup");
    await flushPromises();
    expect(take().attributes("disabled")).toBeDefined();
    expect(w.find('[data-testid="snapshots-progress"]').exists()).toBe(false);

    finish();
    await flushPromises();
    expect(take().attributes("disabled")).toBeUndefined();
  });

  it("starts only one job when runJob is called twice", async () => {
    const w = await mountCard();
    await menu(w, "app", "snapshots");
    await flushPromises();
    let finish: (v: unknown) => void = () => {};
    client.pollJobToEnd.mockImplementation(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    const runJob = w.findComponent(DatabaseSnapshotsDialog).props("runJob") as (
      start: () => Promise<string>,
    ) => Promise<DbJobResult>;
    const start = vi.fn(async () => "j9");
    const first = runJob(start);
    await flushPromises();
    await expect(runJob(start)).resolves.toEqual({ state: "running", warnings: [] });
    expect(start).toHaveBeenCalledTimes(1);
    finish(job("succeeded"));
    await expect(first).resolves.toEqual({ state: "succeeded", warnings: [] });
  });

  it("asks to start a stopped engine and disables New database", async () => {
    const w = await mountCard({ service: postgres({ state: "stopped" }), names: null });
    expect(w.text()).toContain("Start PostgreSQL to see its databases.");
    expect(button(w, "New database").attributes("disabled")).toBeDefined();
  });
});

describe("ServiceDatabasesCard for ClickHouse", () => {
  it("keeps backup, restore and snapshots but drops Import and Adminer", async () => {
    client.listTools.mockResolvedValue([adminer(true)]);
    const w = await mountCard({ service: clickhouse(), names: ["app", "default"] });
    expect(w.find('[data-testid="databases-import"]').exists()).toBe(false);
    for (const action of ["backup", "restore", "snapshots", "drop"]) {
      expect(w.find(`[data-db="app"] [data-action="${action}"]`).exists()).toBe(true);
    }
    expect(w.find('[data-db="app"] [data-action="adminer"]').exists()).toBe(false);
  });

  it("disables drop and restore for default only", async () => {
    const w = await mountCard({ service: clickhouse(), names: ["app", "default"] });
    for (const action of ["drop", "restore"]) {
      const item = w.get(`[data-db="default"] [data-action="${action}"]`);
      expect(item.attributes("data-disabled")).toBeDefined();
      expect(item.attributes("title")).toBe(
        "ClickHouse's default database can't be deleted or restored into. Restore into a new database instead.",
      );
      expect(w.get(`[data-db="app"] [data-action="${action}"]`).attributes("data-disabled")).toBeUndefined();
    }
    expect(w.get('[data-db="default"] [data-action="backup"]').attributes("data-disabled")).toBeUndefined();
    expect(w.get('[data-db="default"] [data-action="snapshots"]').attributes("data-disabled")).toBeUndefined();
  });

  it("suggests a .zip backup file", async () => {
    const w = await mountCard({ service: clickhouse(), names: ["app", "default"] });
    client.pickSaveFile.mockResolvedValue("/tmp/app.zip");
    await menu(w, "app", "backup");
    expect(client.pickSaveFile).toHaveBeenCalledWith("app.zip");
    expect(client.backupDatabase).toHaveBeenCalledWith("clickhouse", "app", "/tmp/app.zip");
  });

  it("opens the snapshots dialog for default with Restore disabled", async () => {
    client.listDbSnapshots.mockResolvedValue({
      snapshots: [{ id: "20261209T143005000Z", created_at: 1_796_826_605, size_bytes: 512 }],
      keep: 10,
    });
    const w = await mountCard({ service: clickhouse(), names: ["app", "default"] });
    await menu(w, "default", "snapshots");
    await flushPromises();
    expect(w.get('[data-action="restore-snapshot"]').attributes("disabled")).toBeDefined();
  });
});
