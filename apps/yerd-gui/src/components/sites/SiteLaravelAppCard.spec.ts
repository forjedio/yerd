import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const laravelRustStatus = vi.fn();
const setLaravelRustServer = vi.fn();
const laravelGoStatus = vi.fn();
const setLaravelGoServer = vi.fn();
vi.mock("@/ipc/client", () => ({
  laravelRustStatus: (...a: unknown[]) => laravelRustStatus(...a),
  setLaravelRustServer: (...a: unknown[]) => setLaravelRustServer(...a),
  laravelGoStatus: (...a: unknown[]) => laravelGoStatus(...a),
  setLaravelGoServer: (...a: unknown[]) => setLaravelGoServer(...a),
  IpcError: class IpcError extends Error {},
}));

const toastSuccess = vi.fn();
const toastError = vi.fn();
vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: toastSuccess, error: toastError }),
}));

import type { LaravelGoStatus, LaravelRustStatus } from "@/ipc/types";
import SiteLaravelAppCard from "./SiteLaravelAppCard.vue";

const COMMAND = "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev";
const HINT = 'middleware.trust_proxies(["127.0.0.1", "::1"]);';

function status(overrides: Partial<LaravelRustStatus> = {}): LaravelRustStatus {
  return { site: "app", port: 8100, managed: false, manual_command: COMMAND, ...overrides };
}

const GO_COMMAND = "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev";
const GO_HINT = 'm.Proxies = []string{"127.0.0.1", "::1"}';
const GO_PROBLEM =
  "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.";

function goStatus(overrides: Partial<LaravelGoStatus> = {}): LaravelGoStatus {
  return { site: "shop", port: 8101, managed: false, manual_command: GO_COMMAND, ...overrides };
}

async function mountGoCard(name = "shop") {
  const w = mount(SiteLaravelAppCard, { props: { site: { name }, framework: "laravel_go" } });
  await flushPromises();
  return w;
}

const clipboardWriteText = vi.fn();

async function mountCard(name = "app") {
  const w = mount(SiteLaravelAppCard, { props: { site: { name }, framework: "laravel_rust" } });
  await flushPromises();
  return w;
}

beforeEach(() => {
  laravelRustStatus.mockReset().mockResolvedValue(status());
  setLaravelRustServer.mockReset().mockResolvedValue(undefined);
  laravelGoStatus.mockReset().mockResolvedValue(goStatus());
  setLaravelGoServer.mockReset().mockResolvedValue(undefined);
  toastSuccess.mockReset();
  toastError.mockReset();
  clipboardWriteText.mockReset().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: { writeText: clipboardWriteText },
  });
});

describe("SiteLaravelAppCard for Laravel Rust", () => {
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

  it("doesn't refetch when the Sites poll passes a new object for the same site", async () => {
    const w = await mountCard();
    await w.setProps({ site: { name: "app" } });
    await flushPromises();
    expect(laravelRustStatus).toHaveBeenCalledTimes(1);
  });
});

describe("SiteLaravelAppCard for Laravel Go", () => {
  it("heads the card Laravel Go and shows the address and manual command", async () => {
    const w = await mountGoCard();
    expect(laravelGoStatus).toHaveBeenCalledWith("shop");
    expect(laravelRustStatus).not.toHaveBeenCalled();
    expect(w.get("h3").text()).toBe("Laravel Go");
    expect(w.find('[data-testid="laravel-go-card"]').exists()).toBe(true);
    expect(w.get('[data-testid="laravel-go-address"]').text()).toBe("127.0.0.1:8101");
    expect(w.get('[data-testid="laravel-go-manual"]').text()).toContain(GO_COMMAND);
  });

  it("toggles serving through setLaravelGoServer", async () => {
    const w = await mountGoCard();
    laravelGoStatus.mockResolvedValue(goStatus({ managed: true }));
    await w.get('[aria-label="Run with Yerd"]').trigger("click");
    await flushPromises();
    expect(setLaravelGoServer).toHaveBeenCalledWith("shop", true);
    expect(setLaravelRustServer).not.toHaveBeenCalled();
    expect(w.emitted("processesChanged")).toHaveLength(1);
    expect(w.find('[data-testid="laravel-go-manual"]').exists()).toBe(false);
  });

  it("names bootstrap/app.go in the hint and copies the m.Proxies snippet", async () => {
    laravelGoStatus.mockResolvedValue(goStatus({ trust_proxies_hint: GO_HINT }));
    const w = await mountGoCard();
    const hint = w.get('[data-testid="laravel-go-hint"]');
    expect(hint.text()).toContain("bootstrap/app.go");
    expect(hint.text()).toContain("inside the Middleware func");
    expect(hint.text()).toContain(GO_HINT);
    expect(hint.text()).not.toContain("src/app.rs");
    await w.get('[aria-label="Copy snippet"]').trigger("click");
    await flushPromises();
    expect(clipboardWriteText).toHaveBeenCalledWith(GO_HINT);
  });

  it("shows the daemon's Go problem with its fix", async () => {
    laravelGoStatus.mockResolvedValue(goStatus({ managed: true, go_problem: GO_PROBLEM }));
    const w = await mountGoCard();
    const block = w.get('[data-testid="laravel-go-go-problem"]');
    expect(block.attributes("role")).toBe("alert");
    expect(block.text()).toContain("Go needs attention");
    expect(block.text()).toContain(GO_PROBLEM);
    expect(block.text()).toContain("Install Go");
    expect(block.text()).toContain("`yerd install tool go`");
  });

  it("shows no Go problem block when Go is fine", async () => {
    const w = await mountGoCard();
    expect(w.find('[data-testid="laravel-go-go-problem"]').exists()).toBe(false);
  });

  it("toasts a failed load with the Laravel Go label", async () => {
    laravelGoStatus.mockRejectedValueOnce(new Error("daemon not running"));
    const w = await mountGoCard();
    expect(toastError).toHaveBeenCalledWith("Could not load Laravel Go status", "daemon not running");
    expect(w.get('[data-testid="laravel-go-error"]').text()).toContain("daemon not running");
  });

  it("refetches when the framework of the selected site changes", async () => {
    const w = await mountGoCard();
    await w.setProps({ framework: "laravel_rust" });
    await flushPromises();
    expect(laravelRustStatus).toHaveBeenCalledWith("shop");
    expect(w.get("h3").text()).toBe("Laravel Rust");
  });
});
