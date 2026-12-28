import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const client = vi.hoisted(() => ({
  listDbSnapshots: vi.fn(),
  createDbSnapshot: vi.fn(),
  restoreDbSnapshot: vi.fn(),
  deleteDbSnapshot: vi.fn(),
  setDbSnapshotKeep: vi.fn(),
}));

vi.mock("@/ipc/client", () => ({ IpcError: class IpcError extends Error {}, ...client }));

import DatabaseSnapshotsDialog from "./DatabaseSnapshotsDialog.vue";
import { useToast } from "@/composables/useToast";
import type { DbJobResult } from "./dbJob";
import type { DbSnapshotSummary } from "@/ipc/types";

const SNAPSHOTS: DbSnapshotSummary[] = [
  { id: "20261209T143005000Z-before", name: "before", created_at: 1_796_826_605, size_bytes: 2_400_000 },
  { id: "20261208T090000000Z", created_at: 1_796_720_400, size_bytes: 512 },
];

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

async function mountDialog(props: Record<string, unknown> = {}) {
  const runJob = vi.fn(async (start: () => Promise<string>): Promise<DbJobResult> => {
    await start();
    return { state: "succeeded", warnings: [] };
  });
  const w = mount(DatabaseSnapshotsDialog, {
    attachTo: document.body,
    props: { service: "mysql", db: "app", jobRunning: false, locked: false, jobDetail: "", runJob, ...props },
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  await flushPromises();
  return { w, runJob };
}

function toasts() {
  return useToast().toasts.value.map((t) => [t.title, t.detail]);
}

beforeEach(() => {
  for (const fn of Object.values(client)) fn.mockReset().mockResolvedValue(undefined);
  client.listDbSnapshots.mockResolvedValue({ snapshots: SNAPSHOTS, keep: 10 });
  client.createDbSnapshot.mockResolvedValue("j1");
  client.restoreDbSnapshot.mockResolvedValue("j2");
  for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
});

afterEach(() => {
  mounted.forEach((w) => w.unmount());
  mounted.length = 0;
  document.body.innerHTML = "";
});

describe("DatabaseSnapshotsDialog", () => {
  it("lists the snapshots with their name or id and size", async () => {
    const { w } = await mountDialog();
    expect(client.listDbSnapshots).toHaveBeenCalledWith("mysql", "app");
    const rows = w.findAll("[data-snapshot]");
    expect(rows.map((r) => r.attributes("data-snapshot"))).toEqual([
      "20261209T143005000Z-before",
      "20261208T090000000Z",
    ]);
    expect(rows[0]!.text()).toContain("before");
    expect(rows[0]!.text()).toContain("2.4 MB");
    expect(rows[1]!.text()).toContain("20261208T090000000Z");
    expect(rows[1]!.text()).toContain("512 B");
    expect(w.get<HTMLInputElement>('[data-testid="snapshots-keep"]').element.value).toBe("10");
  });

  it("disables Restore when the database can't be restored into", async () => {
    const blocked = await mountDialog({ service: "clickhouse", db: "default", restoreBlocked: true });
    const restore = blocked.w.findAll('[data-action="restore-snapshot"]');
    expect(restore).toHaveLength(2);
    for (const btn of restore) {
      expect(btn.attributes("disabled")).toBeDefined();
      expect(btn.attributes("title")).toBe(
        "ClickHouse's default database can't be deleted or restored into. Restore into a new database instead.",
      );
    }
    expect(blocked.w.get('[data-action="delete-snapshot"]').attributes("disabled")).toBeUndefined();

    const open = await mountDialog({ service: "clickhouse", db: "app", restoreBlocked: false });
    expect(open.w.get('[data-action="restore-snapshot"]').attributes("disabled")).toBeUndefined();
  });

  it("shows the empty state", async () => {
    client.listDbSnapshots.mockResolvedValue({ snapshots: [], keep: 10 });
    const { w } = await mountDialog();
    expect(w.text()).toContain("No snapshots yet.");
  });

  it("takes an unnamed snapshot and re-lists", async () => {
    const { w, runJob } = await mountDialog();
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(runJob).toHaveBeenCalledTimes(1);
    expect(client.createDbSnapshot).toHaveBeenCalledWith("mysql", "app", undefined);
    expect(client.listDbSnapshots).toHaveBeenCalledTimes(2);
    expect(toasts()).toContainEqual(["Took a snapshot of app", undefined]);
  });

  it("takes a named snapshot", async () => {
    const { w } = await mountDialog();
    await w.get('[aria-label="Snapshot name"]').setValue(" before-upgrade ");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(client.createDbSnapshot).toHaveBeenCalledWith("mysql", "app", "before-upgrade");
    expect(w.get<HTMLInputElement>('[aria-label="Snapshot name"]').element.value).toBe("");
  });

  it("shows the daemon's error when a snapshot fails", async () => {
    const IpcError = (await import("@/ipc/client")).IpcError;
    const { w } = await mountDialog({
      runJob: vi.fn().mockRejectedValue(new IpcError("invalid snapshot name")),
    });
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Couldn't take the snapshot", "invalid snapshot name"]);
  });

  it("restores only after the in-row confirm", async () => {
    const { w, runJob } = await mountDialog();
    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    expect(runJob).not.toHaveBeenCalled();
    expect(w.get('[data-testid="confirm-snapshot-restore"]').text()).toContain(
      "Save a snapshot of app, then drop and recreate it from 20261208T090000000Z?",
    );

    await w.get('[data-testid="confirm-snapshot-restore-go"]').trigger("click");
    await flushPromises();
    expect(client.restoreDbSnapshot).toHaveBeenCalledWith("mysql", "app", "20261208T090000000Z");
    expect(w.emitted("changed")).toHaveLength(1);
  });

  it("reloads the list after a restore, which saved a safety snapshot", async () => {
    const { w } = await mountDialog();
    const safety = { id: "20261209T150000000Z", created_at: 1_796_828_400, size_bytes: 900 };
    client.listDbSnapshots.mockResolvedValue({ snapshots: [safety, ...SNAPSHOTS], keep: 10 });
    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-restore-go"]').trigger("click");
    await flushPromises();
    expect(client.listDbSnapshots).toHaveBeenCalledTimes(2);
    expect(w.findAll("[data-snapshot]").map((r) => r.attributes("data-snapshot"))).toEqual([
      safety.id,
      ...SNAPSHOTS.map((s) => s.id),
    ]);
    expect(w.emitted("loaded")).toEqual([[2], [3]]);
  });

  it("shows a successful restore's warnings in its toast", async () => {
    const { w, runJob } = await mountDialog();
    runJob.mockResolvedValueOnce({ state: "succeeded", warnings: ["could not prune old snapshots"] });
    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-restore-go"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Restored app from 20261208T090000000Z", "could not prune old snapshots"]);
  });

  it("backs out of the restore confirm on Cancel", async () => {
    const { w, runJob } = await mountDialog();
    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    const cancel = w.findAll('[data-testid="confirm-snapshot-restore"] button')[0]!;
    await cancel.trigger("click");
    expect(w.find('[data-testid="confirm-snapshot-restore"]').exists()).toBe(false);
    expect(runJob).not.toHaveBeenCalled();
  });

  it("asks before deleting a snapshot, then deletes and re-lists", async () => {
    const { w } = await mountDialog();
    await w.get('[data-snapshot="20261209T143005000Z-before"] [data-action="delete-snapshot"]').trigger("click");
    await flushPromises();
    expect(client.deleteDbSnapshot).not.toHaveBeenCalled();
    expect(w.get('[data-testid="confirm-snapshot-delete"]').text()).toContain("Delete snapshot before?");

    await w.get('[data-testid="confirm-snapshot-delete-go"]').trigger("click");
    await flushPromises();
    expect(client.deleteDbSnapshot).toHaveBeenCalledWith("mysql", "app", "20261209T143005000Z-before");
    expect(client.listDbSnapshots).toHaveBeenCalledTimes(2);
    expect(w.find('[data-testid="confirm-snapshot-delete"]').exists()).toBe(false);
  });

  it("deletes nothing when the delete confirm is cancelled", async () => {
    const { w } = await mountDialog();
    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="delete-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-delete-cancel"]').trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="confirm-snapshot-delete"]').exists()).toBe(false);
    expect(client.deleteDbSnapshot).not.toHaveBeenCalled();
  });

  it("shows a successful snapshot's warnings in its toast", async () => {
    const { w, runJob } = await mountDialog();
    runJob.mockResolvedValueOnce({ state: "succeeded", warnings: ["could not prune 1 old snapshot"] });
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Took a snapshot of app", "could not prune 1 old snapshot"]);
  });

  it("keeps the keep-count disabled until the list has loaded", async () => {
    let finish: (v: unknown) => void = () => {};
    client.listDbSnapshots.mockImplementation(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    const { w } = await mountDialog();
    const keep = w.get<HTMLInputElement>('[data-testid="snapshots-keep"]');
    expect(keep.attributes("disabled")).toBeDefined();
    finish({ snapshots: SNAPSHOTS, keep: 12 });
    await flushPromises();
    expect(keep.attributes("disabled")).toBeUndefined();
    expect(keep.element.value).toBe("12");
  });

  it("ignores the keep-count of a list reply when a save finishes while it is in flight", async () => {
    const { w } = await mountDialog();
    let slow: (v: unknown) => void = () => {};
    client.listDbSnapshots.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          slow = resolve;
        }),
    );
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    const keep = w.get<HTMLInputElement>('[data-testid="snapshots-keep"]');
    await keep.setValue("7");
    await keep.trigger("change");
    await flushPromises();
    expect(client.setDbSnapshotKeep).toHaveBeenCalledWith(7);

    slow({ snapshots: SNAPSHOTS, keep: 10 });
    await flushPromises();
    expect(keep.element.value).toBe("7");
  });

  it("drops a list reply that a newer load has overtaken", async () => {
    let first: (v: unknown) => void = () => {};
    client.listDbSnapshots.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          first = resolve;
        }),
    );
    const { w } = await mountDialog();
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(w.findAll("[data-snapshot]").length).toBe(SNAPSHOTS.length);

    first({ snapshots: [], keep: 10 });
    await flushPromises();
    expect(w.findAll("[data-snapshot]").length).toBe(SNAPSHOTS.length);
  });

  it("keeps the keep-count disabled when the list fails to load", async () => {
    client.listDbSnapshots.mockRejectedValue(new Error("cannot read snapshots"));
    const { w } = await mountDialog();
    expect(w.text()).toContain("cannot read snapshots");
    expect(w.get('[data-testid="snapshots-keep"]').attributes("disabled")).toBeDefined();
  });

  it("ignores the keep-count of a list sent while a save was in flight", async () => {
    const { w } = await mountDialog();
    let saved: () => void = () => {};
    client.setDbSnapshotKeep.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          saved = resolve;
        }),
    );
    let listed: (v: unknown) => void = () => {};
    client.listDbSnapshots.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          listed = resolve;
        }),
    );
    const keep = w.get<HTMLInputElement>('[data-testid="snapshots-keep"]');
    await keep.setValue("7");
    await keep.trigger("change");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();

    saved();
    await flushPromises();
    listed({ snapshots: SNAPSHOTS, keep: 10 });
    await flushPromises();
    expect(keep.element.value).toBe("7");
  });

  it("keeps an unsaved keep-count edit when the list refreshes", async () => {
    const { w } = await mountDialog();
    const keep = w.get<HTMLInputElement>('[data-testid="snapshots-keep"]');
    keep.element.value = "7";
    await keep.trigger("input");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(client.listDbSnapshots).toHaveBeenCalledTimes(2);
    expect(keep.element.value).toBe("7");
  });

  it("disables the keep-count while a save is in flight and keeps the saved value", async () => {
    const { w } = await mountDialog();
    let finish: () => void = () => {};
    client.setDbSnapshotKeep.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          finish = resolve;
        }),
    );
    const keep = w.get<HTMLInputElement>('[data-testid="snapshots-keep"]');
    await keep.setValue("5");
    await keep.trigger("change");
    await flushPromises();
    expect(keep.attributes("disabled")).toBeDefined();

    await keep.trigger("change");
    expect(client.setDbSnapshotKeep).toHaveBeenCalledTimes(1);

    finish();
    await flushPromises();
    expect(keep.attributes("disabled")).toBeUndefined();
    expect(keep.element.value).toBe("5");
  });

  it("saves the keep-count on change and ignores values below 1", async () => {
    const { w } = await mountDialog();
    const keep = w.get('[data-testid="snapshots-keep"]');
    await keep.setValue("5");
    await keep.trigger("change");
    await flushPromises();
    expect(client.setDbSnapshotKeep).toHaveBeenCalledWith(5);

    await keep.setValue("0");
    await keep.trigger("change");
    await flushPromises();
    expect(client.setDbSnapshotKeep).toHaveBeenCalledTimes(1);
    expect(w.get<HTMLInputElement>('[data-testid="snapshots-keep"]').element.value).toBe("5");
  });

  it("shows job progress with Cancel and disables the actions while a job runs", async () => {
    const { w } = await mountDialog({ jobRunning: true, locked: true, jobDetail: "Wrote 8.0 MB" });
    expect(w.get('[data-testid="snapshots-progress"]').text()).toContain("Wrote 8.0 MB");
    expect(w.get('[data-testid="snapshots-take"]').attributes("disabled")).toBeDefined();
    expect(
      w.get('[data-snapshot="20261208T090000000Z"] [data-action="delete-snapshot"]').attributes("disabled"),
    ).toBeDefined();
    expect(w.get('[data-testid="snapshots-close"]').attributes("disabled")).toBeDefined();

    await w.get('[data-testid="snapshots-cancel"]').trigger("click");
    expect(w.emitted("cancel")).toHaveLength(1);
  });

  it("can't be closed while a job runs", async () => {
    const { w } = await mountDialog({ jobRunning: true, locked: true });
    expect(w.findComponent({ name: "DialogFrame" }).props("locked")).toBe(true);
    const close = w.get('[data-testid="dialog-close"]');
    expect(close.attributes("disabled")).toBeDefined();
    await close.trigger("click");
    await w.get('[data-testid="snapshots-close"]').trigger("click");
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await flushPromises();
    expect(w.emitted("update:open")).toBeUndefined();

    await w.setProps({ jobRunning: false, locked: false });
    await w.get('[data-testid="snapshots-close"]').trigger("click");
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("backs out of an open confirm on Escape without closing", async () => {
    const { w } = await mountDialog();
    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="delete-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-delete"]').trigger("keydown", { key: "Escape" });
    expect(w.find('[data-testid="confirm-snapshot-delete"]').exists()).toBe(false);
    expect(w.emitted("update:open")).toBeUndefined();
  });

  it("starts only one snapshot job when Take is triggered twice", async () => {
    let finish: (r: DbJobResult) => void = () => {};
    const runJob = vi.fn(async (start: () => Promise<string>): Promise<DbJobResult> => {
      await start();
      return new Promise<DbJobResult>((resolve) => {
        finish = resolve;
      });
    });
    const { w } = await mountDialog({ runJob });
    const vm = w.vm as unknown as { take: () => Promise<void> };
    const first = vm.take();
    const second = vm.take();
    await flushPromises();
    expect(runJob).toHaveBeenCalledTimes(1);
    expect(client.createDbSnapshot).toHaveBeenCalledTimes(1);
    finish({ state: "succeeded", warnings: [] });
    await Promise.all([first, second]);
  });

  it("shows a cancelled job's warnings in the cancel toast", async () => {
    const warning = '"app" may be partially restored';
    const runJob = vi.fn(async (start: () => Promise<string>): Promise<DbJobResult> => {
      await start();
      return { state: "cancelled", warnings: [warning] };
    });
    const { w } = await mountDialog({ runJob });
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Snapshot job cancelled", warning]);

    await w.get('[data-snapshot="20261208T090000000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-restore-go"]').trigger("click");
    await flushPromises();
    expect(toasts().filter(([title]) => title === "Snapshot job cancelled")).toEqual([
      ["Snapshot job cancelled", warning],
      ["Snapshot job cancelled", warning],
    ]);
  });

  it("disables the actions while locked by the card without showing job progress", async () => {
    const { w, runJob } = await mountDialog({ locked: true });
    expect(w.find('[data-testid="snapshots-progress"]').exists()).toBe(false);
    expect(w.get('[data-testid="snapshots-take"]').attributes("disabled")).toBeDefined();
    for (const action of ["restore-snapshot", "delete-snapshot"]) {
      expect(
        w.get(`[data-snapshot="20261208T090000000Z"] [data-action="${action}"]`).attributes("disabled"),
      ).toBeDefined();
    }
    expect(w.get('[data-testid="snapshots-close"]').attributes("disabled")).toBeUndefined();
    expect(w.findComponent({ name: "DialogFrame" }).props("locked")).toBe(false);

    await w.get('[aria-label="Snapshot name"]').trigger("keydown", { key: "Enter" });
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(runJob).not.toHaveBeenCalled();
    expect(client.createDbSnapshot).not.toHaveBeenCalled();

    const vm = w.vm as unknown as {
      take: () => Promise<void>;
      restore: (id: string) => Promise<void>;
      remove: (id: string) => Promise<void>;
    };
    await vm.take();
    await vm.restore("20261208T090000000Z");
    await vm.remove("20261208T090000000Z");
    await flushPromises();
    expect(runJob).not.toHaveBeenCalled();
    expect(client.deleteDbSnapshot).not.toHaveBeenCalled();
  });
});
