import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const listSiteProcesses = vi.fn();
const startSiteProcesses = vi.fn();
const stopSiteProcesses = vi.fn();
const addSiteProcess = vi.fn();
const updateSiteProcess = vi.fn();
const removeSiteProcess = vi.fn();
const setSiteProcessSettings = vi.fn();
const siteProcessLogs = vi.fn();
vi.mock("@/ipc/client", () => ({
  listSiteProcesses: (...a: unknown[]) => listSiteProcesses(...a),
  startSiteProcesses: (...a: unknown[]) => startSiteProcesses(...a),
  stopSiteProcesses: (...a: unknown[]) => stopSiteProcesses(...a),
  addSiteProcess: (...a: unknown[]) => addSiteProcess(...a),
  updateSiteProcess: (...a: unknown[]) => updateSiteProcess(...a),
  removeSiteProcess: (...a: unknown[]) => removeSiteProcess(...a),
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

  it("stops a running process and starts a stopped one by name", async () => {
    const w = await mountCard();
    await w.get('[aria-label="Stop vite"]').trigger("click");
    await flushPromises();
    await w.get('[aria-label="Start horizon"]').trigger("click");
    await flushPromises();
    expect(stopSiteProcesses).toHaveBeenCalledWith("acme", "vite");
    expect(startSiteProcesses).toHaveBeenCalledWith("acme", "horizon");
    expect(toastSuccess).toHaveBeenCalledWith("Stopped vite");
    expect(toastSuccess).toHaveBeenCalledWith("Started horizon");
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
  });

  it("opens the logs dialog for a process", async () => {
    const w = await mountCard();
    await w.get('[aria-label="Logs for vite"]').trigger("click");
    const logs = w.findComponent(ProcessLogsDialog);
    expect(logs.props("open")).toBe(true);
    expect(logs.props("name")).toBe("vite");
  });

  it("shows the global idle default and saves an override on Enter", async () => {
    const w = await mountCard();
    const input = w.get("#processes-idle-input");
    expect(input.attributes("placeholder")).toBe("15 (default)");
    await input.setValue("30");
    await input.trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(setSiteProcessSettings).toHaveBeenCalledWith("acme", { idleTimeoutMinutes: 30 });
  });

  it("clears the idle override with Use default", async () => {
    listSiteProcesses.mockResolvedValue([
      entry("acme", { idle_timeout_minutes: 30, idle_timeout_override: 30, processes: [status(vite)] }),
    ]);
    const w = await mountCard();
    expect((w.get("#processes-idle-input").element as HTMLInputElement).value).toBe("30");
    await w.get('[data-testid="processes-idle-reset"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessSettings).toHaveBeenCalledWith("acme", { resetIdleTimeout: true });
  });

  it("rejects an idle timeout that is not a whole number", async () => {
    const w = await mountCard();
    const input = w.get("#processes-idle-input");
    await input.setValue("0");
    await input.trigger("blur");
    expect(setSiteProcessSettings).not.toHaveBeenCalled();
    expect(toastError).toHaveBeenCalled();
  });

  it("toggles wake from shares and clears its override", async () => {
    const w = await mountCard();
    expect(w.get('[data-testid="processes-wake"]').text()).toContain("Using the default (on)");
    await w.get('[aria-label="Wake from shares and LAN"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessSettings).toHaveBeenCalledWith("acme", { wakeOnShared: false });

    listSiteProcesses.mockResolvedValue([
      entry("acme", { wake_on_shared: false, wake_on_shared_override: false, processes: [status(vite)] }),
    ]);
    await w.setProps({ site: { name: "acme2" } });
    await w.setProps({ site: { name: "acme" } });
    await flushPromises();
    await w.get('[data-testid="processes-wake-reset"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessSettings).toHaveBeenLastCalledWith("acme", { resetWakeOnShared: true });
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
