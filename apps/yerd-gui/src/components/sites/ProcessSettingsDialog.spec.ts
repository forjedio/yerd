import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";

import ProcessSettingsDialog from "./ProcessSettingsDialog.vue";
import type { SiteProcessesEntry } from "@/ipc/types";

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

function entry(extra: Partial<SiteProcessesEntry> = {}): SiteProcessesEntry {
  return { site: "acme", idle_timeout_minutes: 15, wake_on_shared: true, phase: "cold", processes: [], ...extra };
}

async function mountDialog(e: SiteProcessesEntry) {
  const w = mount(ProcessSettingsDialog, {
    attachTo: document.body,
    props: { open: true, entry: e },
    global: { stubs: { DialogPortal: Pass } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

function idle(): HTMLInputElement {
  return document.querySelector('[data-testid="settings-idle"]') as HTMLInputElement;
}

function wake(): HTMLSelectElement {
  return document.querySelector('select[aria-label="Wake from shares and LAN"]') as HTMLSelectElement;
}

function saveButton(): HTMLButtonElement {
  return document.querySelector('[data-testid="settings-save"]') as HTMLButtonElement;
}

async function type(el: HTMLInputElement | HTMLSelectElement, value: string) {
  el.value = value;
  el.dispatchEvent(new Event(el instanceof HTMLSelectElement ? "change" : "input"));
  await flushPromises();
}

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("ProcessSettingsDialog", () => {
  it("shows the defaults a site follows and keeps Save off until something changes", async () => {
    await mountDialog(entry());
    expect(idle().value).toBe("");
    expect(idle().placeholder).toBe("15 (default)");
    expect(wake().value).toBe("default");
    expect(wake().options[0].text).toBe("Default (on)");
    expect(saveButton().disabled).toBe(true);
  });

  it("ignores overrides another client sets while it is open", async () => {
    const w = await mountDialog(entry());
    await w.setProps({ entry: entry({ idle_timeout_override: 45, wake_on_shared_override: false }) });
    await flushPromises();
    expect(saveButton().disabled).toBe(true);
    await type(idle(), "20");
    saveButton().click();
    expect(w.emitted("submit")).toEqual([[{ idleTimeoutMinutes: 20 }]]);
  });

  it("emits only the changed overrides", async () => {
    const w = await mountDialog(entry());
    await type(idle(), "30");
    await type(wake(), "off");
    saveButton().click();
    expect(w.emitted("submit")).toEqual([[{ idleTimeoutMinutes: 30, wakeOnShared: false }]]);
  });

  it("resets overrides back to the defaults", async () => {
    const w = await mountDialog(
      entry({ idle_timeout_minutes: 30, idle_timeout_override: 30, wake_on_shared: false, wake_on_shared_override: false }),
    );
    expect(idle().value).toBe("30");
    expect(wake().value).toBe("off");
    expect(idle().placeholder).toBe("Default");
    await type(idle(), "");
    await type(wake(), "default");
    saveButton().click();
    expect(w.emitted("submit")).toEqual([[{ resetIdleTimeout: true, resetWakeOnShared: true }]]);
  });

  it("blocks an idle timeout that is not a whole number", async () => {
    await mountDialog(entry());
    await type(idle(), "0");
    expect(saveButton().disabled).toBe(true);
    expect(document.querySelector('[data-testid="settings-idle-error"]')).not.toBeNull();
  });
});
