import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const getSiteProcessDefaults = vi.fn();
const setSiteProcessDefaults = vi.fn();
vi.mock("@/ipc/client", () => ({
  getSiteProcessDefaults: (...a: unknown[]) => getSiteProcessDefaults(...a),
  setSiteProcessDefaults: (...a: unknown[]) => setSiteProcessDefaults(...a),
  IpcError: class IpcError extends Error {},
}));

import SiteProcessDefaultsCard from "./SiteProcessDefaultsCard.vue";
import type { SiteProcessDefaults } from "@/ipc/types";

const builtIn: SiteProcessDefaults = {
  idle_minutes: 15,
  hold_secs: 30,
  failure_cooldown_secs: 10,
  run_timeout_secs: 600,
  alive_secs: 3,
  stop_grace_secs: 10,
  wake_on_shared: true,
  log_max_mb: 10,
};

function reply(defaults: Partial<SiteProcessDefaults> = {}) {
  return { defaults: { ...builtIn, ...defaults }, built_in: builtIn };
}

async function mountCard() {
  const w = mount(SiteProcessDefaultsCard);
  await flushPromises();
  return w;
}

beforeEach(() => {
  getSiteProcessDefaults.mockReset().mockResolvedValue(reply());
  setSiteProcessDefaults.mockReset().mockImplementation(async () => reply({ idle_minutes: 20 }));
});

describe("SiteProcessDefaultsCard", () => {
  it("shows built-in values as placeholders for every numeric default", async () => {
    const w = await mountCard();
    for (const [key, value] of Object.entries(builtIn)) {
      if (key === "wake_on_shared") continue;
      const input = w.get(`[data-testid="spd-${key}"]`);
      expect((input.element as HTMLInputElement).value).toBe("");
      expect(input.attributes("placeholder")).toBe(`${value} (default)`);
    }
    expect(w.get('[aria-label="Wake from shares and LAN by default"]').attributes("aria-checked")).toBe("true");
    expect(w.find('[data-testid="spd-reset-all"]').exists()).toBe(false);
    expect(w.get('[data-testid="spd-save"]').attributes("disabled")).toBeDefined();
  });

  it("saves only the changed fields", async () => {
    const w = await mountCard();
    await w.get('[data-testid="spd-idle_minutes"]').setValue("20");
    await w.get('[data-testid="spd-save"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenCalledWith({ idle_minutes: 20 }, []);
    expect((w.get('[data-testid="spd-idle_minutes"]').element as HTMLInputElement).value).toBe("20");
  });

  it("blocks Save for a value that is not a positive whole number", async () => {
    const w = await mountCard();
    await w.get('[data-testid="spd-hold_secs"]').setValue("0");
    expect(w.find('[data-testid="spd-invalid"]').exists()).toBe(true);
    expect(w.get('[data-testid="spd-save"]').attributes("disabled")).toBeDefined();
  });

  it("resets a customised field to its built-in value on Save", async () => {
    getSiteProcessDefaults.mockResolvedValue(reply({ stop_grace_secs: 25 }));
    const w = await mountCard();
    expect((w.get('[data-testid="spd-stop_grace_secs"]').element as HTMLInputElement).value).toBe("25");
    await w.get('[data-testid="spd-reset-stop_grace_secs"]').trigger("click");
    await w.get('[data-testid="spd-save"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenCalledWith({}, ["stop_grace_secs"]);
  });

  it("saves and resets the log rotation size", async () => {
    setSiteProcessDefaults.mockImplementation(async () => reply({ log_max_mb: 50 }));
    const w = await mountCard();
    const input = w.get('[data-testid="spd-log_max_mb"]');
    expect(input.attributes("placeholder")).toBe("10 (default)");
    await input.setValue("50");
    await w.get('[data-testid="spd-save"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenCalledWith({ log_max_mb: 50 }, []);
    expect((w.get('[data-testid="spd-log_max_mb"]').element as HTMLInputElement).value).toBe("50");

    setSiteProcessDefaults.mockImplementation(async () => reply());
    await w.get('[data-testid="spd-reset-log_max_mb"]').trigger("click");
    await w.get('[data-testid="spd-save"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenLastCalledWith({}, ["log_max_mb"]);
  });

  it("resets everything at once", async () => {
    getSiteProcessDefaults.mockResolvedValue(reply({ hold_secs: 5, wake_on_shared: false }));
    const w = await mountCard();
    await w.get('[data-testid="spd-reset-all"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenCalledWith({}, [
      "idle_minutes",
      "hold_secs",
      "failure_cooldown_secs",
      "run_timeout_secs",
      "alive_secs",
      "stop_grace_secs",
      "wake_on_shared",
      "log_max_mb",
    ]);
  });

  it("saves the wake switch straight away and keeps unsaved edits", async () => {
    setSiteProcessDefaults.mockImplementation(async () => reply({ wake_on_shared: false }));
    const w = await mountCard();
    await w.get('[data-testid="spd-alive_secs"]').setValue("7");
    await w.get('[aria-label="Wake from shares and LAN by default"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenCalledWith({ wake_on_shared: false }, []);
    expect((w.get('[data-testid="spd-alive_secs"]').element as HTMLInputElement).value).toBe("7");
  });

  it("takes values another client changed when the wake switch saves", async () => {
    setSiteProcessDefaults.mockImplementation(async (patch: Partial<SiteProcessDefaults>) =>
      reply({ wake_on_shared: false, idle_minutes: 45, ...patch }),
    );
    const w = await mountCard();
    await w.get('[data-testid="spd-alive_secs"]').setValue("7");
    await w.get('[aria-label="Wake from shares and LAN by default"]').trigger("click");
    await flushPromises();
    expect((w.get('[data-testid="spd-idle_minutes"]').element as HTMLInputElement).value).toBe("45");
    expect((w.get('[data-testid="spd-alive_secs"]').element as HTMLInputElement).value).toBe("7");
    await w.get('[data-testid="spd-save"]').trigger("click");
    await flushPromises();
    expect(setSiteProcessDefaults).toHaveBeenLastCalledWith({ alive_secs: 7 }, []);
  });

  it("shows a daemon error", async () => {
    setSiteProcessDefaults.mockRejectedValue(new Error("hold_secs must be greater than zero"));
    const w = await mountCard();
    await w.get('[data-testid="spd-hold_secs"]').setValue("9");
    await w.get('[data-testid="spd-save"]').trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="spd-error"]').text()).toContain("hold_secs must be greater than zero");
  });
});
