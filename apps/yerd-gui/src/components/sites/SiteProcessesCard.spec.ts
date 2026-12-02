import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const listSiteProcesses = vi.fn();
const startSiteProcesses = vi.fn();
const stopSiteProcesses = vi.fn();
const addSiteProcess = vi.fn();
const updateSiteProcess = vi.fn();
const removeSiteProcess = vi.fn();
const restartSiteProcess = vi.fn();
const setSiteProcessSettings = vi.fn();
const siteProcessLogs = vi.fn();
vi.mock("@/ipc/client", () => ({
  listSiteProcesses: (...a: unknown[]) => listSiteProcesses(...a),
  startSiteProcesses: (...a: unknown[]) => startSiteProcesses(...a),
  stopSiteProcesses: (...a: unknown[]) => stopSiteProcesses(...a),
  addSiteProcess: (...a: unknown[]) => addSiteProcess(...a),
  updateSiteProcess: (...a: unknown[]) => updateSiteProcess(...a),
  removeSiteProcess: (...a: unknown[]) => removeSiteProcess(...a),
  restartSiteProcess: (...a: unknown[]) => restartSiteProcess(...a),
  setSiteProcessSettings: (...a: unknown[]) => setSiteProcessSettings(...a),
  siteProcessLogs: (...a: unknown[]) => siteProcessLogs(...a),
  IpcError: class IpcError extends Error {},
}));

const toastSuccess = vi.fn();
const toastError = vi.fn();
vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: toastSuccess, error: toastError }),
}));

import ProcessDialog from "./ProcessDialog.vue";
import ProcessLogsDialog from "./ProcessLogsDialog.vue";
import ProcessSettingsDialog from "./ProcessSettingsDialog.vue";
import SiteProcessesCard from "./SiteProcessesCard.vue";
import type { SiteProcessesEntry, SiteProcessSpec, SiteProcessStatus } from "@/ipc/types";

const vite: SiteProcessSpec = {
  name: "vite",
  command: "npm run dev",
  kind: "daemon",
  mode: "on_request",
  readiness: { tcp: 5173 },
  stop_signal: "term",
};
const horizon: SiteProcessSpec = {
  name: "horizon",
  command: "php artisan horizon",
  kind: "daemon",
  mode: "always",
  stop_signal: "term",
};

function status(spec: SiteProcessSpec, extra: Partial<SiteProcessStatus> = {}): SiteProcessStatus {
  return { spec, state: "stopped", restarts: 0, stop_grace_secs: 10, ...extra };
}

function entry(site: string, extra: Partial<SiteProcessesEntry> = {}): SiteProcessesEntry {
  return {
    site,
    idle_timeout_minutes: 15,
    wake_on_shared: true,
    phase: "cold",
    processes: [],
    ...extra,
  };
}

const mounted: VueWrapper[] = [];

async function mountCard(name = "acme") {
  const w = mount(SiteProcessesCard, { props: { site: { name } } });
  mounted.push(w);
  await flushPromises();
  return w;
}

function rows(w: VueWrapper): string[] {
  return w.findAll('[data-testid="process-row"]').map((r) => r.text());
}

function deferred(): { promise: Promise<void>; resolve: () => void } {
  let resolve!: () => void;
  const promise = new Promise<void>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

beforeEach(() => {
  listSiteProcesses.mockReset().mockResolvedValue([
    entry("acme", {
      phase: "ready",
      processes: [status(vite, { state: "running", pid: 4242 }), status(horizon, { last_error: "exited with 1" })],
    }),
    entry("other", { processes: [status({ ...vite, name: "other-proc" })] }),
  ]);
  for (const fn of [
    startSiteProcesses,
    stopSiteProcesses,
    addSiteProcess,
    updateSiteProcess,
    removeSiteProcess,
    restartSiteProcess,
    setSiteProcessSettings,
  ]) {
    fn.mockReset().mockResolvedValue(undefined);
  }
  siteProcessLogs.mockReset().mockResolvedValue([]);
  toastSuccess.mockReset();
  toastError.mockReset();
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  vi.useRealTimers();
});

describe("SiteProcessesCard", () => {
  it("lists only this site's processes with their state", async () => {
    const w = await mountCard();
    const r = rows(w);
    expect(r).toHaveLength(2);
    expect(r[0]).toContain("vite");
    expect(r[0]).toContain("Running");
    expect(r[0]).toContain("pid 4242");
    expect(r[0]).toContain("port 5173");
    expect(r[1]).toContain("horizon");
    expect(r[1]).toContain("exited with 1");
    expect(w.text()).not.toContain("other-proc");
    expect(w.get('[data-testid="processes-phase"]').text()).toContain("Running");
  });

  it("shows only Add process when the site has none", async () => {
    const w = await mountCard("empty");
    expect(rows(w)).toEqual([]);
    expect(w.text()).toContain("Add process");
    expect(w.find('[data-testid="processes-start-all"]').exists()).toBe(false);
    expect(w.find('[data-testid="processes-idle"]').exists()).toBe(false);
  });

  it("gives on request rows no start or stop of their own", async () => {
    const w = await mountCard();
    expect(w.find('[aria-label="Stop vite"]').exists()).toBe(false);
    expect(w.find('[aria-label="Start vite"]').exists()).toBe(false);
    expect(w.find('[aria-label="Logs for vite"]').exists()).toBe(true);
    expect(w.find('[aria-label="Edit vite"]').exists()).toBe(true);
    expect(w.find('[aria-label="Remove vite"]').exists()).toBe(true);
  });

  it("restarts a running daemon on its own and offers no restart for a stopped one", async () => {
    const w = await mountCard();
    expect(w.find('[aria-label="Restart horizon"]').exists()).toBe(false);
    await w.get('[aria-label="Restart vite"]').trigger("click");
    await flushPromises();
    expect(restartSiteProcess).toHaveBeenCalledWith("acme", "vite");
    expect(stopSiteProcesses).not.toHaveBeenCalled();
    expect(toastSuccess).toHaveBeenCalledWith("Restarted vite");
  });

  it("toasts the daemon's message when a restart fails", async () => {
    restartSiteProcess.mockRejectedValueOnce(new Error("horizon exited with 1"));
    const w = await mountCard();
    await w.get('[aria-label="Restart vite"]').trigger("click");
    await flushPromises();
    expect(toastError).toHaveBeenCalledWith("Couldn't restart vite", "horizon exited with 1");
  });

  it("offers no restart for a run process", async () => {
    const migrate: SiteProcessSpec = { ...vite, name: "migrate", kind: "run" };
    listSiteProcesses.mockResolvedValue([
      entry("acme", { phase: "ready", processes: [status(migrate, { state: "running", pid: 9 })] }),
    ]);
    const w = await mountCard();
    expect(w.find('[aria-label="Restart migrate"]').exists()).toBe(false);
  });

  it("starts and stops always and manual processes by name", async () => {
    const queue: SiteProcessSpec = { ...horizon, name: "queue", mode: "manual" };
    listSiteProcesses.mockResolvedValue([
      entry("acme", { processes: [status(horizon), status(queue, { state: "running", pid: 7 })] }),
    ]);
    const w = await mountCard();
    await w.get('[aria-label="Start horizon"]').trigger("click");
    await flushPromises();
    await w.get('[aria-label="Stop queue"]').trigger("click");
    await flushPromises();
    expect(startSiteProcesses).toHaveBeenCalledWith("acme", "horizon");
    expect(stopSiteProcesses).toHaveBeenCalledWith("acme", "queue");
    expect(toastSuccess).toHaveBeenCalledWith("Started horizon");
    expect(toastSuccess).toHaveBeenCalledWith("Stopped queue");
  });

  it("shows a pending start and still allows Stop all", async () => {
    const pending = deferred();
    startSiteProcesses.mockReturnValue(pending.promise);
    const w = await mountCard();
    await w.get('[data-testid="processes-start-all"]').trigger("click");
    await flushPromises();
    expect(startSiteProcesses).toHaveBeenCalledWith("acme");
    const startAll = w.get('[data-testid="processes-start-all"]');
    expect(startAll.text()).toContain("Starting…");
    expect(startAll.attributes("disabled")).toBeDefined();
    expect(w.get('[data-testid="processes-stop-all"]').attributes("disabled")).toBeUndefined();
    pending.resolve();
    await flushPromises();
    expect(w.get('[data-testid="processes-start-all"]').text()).toContain("Start all");
  });

  it("keeps a slow start on one site from disabling another site's buttons", async () => {
    const pending = deferred();
    startSiteProcesses.mockReturnValue(pending.promise);
    const w = await mountCard();
    await w.get('[data-testid="processes-start-all"]').trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="processes-start-all"]').attributes("disabled")).toBeDefined();

    await w.setProps({ site: { name: "other" } });
    await flushPromises();
    const startAll = w.get('[data-testid="processes-start-all"]');
    expect(startAll.text()).toContain("Start all");
    expect(startAll.attributes("disabled")).toBeUndefined();

    await w.setProps({ site: { name: "acme" } });
    await flushPromises();
    expect(w.get('[data-testid="processes-start-all"]').text()).toContain("Starting…");
    pending.resolve();
    await flushPromises();
    expect(w.get('[data-testid="processes-start-all"]').text()).toContain("Start all");
  });

  it("toasts the daemon's message when a start fails", async () => {
    startSiteProcesses.mockRejectedValue(new Error("vite exited with 1"));
    const w = await mountCard();
    await w.get('[data-testid="processes-start-all"]').trigger("click");
    await flushPromises();
    expect(toastError).toHaveBeenCalledWith("Couldn't start processes", "vite exited with 1");
  });

  it("removes a process and refetches", async () => {
    const w = await mountCard();
    const before = listSiteProcesses.mock.calls.length;
    await w.get('[aria-label="Remove horizon"]').trigger("click");
    await flushPromises();
    expect(removeSiteProcess).toHaveBeenCalledWith("acme", "horizon");
    expect(listSiteProcesses.mock.calls.length).toBeGreaterThan(before);
    expect(w.emitted("processesChanged")).toHaveLength(1);
  });

  it("adds and edits through the dialog", async () => {
    const w = await mountCard();
    await w.findAll("button").find((b) => b.text().includes("Add process"))!.trigger("click");
    const dialog = w.findComponent(ProcessDialog);
    expect(dialog.props("open")).toBe(true);
    expect(dialog.props("editing")).toBeNull();
    dialog.vm.$emit("submit", horizon);
    await flushPromises();
    expect(addSiteProcess).toHaveBeenCalledWith("acme", horizon);
    expect(dialog.props("open")).toBe(false);

    await w.get('[aria-label="Edit vite"]').trigger("click");
    expect(dialog.props("editing")).toEqual(vite);
    dialog.vm.$emit("submit", { ...vite, name: "web" });
    await flushPromises();
    expect(updateSiteProcess).toHaveBeenCalledWith("acme", "vite", { ...vite, name: "web" });
    expect(w.emitted("processesChanged")).toHaveLength(2);
  });

  it("keeps the dialog open when the daemon rejects the definition", async () => {
    addSiteProcess.mockRejectedValue(new Error("duplicate process name"));
    const w = await mountCard();
    await w.findAll("button").find((b) => b.text().includes("Add process"))!.trigger("click");
    const dialog = w.findComponent(ProcessDialog);
    dialog.vm.$emit("submit", vite);
    await flushPromises();
    expect(toastError).toHaveBeenCalledWith("Couldn't save process", "duplicate process name");
    expect(dialog.props("open")).toBe(true);
    expect(w.emitted("processesChanged")).toBeUndefined();
  });

  it("opens the logs dialog for a process", async () => {
    const w = await mountCard();
    await w.get('[aria-label="Logs for vite"]').trigger("click");
    const logs = w.findComponent(ProcessLogsDialog);
    expect(logs.props("open")).toBe(true);
    expect(logs.props("name")).toBe("vite");
  });

  it("keeps settings out of the card and saves them from the settings dialog", async () => {
    const w = await mountCard();
    expect(w.find("#processes-idle-input").exists()).toBe(false);
    const dialog = w.getComponent(ProcessSettingsDialog);
    expect(dialog.props("open")).toBe(false);
    await w.get('[data-testid="processes-settings"]').trigger("click");
    expect(dialog.props("open")).toBe(true);
    expect(dialog.props("entry")?.site).toBe("acme");
    dialog.vm.$emit("submit", { idleTimeoutMinutes: 30 });
    await flushPromises();
    expect(setSiteProcessSettings).toHaveBeenCalledWith("acme", { idleTimeoutMinutes: 30 });
    expect(toastSuccess).toHaveBeenCalledWith("Saved process settings for acme");
    expect(dialog.props("open")).toBe(false);
  });

  it("leaves a dialog opened for another site open when an earlier save finishes", async () => {
    const save = deferred();
    addSiteProcess.mockReturnValueOnce(save.promise);
    const w = await mountCard();
    await w.get("button:last-of-type").trigger("click");
    const dialog = w.getComponent(ProcessDialog);
    dialog.vm.$emit("submit", { name: "queue", command: "php artisan queue:work", kind: "daemon", mode: "on_request", stop_signal: "term" });
    await flushPromises();
    await w.setProps({ site: { name: "other" } });
    await w.findAll("button").filter((b) => b.text().includes("Add process"))[0].trigger("click");
    expect(dialog.props("open")).toBe(true);
    save.resolve();
    await flushPromises();
    expect(addSiteProcess).toHaveBeenCalledWith("acme", expect.objectContaining({ name: "queue" }));
    expect(dialog.props("open")).toBe(true);
  });

  it("keeps the settings dialog open when saving fails", async () => {
    setSiteProcessSettings.mockRejectedValueOnce(new Error("nope"));
    const w = await mountCard();
    await w.get('[data-testid="processes-settings"]').trigger("click");
    const dialog = w.getComponent(ProcessSettingsDialog);
    dialog.vm.$emit("submit", { wakeOnShared: false });
    await flushPromises();
    expect(toastError).toHaveBeenCalledWith("Couldn't save settings", "nope");
    expect(dialog.props("open")).toBe(true);
  });

  it("polls for status while mounted", async () => {
    vi.useFakeTimers();
    await mountCard();
    const before = listSiteProcesses.mock.calls.length;
    await vi.advanceTimersByTimeAsync(4100);
    expect(listSiteProcesses.mock.calls.length).toBeGreaterThan(before);
  });

  it("refetches for a different site", async () => {
    const w = await mountCard();
    const before = listSiteProcesses.mock.calls.length;
    await w.setProps({ site: { name: "other" } });
    await flushPromises();
    expect(listSiteProcesses.mock.calls.length).toBeGreaterThan(before);
    expect(rows(w)[0]).toContain("other-proc");
  });
});
