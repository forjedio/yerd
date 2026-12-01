import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const siteProcessLogs = vi.hoisted(() => vi.fn());

vi.mock("@/ipc/client", () => ({
  IpcError: class IpcError extends Error {},
  siteProcessLogs,
}));

import ProcessLogsDialog from "./ProcessLogsDialog.vue";
import { useToast } from "@/composables/useToast";

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

async function mountDialog(props: Record<string, unknown> = {}) {
  const w = mount(ProcessLogsDialog, {
    attachTo: document.body,
    props: { open: true, site: "acme", name: "vite", ...props },
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

function logText(): string {
  return document.querySelector('[data-testid="process-log"]')?.textContent ?? "";
}

beforeEach(() => {
  vi.useFakeTimers();
  siteProcessLogs.mockReset().mockResolvedValue(["VITE ready", "Local: http://localhost:5173"]);
  for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  vi.useRealTimers();
  document.body.innerHTML = "";
});

describe("ProcessLogsDialog", () => {
  it("fetches the last 200 lines when it opens", async () => {
    await mountDialog();
    expect(siteProcessLogs).toHaveBeenCalledWith("acme", "vite", 200);
    expect(logText()).toContain("VITE ready");
    expect(logText()).toContain("Local: http://localhost:5173");
  });

  it("does not fetch while closed", async () => {
    await mountDialog({ open: false });
    expect(siteProcessLogs).not.toHaveBeenCalled();
  });

  it("refetches on Refresh and never on a timer", async () => {
    await mountDialog();
    await vi.advanceTimersByTimeAsync(30_000);
    expect(siteProcessLogs).toHaveBeenCalledTimes(1);
    siteProcessLogs.mockResolvedValue(["later line"]);
    (document.querySelector('[data-testid="process-log-refresh"]') as HTMLButtonElement).click();
    await flushPromises();
    expect(siteProcessLogs).toHaveBeenCalledTimes(2);
    expect(logText()).toContain("later line");
  });

  it("has no copy button", async () => {
    await mountDialog();
    const labels = [...document.querySelectorAll("button")].map((b) => b.textContent ?? "");
    expect(labels.some((l) => l.includes("Copy"))).toBe(false);
  });

  it("toasts a failed read", async () => {
    siteProcessLogs.mockRejectedValue(new Error("no such process"));
    await mountDialog();
    expect(useToast().toasts.value.map((t) => t.title)).toContain("Couldn't read logs");
  });
});
