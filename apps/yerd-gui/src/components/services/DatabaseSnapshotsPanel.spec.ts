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

import DatabaseSnapshotsPanel from "./DatabaseSnapshotsPanel.vue";
import { useToast } from "@/composables/useToast";
import type { DbJobResult } from "./dbJob";
import type { DbSnapshotSummary } from "@/ipc/types";

const SNAPSHOTS: DbSnapshotSummary[] = [
  { id: "20261209T143005Z-before", name: "before", created_at: 1_796_826_605, size_bytes: 2_400_000 },
  { id: "20261208T090000Z", created_at: 1_796_720_400, size_bytes: 512 },
];

const mounted: VueWrapper[] = [];

async function mountPanel(props: Record<string, unknown> = {}) {
  const runJob = vi.fn(async (start: () => Promise<string>): Promise<DbJobResult> => {
    await start();
    return { state: "succeeded", warnings: [] };
  });
  const w = mount(DatabaseSnapshotsPanel, {
    attachTo: document.body,
    props: { service: "mysql", db: "app", jobRunning: false, locked: false, jobDetail: "", runJob, ...props },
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

describe("DatabaseSnapshotsPanel", () => {
  it("lists the snapshots with their name or id and size", async () => {
    const { w } = await mountPanel();
    expect(client.listDbSnapshots).toHaveBeenCalledWith("mysql", "app");
    const rows = w.findAll("[data-snapshot]");
    expect(rows.map((r) => r.attributes("data-snapshot"))).toEqual([
      "20261209T143005Z-before",
      "20261208T090000Z",
    ]);
    expect(rows[0]!.text()).toContain("before");
    expect(rows[0]!.text()).toContain("2.4 MB");
    expect(rows[1]!.text()).toContain("20261208T090000Z");
    expect(rows[1]!.text()).toContain("512 B");
    expect(w.get<HTMLInputElement>('[data-testid="snapshots-keep"]').element.value).toBe("10");
  });

  it("shows the empty state", async () => {
    client.listDbSnapshots.mockResolvedValue({ snapshots: [], keep: 10 });
    const { w } = await mountPanel();
    expect(w.text()).toContain("No snapshots yet.");
  });

  it("takes an unnamed snapshot and re-lists", async () => {
    const { w, runJob } = await mountPanel();
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(runJob).toHaveBeenCalledTimes(1);
    expect(client.createDbSnapshot).toHaveBeenCalledWith("mysql", "app", undefined);
    expect(client.listDbSnapshots).toHaveBeenCalledTimes(2);
    expect(toasts()).toContainEqual(["Took a snapshot of app", undefined]);
  });

  it("takes a named snapshot", async () => {
    const { w } = await mountPanel();
    await w.get('[aria-label="Snapshot name"]').setValue(" before-upgrade ");
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(client.createDbSnapshot).toHaveBeenCalledWith("mysql", "app", "before-upgrade");
    expect(w.get<HTMLInputElement>('[aria-label="Snapshot name"]').element.value).toBe("");
  });

  it("shows the daemon's error when a snapshot fails", async () => {
    const IpcError = (await import("@/ipc/client")).IpcError;
    const { w } = await mountPanel({
      runJob: vi.fn().mockRejectedValue(new IpcError("invalid snapshot name")),
    });
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Couldn't take the snapshot", "invalid snapshot name"]);
  });

  it("restores only after the in-row confirm", async () => {
    const { w, runJob } = await mountPanel();
    await w.get('[data-snapshot="20261208T090000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    expect(runJob).not.toHaveBeenCalled();
    expect(w.get('[data-testid="confirm-snapshot-restore"]').text()).toContain(
      "Drop and recreate app from 20261208T090000Z?",
    );

    await w.get('[data-testid="confirm-snapshot-restore-go"]').trigger("click");
    await flushPromises();
    expect(client.restoreDbSnapshot).toHaveBeenCalledWith("mysql", "app", "20261208T090000Z");
    expect(w.emitted("changed")).toHaveLength(1);
  });

  it("backs out of the restore confirm on Cancel", async () => {
    const { w, runJob } = await mountPanel();
    await w.get('[data-snapshot="20261208T090000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    const cancel = w.findAll('[data-testid="confirm-snapshot-restore"] button')[0]!;
    await cancel.trigger("click");
    expect(w.find('[data-testid="confirm-snapshot-restore"]').exists()).toBe(false);
    expect(runJob).not.toHaveBeenCalled();
  });

  it("asks before deleting a snapshot, then deletes and re-lists", async () => {
    const { w } = await mountPanel();
    await w.get('[data-snapshot="20261209T143005Z-before"] [data-action="delete-snapshot"]').trigger("click");
    await flushPromises();
    expect(client.deleteDbSnapshot).not.toHaveBeenCalled();
    expect(w.get('[data-testid="confirm-snapshot-delete"]').text()).toContain("Delete snapshot before?");

    await w.get('[data-testid="confirm-snapshot-delete-go"]').trigger("click");
    await flushPromises();
    expect(client.deleteDbSnapshot).toHaveBeenCalledWith("mysql", "app", "20261209T143005Z-before");
    expect(client.listDbSnapshots).toHaveBeenCalledTimes(2);
    expect(w.find('[data-testid="confirm-snapshot-delete"]').exists()).toBe(false);
  });

  it("deletes nothing when the delete confirm is cancelled", async () => {
    const { w } = await mountPanel();
    await w.get('[data-snapshot="20261208T090000Z"] [data-action="delete-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-delete-cancel"]').trigger("click");
    await flushPromises();
    expect(w.find('[data-testid="confirm-snapshot-delete"]').exists()).toBe(false);
    expect(client.deleteDbSnapshot).not.toHaveBeenCalled();
  });

  it("disables the keep-count while a save is in flight and keeps the saved value", async () => {
    const { w } = await mountPanel();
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
    const { w } = await mountPanel();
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
    const { w } = await mountPanel({ jobRunning: true, locked: true, jobDetail: "Wrote 8.0 MB" });
    expect(w.get('[data-testid="snapshots-progress"]').text()).toContain("Wrote 8.0 MB");
    expect(w.get('[data-testid="snapshots-take"]').attributes("disabled")).toBeDefined();
    expect(
      w.get('[data-snapshot="20261208T090000Z"] [data-action="delete-snapshot"]').attributes("disabled"),
    ).toBeDefined();
    expect(w.get('[data-testid="snapshots-close"]').attributes("disabled")).toBeDefined();

    await w.get('[data-testid="snapshots-cancel"]').trigger("click");
    expect(w.emitted("cancel")).toHaveLength(1);
  });

  it("starts only one snapshot job when Take is triggered twice", async () => {
    let finish: (r: DbJobResult) => void = () => {};
    const runJob = vi.fn(async (start: () => Promise<string>): Promise<DbJobResult> => {
      await start();
      return new Promise<DbJobResult>((resolve) => {
        finish = resolve;
      });
    });
    const { w } = await mountPanel({ runJob });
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
    const { w } = await mountPanel({ runJob });
    await w.get('[data-testid="snapshots-take"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual(["Snapshot job cancelled", warning]);

    await w.get('[data-snapshot="20261208T090000Z"] [data-action="restore-snapshot"]').trigger("click");
    await flushPromises();
    await w.get('[data-testid="confirm-snapshot-restore-go"]').trigger("click");
    await flushPromises();
    expect(toasts().filter(([title]) => title === "Snapshot job cancelled")).toEqual([
      ["Snapshot job cancelled", warning],
      ["Snapshot job cancelled", warning],
    ]);
  });

  it("disables the actions while locked by the card without showing job progress", async () => {
    const { w, runJob } = await mountPanel({ locked: true });
    expect(w.find('[data-testid="snapshots-progress"]').exists()).toBe(false);
    expect(w.get('[data-testid="snapshots-take"]').attributes("disabled")).toBeDefined();
    for (const action of ["restore-snapshot", "delete-snapshot"]) {
      expect(
        w.get(`[data-snapshot="20261208T090000Z"] [data-action="${action}"]`).attributes("disabled"),
      ).toBeDefined();
    }
    expect(w.get('[data-testid="snapshots-close"]').attributes("disabled")).toBeUndefined();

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
    await vm.restore("20261208T090000Z");
    await vm.remove("20261208T090000Z");
    await flushPromises();
    expect(runJob).not.toHaveBeenCalled();
    expect(client.deleteDbSnapshot).not.toHaveBeenCalled();
  });
});
