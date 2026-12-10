import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { defineComponent, h, nextTick, ref } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const runTinker = vi.hoisted(() => vi.fn());
const pollJobToEnd = vi.hoisted(() => vi.fn());
const jobCancel = vi.hoisted(() => vi.fn());

vi.mock("@/ipc/client", () => ({
  IpcError: class IpcError extends Error {},
  runTinker,
  pollJobToEnd,
  jobCancel,
}));

const storage = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (k: string) => storage.get(k) ?? null,
  setItem: (k: string, v: string) => void storage.set(k, v),
  removeItem: (k: string) => void storage.delete(k),
  clear: () => storage.clear(),
});

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: vi.fn(), error: vi.fn(), info: vi.fn() }),
}));

import { loadTinkerHistory } from "@/lib/tinkerHistory";
import TinkerDialog from "./TinkerDialog.vue";

const open = ref(true);
const site = ref("acme");
const mounted: VueWrapper[] = [];

function mountDialog() {
  const Host = defineComponent({
    setup() {
      return () =>
        h(TinkerDialog, {
          open: open.value,
          site: site.value,
          "onUpdate:open": (v: boolean) => {
            open.value = v;
          },
        });
    },
  });
  const w = mount(Host, { attachTo: document.body });
  mounted.push(w);
  return w;
}

function el<T extends HTMLElement = HTMLElement>(testid: string): T {
  const found = document.querySelector<T>(`[data-testid="${testid}"]`);
  if (!found) throw new Error(`no ${testid}`);
  return found;
}

async function settle(): Promise<void> {
  await flushPromises();
  await nextTick();
}

async function type(code: string): Promise<void> {
  await settle();
  const area = el<HTMLTextAreaElement>("tinker-code");
  area.value = code;
  area.dispatchEvent(new Event("input"));
  await settle();
}

beforeEach(() => {
  open.value = true;
  site.value = "acme";
  localStorage.clear();
  runTinker.mockReset().mockResolvedValue("job-1");
  jobCancel.mockReset().mockResolvedValue(undefined);
  pollJobToEnd.mockReset().mockImplementation(async (_id: string, onLines: (l: string[]) => void) => {
    onLines(["hi", "42"]);
    return { type: "job_progress", state: "succeeded", phase: "", log: [], next_cursor: 2, error: null };
  });
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("TinkerDialog", () => {
  it("disables Run until there is code", async () => {
    mountDialog();
    await settle();
    expect(el<HTMLButtonElement>("tinker-run").disabled).toBe(true);
    await type("User::count()");
    expect(el<HTMLButtonElement>("tinker-run").disabled).toBe(false);
  });

  it("runs the code, shows the output and remembers the snippet", async () => {
    mountDialog();
    await type("User::count()");
    el("tinker-run").click();
    await settle();
    expect(runTinker).toHaveBeenCalledWith("acme", "User::count()");
    expect(el("tinker-output").textContent).toContain("hi");
    expect(el("tinker-output").textContent).toContain("42");
    expect(el("tinker-status").textContent).toContain("Done");
    expect(loadTinkerHistory("acme")).toEqual(["User::count()"]);
  });

  it("shows a failed run's error", async () => {
    pollJobToEnd.mockImplementation(async (_id: string, onLines: (l: string[]) => void) => {
      onLines(["   RuntimeException  boom."]);
      return {
        type: "job_progress",
        state: "failed",
        phase: "",
        log: [],
        next_cursor: 1,
        error: "artisan tinker exited with exit status: 1",
      };
    });
    mountDialog();
    await type("throw new RuntimeException('boom');");
    el("tinker-run").click();
    await settle();
    expect(el("tinker-output").textContent).toContain("RuntimeException  boom.");
    expect(el("tinker-error").textContent).toContain("exit status: 1");
    expect(el("tinker-status").textContent).toContain("Failed");
  });

  it("shows a refused run's daemon message", async () => {
    runTinker.mockRejectedValue(new Error("Tinker is not installed in \"acme\""));
    mountDialog();
    await type("1");
    el("tinker-run").click();
    await settle();
    expect(el("tinker-error").textContent).toContain("not installed");
  });

  it("runs on Cmd/Ctrl+Enter", async () => {
    mountDialog();
    await type("now()");
    el("tinker-code").dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", ctrlKey: true, bubbles: true }));
    await settle();
    expect(runTinker).toHaveBeenCalledWith("acme", "now()");
  });

  it("inserts spaces on Tab instead of moving focus", async () => {
    mountDialog();
    await type("ab");
    const area = el<HTMLTextAreaElement>("tinker-code");
    area.setSelectionRange(1, 1);
    const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    area.dispatchEvent(tab);
    await settle();
    expect(tab.defaultPrevented).toBe(true);
    expect(area.value).toBe("a    b");
  });

  it("prefills the last snippet for the site", async () => {
    localStorage.setItem("yerd.tinker.acme", JSON.stringify(["Post::latest()->first()", "older"]));
    mountDialog();
    await settle();
    expect(el<HTMLTextAreaElement>("tinker-code").value).toBe("Post::latest()->first()");
  });

  it("cancels a running job when the dialog closes", async () => {
    let finish: (v: unknown) => void = () => undefined;
    pollJobToEnd.mockImplementation(() => new Promise((resolve) => (finish = resolve)));
    mountDialog();
    await type("sleep(60)");
    el("tinker-run").click();
    await settle();
    expect(document.querySelector('[data-testid="tinker-cancel"]')).not.toBeNull();
    open.value = false;
    await settle();
    expect(jobCancel).toHaveBeenCalledWith("job-1");
    finish({ type: "job_progress", state: "cancelled", phase: "", log: [], next_cursor: 0, error: null });
  });

  it("doesn't run on Cmd/Ctrl+Enter during IME composition", async () => {
    mountDialog();
    await type("now()");
    el("tinker-code").dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", ctrlKey: true, isComposing: true, bubbles: true }),
    );
    await settle();
    expect(runTinker).not.toHaveBeenCalled();
  });

  it("drops another site's draft and output when the site changes, even while closed", async () => {
    localStorage.setItem("yerd.tinker.blog", JSON.stringify(["Post::count()"]));
    mountDialog();
    await type("User::count()");
    el("tinker-run").click();
    await settle();
    expect(el("tinker-output").textContent).toContain("42");

    open.value = false;
    await settle();
    site.value = "blog";
    await settle();
    open.value = true;
    await settle();

    expect(el<HTMLTextAreaElement>("tinker-code").value).toBe("Post::count()");
    expect(el("tinker-output").textContent).not.toContain("42");
    expect(el("tinker-status").textContent).not.toContain("Done");
  });

  it("cancels the job when following it fails, so it isn't left running", async () => {
    pollJobToEnd.mockRejectedValue(new Error("frame too large"));
    mountDialog();
    await type("str_repeat('x', 1 << 25)");
    el("tinker-run").click();
    await settle();
    expect(jobCancel).toHaveBeenCalledWith("job-1");
    expect(el("tinker-error").textContent).toContain("frame too large");
    expect(el("tinker-status").textContent).toContain("Failed");
  });

  it("keeps the job when cancelling it fails, so Cancel can retry", async () => {
    pollJobToEnd.mockRejectedValue(new Error("frame too large"));
    jobCancel.mockRejectedValueOnce(new Error("daemon busy"));
    mountDialog();
    await type("sleep(60)");
    el("tinker-run").click();
    await settle();
    expect(el("tinker-status").textContent).toContain("Failed");
    expect(document.querySelector('[data-testid="tinker-run"]')).toBeNull();

    el("tinker-cancel").click();
    await settle();
    expect(jobCancel).toHaveBeenCalledTimes(2);
    expect(jobCancel).toHaveBeenLastCalledWith("job-1");
    expect(document.querySelector('[data-testid="tinker-run"]')).not.toBeNull();
  });

  it("releases a stranded job once Cancel finds it gone", async () => {
    pollJobToEnd.mockRejectedValue(new Error("frame too large"));
    jobCancel
      .mockRejectedValueOnce(new Error("daemon busy"))
      .mockRejectedValueOnce(Object.assign(new Error("no such job"), { code: "not_found" }));
    mountDialog();
    await type("sleep(60)");
    el("tinker-run").click();
    await settle();
    expect(document.querySelector('[data-testid="tinker-run"]')).toBeNull();

    el("tinker-cancel").click();
    await settle();
    expect(document.querySelector('[data-testid="tinker-run"]')).not.toBeNull();
  });

  it("doesn't strand a job that was already gone when following it failed", async () => {
    pollJobToEnd.mockRejectedValue(new Error("frame too large"));
    jobCancel.mockRejectedValueOnce(Object.assign(new Error("no such job"), { code: "not_found" }));
    mountDialog();
    await type("1 + 1");
    el("tinker-run").click();
    await settle();
    expect(el("tinker-status").textContent).toContain("Failed");
    expect(document.querySelector('[data-testid="tinker-run"]')).not.toBeNull();
  });

  it("remembers a Cancel clicked before the job has started", async () => {
    let started: (id: string) => void = () => undefined;
    runTinker.mockImplementation(() => new Promise((resolve) => (started = resolve)));
    pollJobToEnd.mockResolvedValue({
      type: "job_progress",
      state: "cancelled",
      phase: "",
      log: [],
      next_cursor: 0,
      error: null,
    });
    mountDialog();
    await type("sleep(60)");
    el("tinker-run").click();
    await settle();
    el("tinker-cancel").click();
    await settle();
    expect(jobCancel).not.toHaveBeenCalled();

    started("job-1");
    await settle();
    expect(jobCancel).toHaveBeenCalledWith("job-1");
    expect(pollJobToEnd).toHaveBeenCalled();
    expect(el("tinker-status").textContent).toContain("Cancelled");
  });
});
