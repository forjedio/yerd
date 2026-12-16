import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { StatusReport } from "@/ipc/types";

const mocks = vi.hoisted(() => ({
  checkTld: vi.fn(),
  changeTld: vi.fn(),
  refresh: vi.fn(),
  success: vi.fn(),
  error: vi.fn(),
  info: vi.fn(),
  platform: { value: "macos" },
}));

vi.mock("@/ipc/client", () => ({
  checkTld: (...a: unknown[]) => mocks.checkTld(...a),
  changeTld: (...a: unknown[]) => mocks.changeTld(...a),
  IpcError: class IpcError extends Error {},
}));

vi.mock("@/composables/useDaemon", async () => {
  const { ref } = await import("vue");
  const report = ref<Partial<StatusReport> | null>(null);
  return {
    useDaemon: () => ({ report, refresh: mocks.refresh }),
    daemonReport: report,
  };
});

vi.mock("@/composables/usePlatform", async () => {
  const { computed } = await import("vue");
  return {
    usePlatform: () => ({
      isMac: computed(() => mocks.platform.value === "macos"),
      isLinux: computed(() => mocks.platform.value === "linux"),
    }),
  };
});

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: mocks.success, error: mocks.error, info: mocks.info }),
}));

vi.mock("vue-router", () => ({
  RouterLink: { props: ["to"], template: "<a><slot /></a>" },
}));

import * as daemonModule from "@/composables/useDaemon";

import TldCard from "./TldCard.vue";

const report = (daemonModule as unknown as { daemonReport: { value: Partial<StatusReport> | null } })
  .daemonReport;

const mounted: VueWrapper[] = [];

async function mountCard(tld: string, resolverInstalled: boolean | null) {
  report.value = { tld, resolver_installed: resolverInstalled };
  const wrapper = mount(TldCard, { attachTo: document.body });
  mounted.push(wrapper);
  await flushPromises();
  return wrapper;
}

function confirmButton(): HTMLButtonElement {
  const button = document.body.querySelector<HTMLButtonElement>('[data-testid="tld-confirm"]');
  if (!button) throw new Error("confirm dialog is not open");
  return button;
}

beforeEach(() => {
  mocks.checkTld.mockReset().mockResolvedValue(undefined);
  mocks.changeTld.mockReset().mockResolvedValue(undefined);
  mocks.refresh.mockReset().mockResolvedValue(undefined);
  mocks.success.mockReset();
  mocks.error.mockReset();
  mocks.info.mockReset();
  mocks.platform.value = "macos";
});

afterEach(() => {
  while (mounted.length) mounted.pop()?.unmount();
  document.body.innerHTML = "";
});

describe("TldCard", () => {
  it("disables the set controls with an explanation on .test without the resolver", async () => {
    const wrapper = await mountCard("test", false);
    expect(wrapper.get('[data-testid="tld-input"]').attributes("disabled")).toBeDefined();
    expect(wrapper.get('[data-testid="tld-change"]').attributes("disabled")).toBeDefined();
    expect(wrapper.get('[data-testid="tld-gated"]').text()).toContain(
      "Finish setting up DNS before changing the TLD.",
    );
  });

  it("always shows the warning about project URLs and other devices", async () => {
    const wrapper = await mountCard("test", true);
    const warning = wrapper.get('[data-testid="tld-warning"]').text();
    expect(warning).toContain("may cause unexpected issues");
    expect(warning).toContain("APP_URL");
    expect(warning).toContain("other devices");
  });

  it("disables Reset while the TLD is .test", async () => {
    const wrapper = await mountCard("test", true);
    expect(wrapper.get('[data-testid="tld-reset"]').attributes("disabled")).toBeDefined();
    expect(wrapper.find('[data-testid="tld-gated"]').exists()).toBe(false);
  });

  it("keeps Reset enabled on a custom TLD even without its resolver", async () => {
    const wrapper = await mountCard("yerd", false);
    expect(wrapper.get('[data-testid="tld-reset"]').attributes("disabled")).toBeUndefined();
    expect(wrapper.get('[data-testid="tld-input"]').attributes("disabled")).toBeUndefined();
    expect(wrapper.find('[data-testid="tld-gated"]').exists()).toBe(false);
  });

  it("disables every control on an unsupported platform", async () => {
    mocks.platform.value = "windows";
    const wrapper = await mountCard("yerd", true);
    expect(wrapper.get('[data-testid="tld-input"]').attributes("disabled")).toBeDefined();
    expect(wrapper.get('[data-testid="tld-reset"]').attributes("disabled")).toBeDefined();
    expect(wrapper.find('[data-testid="tld-unsupported"]').exists()).toBe(true);
  });

  it("renders a Check error inline and opens no dialog", async () => {
    mocks.checkTld.mockRejectedValue(new Error("`.com` is a public TLD"));
    const wrapper = await mountCard("test", true);
    await wrapper.get('[data-testid="tld-input"]').setValue("com");
    await wrapper.get('[data-testid="tld-change"]').trigger("click");
    await flushPromises();
    expect(mocks.checkTld).toHaveBeenCalledWith("com");
    expect(wrapper.get('[data-testid="tld-error"]').text()).toBe("`.com` is a public TLD");
    expect(document.body.querySelector('[data-testid="tld-confirm"]')).toBeNull();
    expect(mocks.changeTld).not.toHaveBeenCalled();
  });

  it("changes the TLD once after confirmation, then refreshes", async () => {
    const wrapper = await mountCard("test", true);
    await wrapper.get('[data-testid="tld-input"]').setValue(".Yerd");
    await wrapper.get('[data-testid="tld-change"]').trigger("click");
    await flushPromises();
    expect(mocks.checkTld).toHaveBeenCalledWith("yerd");
    confirmButton().click();
    await flushPromises();
    expect(mocks.changeTld).toHaveBeenCalledTimes(1);
    expect(mocks.changeTld).toHaveBeenCalledWith("yerd");
    expect(mocks.refresh).toHaveBeenCalledTimes(1);
    expect(mocks.refresh.mock.invocationCallOrder[0]).toBeGreaterThan(
      mocks.changeTld.mock.invocationCallOrder[0] ?? 0,
    );
    expect(mocks.success).toHaveBeenCalledWith("TLD changed", "Sites are now served on .yerd.");
  });

  it("strips a leading and a trailing dot from the typed TLD", async () => {
    const wrapper = await mountCard("test", true);
    await wrapper.get('[data-testid="tld-input"]').setValue(".Yerd.");
    await wrapper.get('[data-testid="tld-change"]').trigger("click");
    await flushPromises();
    expect(mocks.checkTld).toHaveBeenCalledWith("yerd");
  });

  it("spins the button that started the request, even when Change targets .test", async () => {
    let release: () => void = () => {};
    mocks.checkTld.mockReturnValue(new Promise<void>((resolve) => (release = resolve)));
    const wrapper = await mountCard("yerd", true);
    await wrapper.get('[data-testid="tld-input"]').setValue("test");
    await wrapper.get('[data-testid="tld-change"]').trigger("click");
    await flushPromises();
    expect(wrapper.get('[data-testid="tld-change"]').find(".animate-spin").exists()).toBe(true);
    expect(wrapper.get('[data-testid="tld-reset"]').find(".animate-spin").exists()).toBe(false);
    release();
    await flushPromises();
    expect(wrapper.get('[data-testid="tld-change"]').find(".animate-spin").exists()).toBe(false);
  });

  it("treats a dismissed password prompt as a cancel and still refreshes", async () => {
    mocks.changeTld.mockRejectedValue(new Error("authorization was dismissed"));
    const wrapper = await mountCard("yerd", false);
    await wrapper.get('[data-testid="tld-reset"]').trigger("click");
    await flushPromises();
    expect(mocks.checkTld).toHaveBeenCalledWith("test");
    confirmButton().click();
    await flushPromises();
    expect(mocks.changeTld).toHaveBeenCalledWith("test");
    expect(mocks.info).toHaveBeenCalledWith("TLD change cancelled");
    expect(mocks.error).not.toHaveBeenCalled();
    expect(mocks.refresh).toHaveBeenCalledTimes(1);
  });

  it("shows the failure message and still refreshes when the change fails", async () => {
    mocks.changeTld.mockRejectedValue(new Error("yerd tld exited with status 74"));
    const wrapper = await mountCard("yerd", false);
    await wrapper.get('[data-testid="tld-reset"]').trigger("click");
    await flushPromises();
    confirmButton().click();
    await flushPromises();
    expect(mocks.error).toHaveBeenCalledWith(
      "TLD change not confirmed",
      "yerd tld exited with status 74. The TLD change didn't complete or couldn't be confirmed; check Doctor.",
    );
    expect(mocks.info).not.toHaveBeenCalled();
    expect(mocks.refresh).toHaveBeenCalledTimes(1);
  });
});
