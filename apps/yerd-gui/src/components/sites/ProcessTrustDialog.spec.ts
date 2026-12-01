import { mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import ProcessTrustDialog from "./ProcessTrustDialog.vue";
import type { SiteProcessSpec } from "@/ipc/types";

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

const longCommand = `php artisan queue:work ${"--queue=high,default,low ".repeat(20)}--tries=3`.slice(0, 500);

const processes: SiteProcessSpec[] = [
  { name: "vite", command: "npm run dev", kind: "daemon", mode: "on_request", stop_signal: "term" },
  {
    name: "queue",
    command: longCommand,
    cwd: "backend",
    kind: "daemon",
    mode: "always",
    stop_signal: "int",
  },
];

function mountDialog() {
  const w = mount(ProcessTrustDialog, {
    attachTo: document.body,
    props: { open: true, file: "/code/acme/.yerd.toml", processes },
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  return w;
}

function button(testid: string): HTMLButtonElement {
  return document.querySelector(`[data-testid="${testid}"]`) as HTMLButtonElement;
}

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("ProcessTrustDialog", () => {
  it("lists every command verbatim with its kind, mode and working dir", () => {
    mountDialog();
    const commands = [...document.querySelectorAll('[data-testid="trust-command"]')];
    expect(commands.map((c) => c.textContent)).toEqual(["npm run dev", longCommand]);
    const items = [...document.querySelectorAll('[data-testid="trust-process"]')].map((i) => i.textContent ?? "");
    expect(items[0]).toContain("On request");
    expect(items[0]).toContain("site root");
    expect(items[1]).toContain("Always");
    expect(items[1]).toContain("backend");
  });

  it("wraps a 500-character command in full instead of truncating it", () => {
    mountDialog();
    expect(longCommand.length).toBe(500);
    const command = document.querySelectorAll('[data-testid="trust-command"]')[1];
    expect(command.textContent).toBe(longCommand);
    expect(command.classList).toContain("whitespace-pre-wrap");
    expect(command.classList).toContain("break-all");
    expect(command.className).not.toMatch(/truncate|ellipsis|line-clamp/);
  });

  it.each([
    ["trust-allow", "trust"],
    ["trust-skip", "skip"],
    ["trust-cancel", "cancel"],
  ])("%s decides %s", (testid, choice) => {
    const w = mountDialog();
    button(testid).click();
    expect(w.emitted("decide")).toEqual([[choice]]);
  });

  it("treats closing the dialog as cancel", () => {
    const w = mountDialog();
    (document.querySelector('[aria-label="Close"]') as HTMLButtonElement).click();
    expect(w.emitted("decide")).toEqual([["cancel"]]);
  });
});
