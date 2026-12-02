import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const laravelRustStatus = vi.fn();
const setLaravelRustServer = vi.fn();
vi.mock("@/ipc/client", () => ({
  laravelRustStatus: (...a: unknown[]) => laravelRustStatus(...a),
  setLaravelRustServer: (...a: unknown[]) => setLaravelRustServer(...a),
  IpcError: class IpcError extends Error {},
}));

const toastSuccess = vi.fn();
const toastError = vi.fn();
vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: toastSuccess, error: toastError }),
}));

import type { LaravelRustStatus } from "@/ipc/types";
import SiteLaravelRustCard from "./SiteLaravelRustCard.vue";

const COMMAND = "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev";
const HINT = 'middleware.trust_proxies(["127.0.0.1", "::1"]);';

function status(overrides: Partial<LaravelRustStatus> = {}): LaravelRustStatus {
  return { site: "app", port: 8100, managed: false, manual_command: COMMAND, ...overrides };
}

const clipboardWriteText = vi.fn();

async function mountCard(name = "app") {
  const w = mount(SiteLaravelRustCard, { props: { site: { name } } });
  await flushPromises();
  return w;
}

beforeEach(() => {
  laravelRustStatus.mockReset().mockResolvedValue(status());
  setLaravelRustServer.mockReset().mockResolvedValue(undefined);
  toastSuccess.mockReset();
  toastError.mockReset();
  clipboardWriteText.mockReset().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: { writeText: clipboardWriteText },
  });
});

describe("SiteLaravelRustCard", () => {
  it("shows the address and, unmanaged, the switch off and the manual command", async () => {
    const w = await mountCard();
    expect(laravelRustStatus).toHaveBeenCalledWith("app");
    expect(w.get('[data-testid="laravel-rust-address"]').text()).toBe("127.0.0.1:8100");
    expect(w.get('[aria-label="Run with Yerd"]').attributes("aria-checked")).toBe("false");
    expect(w.get('[data-testid="laravel-rust-manual"]').text()).toContain(COMMAND);
    await w.get('[aria-label="Copy command"]').trigger("click");
    await flushPromises();
    expect(clipboardWriteText).toHaveBeenCalledWith(COMMAND);
  });

  it("offers a retry when the first status load fails", async () => {
    laravelRustStatus.mockRejectedValueOnce(new Error("daemon not running"));
    const w = await mountCard();
    expect(toastError).toHaveBeenCalledWith("Could not load Laravel Rust status", "daemon not running");
    expect(w.get('[data-testid="laravel-rust-error"]').text()).toContain("daemon not running");
    await w.get('[data-testid="laravel-rust-error"] button').trigger("click");
    await flushPromises();
    expect(laravelRustStatus).toHaveBeenCalledTimes(2);
    expect(w.find('[data-testid="laravel-rust-error"]').exists()).toBe(false);
    expect(w.get('[data-testid="laravel-rust-address"]').text()).toBe("127.0.0.1:8100");
  });

  it("hides the manual command when Yerd manages the process", async () => {
    laravelRustStatus.mockResolvedValue(status({ managed: true }));
    const w = await mountCard();
    expect(w.get('[aria-label="Run with Yerd"]').attributes("aria-checked")).toBe("true");
    expect(w.find('[data-testid="laravel-rust-manual"]').exists()).toBe(false);
  });

  it("warns with a copyable snippet only when the hint is present", async () => {
    expect((await mountCard()).find('[data-testid="laravel-rust-hint"]').exists()).toBe(false);
    laravelRustStatus.mockResolvedValue(status({ trust_proxies_hint: HINT }));
    const w = await mountCard();
    expect(w.get('[data-testid="laravel-rust-hint"]').text()).toContain(HINT);
    await w.get('[aria-label="Copy snippet"]').trigger("click");
    await flushPromises();
    expect(clipboardWriteText).toHaveBeenCalledWith(HINT);
  });

  it("toggles serving, refetches and reports the process change", async () => {
    const w = await mountCard();
    laravelRustStatus.mockResolvedValue(status({ managed: true }));
    await w.get('[aria-label="Run with Yerd"]').trigger("click");
    await flushPromises();
    expect(setLaravelRustServer).toHaveBeenCalledWith("app", true);
    expect(laravelRustStatus).toHaveBeenCalledTimes(2);
    expect(w.emitted("processesChanged")).toHaveLength(1);
    expect(w.get('[aria-label="Run with Yerd"]').attributes("aria-checked")).toBe("true");
  });

  it("toasts a failed toggle and still refetches", async () => {
    setLaravelRustServer.mockRejectedValue(new Error("port 8100 is already used by process web"));
    const w = await mountCard();
    await w.get('[aria-label="Run with Yerd"]').trigger("click");
    await flushPromises();
    expect(toastError).toHaveBeenCalledWith(
      "Couldn't start serving with Yerd",
      "port 8100 is already used by process web",
    );
    expect(w.emitted("processesChanged")).toBeUndefined();
    expect(laravelRustStatus).toHaveBeenCalledTimes(2);
  });

  it("refetches for a newly selected site", async () => {
    const w = await mountCard();
    await w.setProps({ site: { name: "other" } });
    await flushPromises();
    expect(laravelRustStatus).toHaveBeenLastCalledWith("other");
  });
});
