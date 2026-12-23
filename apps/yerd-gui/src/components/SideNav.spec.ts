import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createMemoryHistory, createRouter, type Router } from "vue-router";

import type { PhpPoolStatus, StatusReport } from "@/ipc/types";

const mocks = vi.hoisted(() => ({
  cachedUpdateStatus: vi.fn(),
  showMailsWindow: vi.fn(),
  insightsStatus: vi.fn(),
  hostPlatform: vi.fn(),
}));

vi.mock("@/composables/useDaemon", async () => {
  const { computed, ref } = await import("vue");
  const connected = ref<boolean | null>(null);
  const restarting = ref(false);
  const state = {
    connected,
    restarting,
    unreachable: computed(() => connected.value === false && !restarting.value),
    report: ref<StatusReport | null>(null),
  };
  return { useDaemon: () => state, daemonState: state };
});

vi.mock("@/ipc/client", () => ({
  cachedUpdateStatus: mocks.cachedUpdateStatus,
  showMailsWindow: mocks.showMailsWindow,
  insightsStatus: mocks.insightsStatus,
  hostPlatform: mocks.hostPlatform,
  getTitleBarStyle: vi.fn(async () => "auto"),
  setTitleBarStyle: vi.fn(async () => {}),
  setGuiMaximized: vi.fn(async () => {}),
  toggleWindowZoom: vi.fn(async () => {}),
  IpcError: class IpcError extends Error {},
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    label: "main",
    close: vi.fn(),
    minimize: vi.fn(),
    isMaximized: vi.fn(async () => false),
    toggleMaximize: vi.fn(async () => {}),
    isFocused: vi.fn(async () => true),
    onFocusChanged: vi.fn(async () => () => {}),
    onResized: vi.fn(async () => () => {}),
  }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  emit: vi.fn(async () => {}),
  listen: vi.fn(async () => () => {}),
}));

import * as daemonModule from "@/composables/useDaemon";
import { resetResourceCache } from "@/composables/useResource";

import SideNav from "./SideNav.vue";

const daemon = (
  daemonModule as unknown as {
    daemonState: {
      connected: { value: boolean | null };
      restarting: { value: boolean };
      report: { value: StatusReport | null };
    };
  }
).daemonState;

const PATHS = [
  "/overview",
  "/sites",
  "/proxies",
  "/php",
  "/node",
  "/tooling",
  "/services",
  "/mail",
  "/insights",
  "/integrations",
  "/doctor",
  "/general",
];

function makeReport(overrides: Partial<StatusReport> = {}): StatusReport {
  return {
    sites: { parked: 5, linked: 2, secured: 0 },
    daemon_version: "2.1.0",
    mail: { unread: 0 },
    shared_sites: 0,
    node_updates: 0,
    ca: { trusted_system: true },
    resolver_installed: true,
    http: { requested: 80, bound: 80, fell_back: false },
    https: { requested: 443, bound: 443, fell_back: false },
    ...overrides,
  } as unknown as StatusReport;
}

function phpRow(version: string, update: string | null): PhpPoolStatus {
  return {
    version,
    installed_patch: null,
    state: "stopped",
    pid: null,
    listen: null,
    rss_bytes: null,
    update_available: update,
  } as unknown as PhpPoolStatus;
}

let wrapper: ReturnType<typeof mount> | null = null;
let router: Router;

async function mountNav() {
  router = createRouter({
    history: createMemoryHistory(),
    routes: PATHS.map((path) => ({ path, component: { template: "<div />" } })),
  });
  await router.push("/overview");
  wrapper = mount(SideNav, { global: { plugins: [router] } });
  await flushPromises();
  return wrapper;
}

function labels(w: ReturnType<typeof mount>, list: string): string[] {
  return w
    .get(`[data-testid="${list}"]`)
    .findAll("a")
    .map((a) => a.get("span.truncate").text());
}

function row(w: ReturnType<typeof mount>, label: string) {
  const found = w.findAll("a").find((a) => a.text().startsWith(label));
  if (!found) throw new Error(`no nav row ${label}`);
  return found;
}

beforeEach(() => {
  vi.clearAllMocks();
  resetResourceCache();
  daemon.connected.value = true;
  daemon.restarting.value = false;
  daemon.report.value = makeReport();
  mocks.cachedUpdateStatus.mockResolvedValue({ available: false });
  mocks.insightsStatus.mockResolvedValue({ open_issues: 0 });
  mocks.hostPlatform.mockResolvedValue("macos");
  mocks.showMailsWindow.mockResolvedValue(undefined);
});

afterEach(() => {
  wrapper?.unmount();
  wrapper = null;
});

describe("SideNav", () => {
  it("lists the views in draft order with Doctor and Settings pinned", async () => {
    const w = await mountNav();

    expect(labels(w, "nav-main")).toEqual([
      "Overview",
      "Sites",
      "Proxies",
      "PHP",
      "Node",
      "Tooling",
      "Services",
      "Mail",
      "Insights",
      "LAN",
      "Share",
    ]);
    expect(labels(w, "nav-pinned")).toEqual(["Doctor", "Settings"]);
  });

  it("has no section headings", async () => {
    const w = await mountNav();

    for (const heading of ["General", "Environment", "Developer", "Integrations", "System"]) {
      expect(w.text()).not.toContain(heading);
    }
  });

  it("counts parked plus linked sites on the Sites row", async () => {
    const w = await mountNav();

    expect(row(w, "Sites").get('[data-testid="nav-badge"]').text()).toBe("7");
  });

  it("opens the mail viewer from the Mail pill without navigating", async () => {
    daemon.report.value = makeReport({ mail: { unread: 4 } } as Partial<StatusReport>);
    const w = await mountNav();

    await row(w, "Mail").get('[data-testid="nav-badge"]').trigger("click");
    await flushPromises();

    expect(mocks.showMailsWindow).toHaveBeenCalledOnce();
    expect(router.currentRoute.value.path).toBe("/overview");
    expect(row(w, "Mail").get('[data-testid="nav-badge"]').attributes("title")).toBe(
      "Open mail viewer",
    );
  });

  it("badges Insights with the open-issue count from insights_status", async () => {
    mocks.insightsStatus.mockResolvedValue({ open_issues: 3 });
    const w = await mountNav();

    expect(row(w, "Insights").get('[data-testid="nav-badge"]').text()).toBe("3");
    expect(row(w, "Insights").find('[data-testid="nav-state"]').exists()).toBe(false);
  });

  it("hides the Insights badge at zero open issues", async () => {
    const w = await mountNav();

    expect(row(w, "Insights").find('[data-testid="nav-badge"]').exists()).toBe(false);
  });

  it("omits the Insights badge while there is no status report", async () => {
    mocks.insightsStatus.mockResolvedValue({ open_issues: 5 });
    daemon.report.value = null;
    const w = await mountNav();

    expect(row(w, "Insights").find('[data-testid="nav-badge"]').exists()).toBe(false);
  });

  it("links Insights to /insights", async () => {
    const w = await mountNav();

    expect(row(w, "Insights").attributes("href")).toBe("/insights");
  });

  it("marks Doctor when a privilege needs elevating", async () => {
    daemon.report.value = makeReport({ resolver_installed: false });
    const w = await mountNav();

    expect(row(w, "Doctor").find('[data-testid="nav-warn"]').exists()).toBe(true);
  });

  it("leaves Doctor unmarked when everything is elevated", async () => {
    const w = await mountNav();

    expect(row(w, "Doctor").find('[data-testid="nav-warn"]').exists()).toBe(false);
  });

  it("shows PHP and Node update counts", async () => {
    daemon.report.value = makeReport({
      node_updates: 3,
      php: [phpRow("8.4", "8.4.9"), phpRow("8.3", "8.3.20"), phpRow("8.2", null)],
    });
    const w = await mountNav();

    expect(row(w, "PHP").get('[data-testid="nav-badge-count"]').text()).toBe("2");
    expect(row(w, "Node").get('[data-testid="nav-badge-count"]').text()).toBe("3");
  });

  it("updates the PHP badge from the status report without fetching list_php", async () => {
    daemon.report.value = makeReport({ php: [phpRow("8.4", null)] });
    const w = await mountNav();
    expect(row(w, "PHP").find('[data-testid="nav-badge"]').exists()).toBe(false);

    daemon.report.value = makeReport({ php: [phpRow("8.4", "8.4.9")] });
    await flushPromises();
    expect(row(w, "PHP").get('[data-testid="nav-badge-count"]').text()).toBe("1");

    daemon.report.value = makeReport({ php: [phpRow("8.4", null)] });
    await flushPromises();
    expect(row(w, "PHP").find('[data-testid="nav-badge"]').exists()).toBe(false);
  });

  it.each([
    ["PHP", { php: [phpRow("8.4", "8.4.9")] }],
    ["Node", { node_updates: 1 }],
    ["Tooling", { tool_updates: 1 }],
    ["Services", { service_updates: 1 }],
  ] as const)("styles and labels the %s badge as an update", async (label, overrides) => {
    daemon.report.value = makeReport(overrides as Partial<StatusReport>);
    const w = await mountNav();

    const badge = row(w, label).get('[data-testid="nav-badge"]');
    expect(badge.classes()).toContain("text-brand");
    expect(badge.attributes("title")).toBe("1 update available");
    expect(badge.get(".sr-only").text()).toBe("1 update available");
  });

  it("keeps the Sites, Mail and Insights badges as plain counts", async () => {
    daemon.report.value = makeReport({ mail: { unread: 4 } } as Partial<StatusReport>);
    mocks.insightsStatus.mockResolvedValue({ open_issues: 3 });
    const w = await mountNav();

    for (const [label, count] of [
      ["Sites", "7"],
      ["Mail", "4"],
      ["Insights", "3"],
    ]) {
      const badge = row(w, label).get('[data-testid="nav-badge"]');
      expect(badge.classes()).toContain("bg-border");
      expect(badge.find('[data-testid="nav-badge-count"]').exists()).toBe(false);
      expect(badge.find(".sr-only").exists()).toBe(false);
      expect(badge.text()).toBe(count);
    }
  });

  it("badges Tooling with the tool update count and hides it at zero", async () => {
    const quiet = await mountNav();
    expect(row(quiet, "Tooling").find('[data-testid="nav-badge"]').exists()).toBe(false);
    quiet.unmount();

    daemon.report.value = makeReport({ tool_updates: 2 });
    const w = await mountNav();
    expect(row(w, "Tooling").get('[data-testid="nav-badge-count"]').text()).toBe("2");
  });

  it("badges Services with the service update count and hides it at zero", async () => {
    const quiet = await mountNav();
    expect(row(quiet, "Services").find('[data-testid="nav-badge"]').exists()).toBe(false);
    quiet.unmount();

    daemon.report.value = makeReport({ service_updates: 1 });
    const w = await mountNav();
    expect(row(w, "Services").get('[data-testid="nav-badge-count"]').text()).toBe("1");
  });

  it("badges Settings when a Yerd update is available", async () => {
    mocks.cachedUpdateStatus.mockResolvedValue({ available: true });
    const w = await mountNav();

    const badge = row(w, "Settings").get('[data-testid="nav-badge"]');
    expect(badge.get('[data-testid="nav-badge-count"]').text()).toBe("1");
    expect(badge.classes()).toContain("text-brand");
    expect(badge.attributes("title")).toBe("Update available");
  });

  it.each([
    [true, "Running"],
    [false, "Unreachable"],
    [null, "Connecting…"],
  ] as const)("reads the daemon status line when connected is %s", async (connected, text) => {
    daemon.connected.value = connected;
    const w = await mountNav();

    expect(w.get('[data-testid="daemon-status"]').text()).toBe(text);
    expect(w.find('[data-testid="daemon-version"]').exists()).toBe(connected === true);
  });

  it("reads Connecting, not Unreachable, while a deliberate restart drops the socket", async () => {
    daemon.connected.value = false;
    daemon.restarting.value = true;
    const w = await mountNav();

    expect(w.get('[data-testid="daemon-status"]').text()).toBe("Connecting…");
  });

  it("renders the window controls inside the sidebar", async () => {
    const w = await mountNav();

    expect(w.get("nav").find('button[aria-label="Close"]').exists()).toBe(true);
    expect(w.get("nav").find('[data-tauri-drag-region="deep"]').exists()).toBe(true);
  });
});
