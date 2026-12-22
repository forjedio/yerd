import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { computed, ref } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

const hostPlatform = ref("macos");
vi.mock("@/composables/usePlatform", () => ({
  loadPlatform: () => Promise.resolve(),
  usePlatform: () => ({
    platform: hostPlatform,
    isMac: computed(() => hostPlatform.value === "macos"),
    isLinux: computed(() => hostPlatform.value === "linux"),
  }),
}));

import LanView from "./LanView.vue";
import { useDaemon } from "@/composables/useDaemon";
import { resetResourceCache } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import type { LanSite, StatusReport } from "@/ipc/types";

const SERVING: LanSite = { site: "shop", port: 7400, url: "http://10.0.0.2:7400", listening: true };

let lanEnabled = false;
let addressFound = true;
let bootId = 1;
let lanSites: LanSite[] = [];

function report(): StatusReport {
  return {
    tld: "test",
    boot_id: bootId,
    uptime_secs: 10,
    lan_enabled: lanEnabled,
    ...(lanEnabled ? { lan_setup_bound: true } : {}),
    ...(lanEnabled && addressFound ? { lan_ip: "10.0.0.2" } : {}),
  } as unknown as StatusReport;
}

function stubIpc() {
  invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
    switch (cmd) {
      case "status":
        return Promise.resolve({ type: "status", report: report() });
      case "list_lan_sites":
        return Promise.resolve({
          type: "lan_sites",
          active: lanEnabled && addressFound,
          running: lanEnabled,
          sites: lanSites,
        });
      case "list_sites":
        return Promise.resolve({
          type: "sites",
          sites: [
            { name: "shop", document_root: "/s", php: "8.4", secure: false, kind: "linked" },
            { name: "blog", document_root: "/b", php: "8.4", secure: false, kind: "linked" },
          ],
        });
      case "list_parked":
        return Promise.resolve({ type: "parked", paths: [] });
      case "list_groups":
        return Promise.resolve({ type: "groups", order: [], members: {} });
      case "qr_svg":
        return Promise.resolve("<svg data-qr></svg>");
      case "set_site_lan":
        return Promise.resolve(
          args?.open
            ? { type: "lan_site", site: { site: args.site, port: 7401, listening: false } }
            : { type: "ok" },
        );
      case "set_lan_enabled":
        lanEnabled = args?.enabled === true;
        return Promise.resolve({ type: "ok" });
      case "restart_daemon":
        bootId += 1;
        return Promise.resolve({ type: "ok" });
      case "mint_remote_setup_code":
        return Promise.resolve({
          type: "remote_setup",
          code: "c",
          url: "http://10.0.0.2:1057/remote-setup?code=c",
          script_sha256: "f00d",
          expires_in_secs: 600,
        });
      default:
        return Promise.reject(new Error(`unexpected invoke ${cmd}`));
    }
  });
}

const mounted: VueWrapper[] = [];

async function mountView() {
  await useDaemon().refresh();
  const wrapper = mount(LanView, { attachTo: document.body, global: { stubs: { teleport: true } } });
  mounted.push(wrapper);
  await flushPromises();
  return wrapper;
}

function calls(cmd: string) {
  return invokeMock.mock.calls.filter((c) => c[0] === cmd);
}

beforeEach(() => {
  invokeMock.mockReset();
  resetResourceCache();
  lanEnabled = false;
  addressFound = true;
  bootId = 1;
  lanSites = [];
  hostPlatform.value = "macos";
  for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
  stubIpc();
});

afterEach(() => {
  while (mounted.length) mounted.pop()?.unmount();
  vi.useRealTimers();
});

describe("LanView", () => {
  it("shows LAN mode off with no status, no setup code and an empty site list", async () => {
    const w = await mountView();

    expect(w.get('[role="switch"]').attributes("aria-checked")).toBe("false");
    expect(w.find('[data-testid="lan-status"]').exists()).toBe(false);
    expect(w.get('[data-action="mint"]').attributes("disabled")).toBeDefined();
    expect(w.get('[data-testid="lan-sites"]').text()).toContain("No site is open on the LAN yet");
  });

  it("shows the address, the listener and each served site with its QR code", async () => {
    lanEnabled = true;
    lanSites = [SERVING, { site: "blog", port: 7401, url: "http://10.0.0.2:7401", listening: false }];
    const w = await mountView();

    const status = w.get('[data-testid="lan-status"]').text();
    expect(status).toContain("10.0.0.2");
    expect(status).toContain("Listening");
    expect(w.text()).toContain("macOS firewall");
    expect(w.get('[data-lan-site="shop"] [data-testid="lan-url"]').text()).toBe("http://10.0.0.2:7400");
    expect(w.find('[data-lan-site="shop"] [data-testid="qr-code"]').exists()).toBe(true);
    expect(calls("qr_svg")).toEqual([["qr_svg", { text: "http://10.0.0.2:7400" }]]);
    expect(w.get('[data-lan-site="blog"] [data-testid="lan-idle"]').text()).toContain("7401");
    expect(w.find('[data-lan-site="blog"] [data-testid="qr-code"]').exists()).toBe(false);
  });

  it("lists warnings under the site", async () => {
    lanEnabled = true;
    lanSites = [{ ...SERVING, warnings: [{ kind: "local_env_url", key: "APP_URL" }, { kind: "vite" }] }];
    const w = await mountView();

    const warnings = w.get('[data-testid="lan-warnings"]').text();
    expect(warnings).toContain("APP_URL in .env");
    expect(warnings).toContain("Vite");
  });

  it("opens a picked site and closes an open one", async () => {
    lanEnabled = true;
    lanSites = [SERVING];
    const w = await mountView();

    const options = w.get("select").findAll("option").map((o) => o.text());
    expect(options).toEqual(["Choose a site", "blog"]);
    await w.get("select").setValue("blog");
    await w.get('[data-action="open-site"]').trigger("click");
    await flushPromises();
    expect(calls("set_site_lan")).toContainEqual(["set_site_lan", { site: "blog", open: true }]);
    expect(w.find('[data-lan-site="blog"]').exists()).toBe(true);

    await w.get('[data-lan-site="shop"] [data-action="close"]').trigger("click");
    await flushPromises();
    expect(calls("set_site_lan")).toContainEqual(["set_site_lan", { site: "shop", open: false }]);
    expect(w.find('[data-lan-site="shop"]').exists()).toBe(false);
  });

  it("mints a setup code and shows the hash-checked command", async () => {
    lanEnabled = true;
    const w = await mountView();

    await w.get('[data-action="mint"]').trigger("click");
    await flushPromises();
    const cmd = w.get('[data-testid="lan-setup-command"]').text();
    expect(cmd).toContain("http://10.0.0.2:1057/remote-setup?code=c");
    expect(cmd).toContain('= "f00d" ]');
    expect(cmd).toContain("expires in 10 min");
  });

  it("turning LAN mode on saves it, restarts the daemon and waits for the new process", async () => {
    const w = await mountView();

    await w.get('[role="switch"]').trigger("click");
    await vi.waitFor(() => expect(w.find('[data-testid="lan-status"]').exists()).toBe(true), {
      timeout: 3000,
    });
    expect(calls("set_lan_enabled")).toEqual([["set_lan_enabled", { enabled: true }]]);
    expect(calls("restart_daemon")).toHaveLength(1);
    expect(w.get('[role="switch"]').attributes("aria-checked")).toBe("true");
  });

  it("follows a restart started outside the page", async () => {
    const w = await mountView();
    expect(w.get('[role="switch"]').attributes("aria-checked")).toBe("false");

    lanEnabled = true;
    bootId += 1;
    await useDaemon().refresh();
    await flushPromises();

    expect(w.get('[role="switch"]').attributes("aria-checked")).toBe("true");
    expect(w.find('[data-testid="lan-restart-needed"]').exists()).toBe(false);
  });

  it("shows LAN mode on with an unknown address and lets it be turned off", async () => {
    lanEnabled = true;
    addressFound = false;
    const w = await mountView();

    expect(w.get('[role="switch"]').attributes("aria-checked")).toBe("true");
    expect(w.get('[data-testid="lan-status"]').text()).toContain("Not found");
    expect(w.find('[data-testid="lan-restart-needed"]').exists()).toBe(false);
    expect(w.get('[data-action="mint"]').attributes("disabled")).toBeDefined();

    await w.get('[role="switch"]').trigger("click");
    await vi.waitFor(() => expect(calls("restart_daemon")).toHaveLength(1), { timeout: 3000 });
    expect(calls("set_lan_enabled")).toEqual([["set_lan_enabled", { enabled: false }]]);
  });
});

describe("LanView poll", () => {
  it("shows a site opened elsewhere without regenerating unchanged QR codes", async () => {
    vi.useFakeTimers();
    lanEnabled = true;
    lanSites = [SERVING];
    const w = await mountView();

    lanSites = [SERVING, { site: "blog", port: 7401, url: "http://10.0.0.2:7401", listening: true }];
    await vi.advanceTimersByTimeAsync(5000);

    expect(w.get('[data-lan-site="blog"] [data-testid="lan-url"]').text()).toBe("http://10.0.0.2:7401");
    expect(calls("qr_svg").filter((c) => c[1]?.text === SERVING.url)).toHaveLength(1);
  });

  it("drops a site closed elsewhere", async () => {
    vi.useFakeTimers();
    lanEnabled = true;
    lanSites = [SERVING];
    const w = await mountView();

    lanSites = [];
    await vi.advanceTimersByTimeAsync(5000);

    expect(w.find('[data-lan-site="shop"]').exists()).toBe(false);
    expect(w.find('[data-testid="qr-code"]').exists()).toBe(false);
    expect(w.get('[data-testid="lan-sites"]').text()).toContain("No site is open on the LAN yet");
  });

  it("reads the site list once on mount", async () => {
    vi.useFakeTimers();
    lanEnabled = true;
    await mountView();

    expect(calls("list_lan_sites")).toHaveLength(1);
  });

  it("keeps the list and shows no toast when a poll fails", async () => {
    vi.useFakeTimers();
    lanEnabled = true;
    lanSites = [SERVING];
    const w = await mountView();

    const base = invokeMock.getMockImplementation();
    invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) =>
      cmd === "list_lan_sites" ? Promise.reject(new Error("daemon gone")) : base?.(cmd, args),
    );
    await vi.advanceTimersByTimeAsync(5000);

    expect(w.find('[data-lan-site="shop"]').exists()).toBe(true);
    expect(useToast().toasts.value).toEqual([]);
  });

  it("does not bring back a site closed while a poll was in flight", async () => {
    vi.useFakeTimers();
    lanEnabled = true;
    lanSites = [SERVING];
    const w = await mountView();

    let resolvePoll: (value: unknown) => void = () => {};
    const base = invokeMock.getMockImplementation();
    invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) =>
      cmd === "list_lan_sites"
        ? new Promise((resolve) => {
            resolvePoll = resolve;
          })
        : base?.(cmd, args),
    );
    await vi.advanceTimersByTimeAsync(5000);
    expect(calls("list_lan_sites")).toHaveLength(2);

    await w.get('[data-lan-site="shop"] [data-action="close"]').trigger("click");
    await flushPromises();
    resolvePoll({ type: "lan_sites", active: true, running: true, sites: [SERVING] });
    await flushPromises();

    expect(w.find('[data-lan-site="shop"]').exists()).toBe(false);
  });

  it("does not let a poll older than a full reload replace its list", async () => {
    vi.useFakeTimers();
    lanEnabled = true;
    lanSites = [SERVING];
    const w = await mountView();

    let resolvePoll: (value: unknown) => void = () => {};
    let held = false;
    const base = invokeMock.getMockImplementation();
    invokeMock.mockImplementation((cmd: string, args?: Record<string, unknown>) => {
      if (cmd !== "list_lan_sites" || held) return base?.(cmd, args);
      held = true;
      return new Promise((resolve) => {
        resolvePoll = resolve;
      });
    });
    await vi.advanceTimersByTimeAsync(5000);
    expect(calls("list_lan_sites")).toHaveLength(2);

    lanSites = [];
    bootId += 1;
    await useDaemon().refresh();
    await flushPromises();
    expect(calls("list_lan_sites")).toHaveLength(3);
    expect(w.find('[data-lan-site="shop"]').exists()).toBe(false);

    resolvePoll({ type: "lan_sites", active: true, running: true, sites: [SERVING] });
    await flushPromises();

    expect(w.find('[data-lan-site="shop"]').exists()).toBe(false);
  });
});
