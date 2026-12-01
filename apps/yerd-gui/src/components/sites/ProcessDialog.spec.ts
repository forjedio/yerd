import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import ProcessDialog from "./ProcessDialog.vue";
import type { SiteProcessSpec } from "@/ipc/types";

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

async function mountDialog(editing: SiteProcessSpec | null = null) {
  const w = mount(ProcessDialog, {
    attachTo: document.body,
    props: { open: true, editing },
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

function input(testid: string): HTMLInputElement {
  return document.querySelector(`[data-testid="${testid}"]`) as HTMLInputElement;
}

function select(label: string): HTMLSelectElement {
  return document.querySelector(`select[aria-label="${label}"]`) as HTMLSelectElement;
}

async function type(el: HTMLInputElement | HTMLSelectElement, value: string) {
  el.value = value;
  el.dispatchEvent(new Event(el instanceof HTMLSelectElement ? "change" : "input"));
  await flushPromises();
}

function saveButton(): HTMLButtonElement {
  return input("process-save") as unknown as HTMLButtonElement;
}

async function pickRun() {
  const run = [...document.querySelectorAll('[role="radio"]')].find((r) => r.textContent?.includes("Run once"));
  (run as HTMLElement).click();
  await flushPromises();
}

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("ProcessDialog", () => {
  it("keeps Add disabled until the name and command are filled", async () => {
    await mountDialog();
    expect(saveButton().disabled).toBe(true);
    await type(input("process-name"), "vite");
    expect(saveButton().disabled).toBe(true);
    await type(input("process-command"), "npm run dev");
    expect(saveButton().disabled).toBe(false);
  });

  it("emits a full daemon spec with a TCP readiness check", async () => {
    const w = await mountDialog();
    await type(input("process-name"), "vite");
    await type(input("process-command"), "npm run dev");
    await type(input("process-cwd"), "frontend");
    await type(select("When the process starts"), "always");
    await type(select("Readiness check"), "tcp");
    await type(input("process-readiness-value"), "5173");
    await type(select("Stop signal"), "int");
    await type(input("process-stop-grace"), "20");
    saveButton().click();
    expect(w.emitted("submit")).toEqual([
      [
        {
          name: "vite",
          command: "npm run dev",
          cwd: "frontend",
          kind: "daemon",
          mode: "always",
          readiness: { tcp: 5173 },
          stop_signal: "int",
          stop_grace_secs: 20,
        },
      ],
    ]);
  });

  it("rejects a readiness value that does not fit", async () => {
    await mountDialog();
    await type(input("process-name"), "vite");
    await type(input("process-command"), "npm run dev");
    await type(select("Readiness check"), "tcp");
    await type(input("process-readiness-value"), "99999");
    expect(saveButton().disabled).toBe(true);
  });

  it("omits readiness for a run process", async () => {
    const w = await mountDialog();
    await type(input("process-name"), "deps");
    await type(input("process-command"), "composer install");
    await type(select("Readiness check"), "file");
    await type(input("process-readiness-value"), "public/hot");
    await pickRun();
    expect(document.querySelector('select[aria-label="Readiness check"]')).toBeNull();
    saveButton().click();
    expect(w.emitted("submit")).toEqual([
      [{ name: "deps", command: "composer install", kind: "run", mode: "on_request", stop_signal: "term" }],
    ]);
  });

  it("prefills an edit and emits the changed spec", async () => {
    const w = await mountDialog({
      name: "vite",
      command: "npm run dev",
      kind: "daemon",
      mode: "on_request",
      readiness: { file: "public/hot" },
      stop_signal: "quit",
      stop_grace_secs: 5,
    });
    expect(input("process-name").value).toBe("vite");
    expect(select("Readiness check").value).toBe("file");
    expect(input("process-readiness-value").value).toBe("public/hot");
    expect(input("process-stop-grace").value).toBe("5");
    await type(input("process-command"), "npm run dev -- --host");
    saveButton().click();
    expect(w.emitted("submit")).toEqual([
      [
        {
          name: "vite",
          command: "npm run dev -- --host",
          kind: "daemon",
          mode: "on_request",
          readiness: { file: "public/hot" },
          stop_signal: "quit",
          stop_grace_secs: 5,
        },
      ],
    ]);
  });
});
