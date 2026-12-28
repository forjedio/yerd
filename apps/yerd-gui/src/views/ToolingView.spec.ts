import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h } from "vue";

const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

const revealMock = vi.fn();
vi.mock("@tauri-apps/plugin-opener", () => ({
  revealItemInDir: (...args: unknown[]) => revealMock(...args),
  openUrl: vi.fn(),
  openPath: vi.fn(),
}));

import ToolingView from "./ToolingView.vue";
import { useDaemon } from "@/composables/useDaemon";
import { useOperations } from "@/composables/useOperations";
import { resetResourceCache, useResource } from "@/composables/useResource";
import { useToast } from "@/composables/useToast";
import type { StatusReport, ToolStatus } from "@/ipc/types";

const Pass = { template: "<div><slot /></div>" };
const MenuStub = {
  props: ["open"],
  emits: ["update:open"],
  template: "<div><slot /></div>",
};
const ItemStub = {
  props: ["disabled"],
  emits: ["select"],
  template:
    '<div role="menuitem" :data-disabled="disabled ? \'\' : undefined" @click="disabled || $emit(\'select\')"><slot /></div>',
};

const NAMES: Record<string, string> = {
  node: "Node.js",
  composer: "Composer",
  bun: "Bun",
  pnpm: "pnpm",
  laravel: "Laravel Installer",
  "wp-cli": "WP-CLI",
  rustup: "rustup",
  go: "Go",
  "laravel-cli": "Laravel CLI",
  adminer: "Adminer",
  cloudflared: "cloudflared",
};

const BINS: Record<string, string[]> = {
  node: ["node", "npm", "npx"],
  composer: ["composer"],
  bun: ["bun", "bunx"],
  pnpm: ["pnpm", "pnpx"],
  laravel: ["laravel"],
  "wp-cli": ["wp"],
  rustup: ["rustup", "cargo", "rustc"],
  go: ["go", "gofmt"],
  "laravel-cli": [],
  adminer: [],
};

function tool(id: string, extra: Partial<ToolStatus> = {}): ToolStatus {
  return {
    id,
    display_name: NAMES[id] ?? id,
    installed: false,
    version: null,
    binaries: BINS[id] ?? [id],
    ...extra,
  };
}

function installed(id: string, version: string, extra: Partial<ToolStatus> = {}): ToolStatus {
  return tool(id, { installed: true, version, ...extra });
}

interface Job {
  lines: string[];
  final: { state: "succeeded" | "failed" | "cancelled"; error?: string } | null;
}

let job: Job = { lines: [], final: null };

function statusReport(extra: Partial<StatusReport> = {}): StatusReport {
  return {
    tld: "test",
    resolver_installed: true,
    http: { requested: 80, bound: 80, fell_back: false },
    https: { requested: 443, bound: 443, fell_back: false },
    ...extra,
  } as unknown as StatusReport;
}

function stubIpc(opts: {
  tools: ToolStatus[];
  after?: ToolStatus[];
  checked?: ToolStatus[];
  checkError?: string;
  report?: () => Partial<StatusReport>;
  finals?: Record<string, Job["final"]>;
}) {
  let current = opts.tools;
  let activeTool: string | undefined;
  job = { lines: [], final: null };
  invokeMock.mockImplementation((cmd: string, args?: { tool?: string }) => {
    switch (cmd) {
      case "list_tools":
        return Promise.resolve({ type: "tools", tools: current });
      case "check_tool_updates":
        if (opts.checkError) return Promise.reject(new Error(opts.checkError));
        current = opts.checked ?? current;
        return Promise.resolve({ type: "tools", tools: current });
      case "status":
        return Promise.resolve({ type: "status", report: statusReport(opts.report?.()) });
      case "install_tool_streamed":
        activeTool = args?.tool;
        current = opts.after ?? current;
        return Promise.resolve({ type: "job_started", job_id: "j1" });
      case "uninstall_tool":
        current = opts.after ?? current;
        return Promise.resolve({ type: "ok" });
      case "job_status": {
        const log = job.lines;
        job.lines = [];
        const final = (activeTool !== undefined ? opts.finals?.[activeTool] : undefined) ?? job.final;
        return Promise.resolve({
          type: "job_progress",
          state: final?.state ?? "running",
          phase: "",
          log,
          next_cursor: 1,
          error: final?.error ?? null,
        });
      }
      default:
        return Promise.reject(new Error(`unexpected invoke ${cmd}`));
    }
  });
}

const mounted: VueWrapper[] = [];

async function mountView() {
  const wrapper = mount(ToolingView, {
    attachTo: document.body,
    global: {
      stubs: {
        teleport: true,
        RouterLink: true,
        DialogPortal: Pass,
        AlertDialogPortal: Pass,
        DropdownMenu: MenuStub,
        DropdownMenuTrigger: Pass,
        DropdownMenuContent: Pass,
        DropdownMenuItem: ItemStub,
      },
    },
  });
  mounted.push(wrapper);
  await flushPromises();
  return wrapper;
}

const TAB_LABELS = { installed: "Installed", updates: "Updates", available: "Available", all: "All" };

function tabRadio(wrapper: VueWrapper, tab: keyof typeof TAB_LABELS) {
  const r = wrapper
    .get('[data-testid="tooling-toolbar"]')
    .findAll('[role="radio"]')
    .find((x) => x.text().startsWith(TAB_LABELS[tab]));
  if (!r) throw new Error(`no ${tab} tab`);
  return r;
}

async function openTab(wrapper: VueWrapper, tab: keyof typeof TAB_LABELS): Promise<void> {
  await tabRadio(wrapper, tab).trigger("click");
  await flushPromises();
}

function tabCount(wrapper: VueWrapper, tab: keyof typeof TAB_LABELS) {
  return tabRadio(wrapper, tab).get('[data-testid="segment-count"]');
}

function sectionOrder(wrapper: VueWrapper): string[] {
  return wrapper
    .findAll('section[data-testid^="tooling-section-"]')
    .map((x) => x.attributes("data-testid")!.replace("tooling-section-", ""));
}

function tileIds(wrapper: VueWrapper): string[] {
  return wrapper
    .findAll('[data-testid^="tool-tile-"], [data-testid^="tool-card-"][data-state]')
    .map((x) => x.attributes("data-testid")!.replace(/^tool-(tile|card)-/, ""));
}

function menuItem(wrapper: VueWrapper, testId: string) {
  return wrapper.get(`[data-testid="${testId}"]`);
}

function buttonIn(wrapper: VueWrapper, testId: string, label: string) {
  const b = wrapper
    .get(`[data-testid="${testId}"]`)
    .findAll("button")
    .find((x) => x.text().trim() === label);
  if (!b) throw new Error(`${label} button not rendered in ${testId}`);
  return b;
}

function confirmButton(wrapper: VueWrapper, label: string) {
  const b = wrapper
    .get('[role="alertdialog"]')
    .findAll("button")
    .find((x) => x.text().trim() === label);
  if (!b) throw new Error(`${label} button not rendered in the confirm`);
  return b;
}

function dialogClose(wrapper: VueWrapper) {
  const b = wrapper
    .get('[role="dialog"]')
    .findAll("button")
    .find((x) => x.text().trim() === "Close");
  if (!b) throw new Error("Close button not rendered in the log dialog");
  return b;
}

function callsOf(cmd: string) {
  return invokeMock.mock.calls.filter((c) => c[0] === cmd);
}

function toasts() {
  return useToast().toasts.value.map((t) => ({ title: t.title, detail: t.detail }));
}

async function finishJob(
  final: NonNullable<Job["final"]>,
  title: string,
): Promise<void> {
  job.final = final;
  await vi.waitFor(() => expect(toasts().map((t) => t.title)).toContain(title), {
    timeout: 2000,
  });
  await flushPromises();
}

function logText(wrapper: VueWrapper) {
  return wrapper.get('[data-testid="tool-install-log"]').text();
}

describe("ToolingView", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    revealMock.mockReset();
    resetResourceCache();
    useDaemon().report.value = null;
    for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
    const ops = useOperations();
    ops.active.value.forEach((o) => ops.end(o.id));
  });

  afterEach(() => {
    mounted.forEach((w) => w.unmount());
    mounted.length = 0;
    document.body.innerHTML = "";
    const ops = useOperations();
    ops.active.value.forEach((o) => ops.end(o.id));
  });

  it("leaves Node to the Node page, installed or not", async () => {
    for (const nodeInstalled of [true, false]) {
      resetResourceCache();
      stubIpc({
        tools: [
          nodeInstalled ? installed("node", "22.9.0") : tool("node"),
          installed("composer", "2.8.4"),
          tool("bun"),
        ],
      });
      const wrapper = await mountView();
      await openTab(wrapper, "all");
      expect(wrapper.find('[data-testid="tool-tile-node"]').exists()).toBe(false);
      expect(wrapper.find('[data-testid="tool-card-node"]').exists()).toBe(false);
      expect(tabCount(wrapper, "installed").text()).toBe("1");
      expect(tabCount(wrapper, "available").text()).toBe("1");
      expect(tabCount(wrapper, "all").text()).toBe("2");
    }
  });

  it("renders installed tiles and available cards with versions, commands and descriptions", async () => {
    stubIpc({
      tools: [installed("composer", "2.8.4"), installed("pnpm", "10.4.1"), tool("bun")],
    });
    const wrapper = await mountView();
    const composer = wrapper.get('[data-testid="tool-tile-composer"]').text();
    expect(composer).toContain("Co");
    expect(composer).toContain("Composer");
    expect(composer).toContain("2.8.4");
    expect(wrapper.get('[data-testid="tool-tile-pnpm"]').text()).toContain("pnpm pnpx");
    expect(wrapper.find('[data-testid="tool-card-bun"]').exists()).toBe(false);
    expect(wrapper.text()).toContain("Node.js is managed from the Node page");
    await openTab(wrapper, "available");
    const bun = wrapper.get('[data-testid="tool-card-bun"]');
    expect(bun.text()).toContain("Fast JavaScript runtime and package manager");
    expect(bun.text()).toContain("bun bunx");
    expect(bun.attributes("data-state")).toBe("idle");
    expect(wrapper.find('[data-testid="tool-tile-composer"]').exists()).toBe(false);
  });

  it("opens on Installed on every mount", async () => {
    stubIpc({ tools: [installed("composer", "2.8.4"), tool("bun")] });
    const first = await mountView();
    expect(tabRadio(first, "installed").attributes("aria-checked")).toBe("true");
    await openTab(first, "available");
    expect(tabRadio(first, "available").attributes("aria-checked")).toBe("true");
    first.unmount();
    mounted.splice(mounted.indexOf(first), 1);
    const second = await mountView();
    expect(tabRadio(second, "installed").attributes("aria-checked")).toBe("true");
    expect(second.find('[data-testid="tool-tile-composer"]').exists()).toBe(true);
  });

  it("counts every tab and paints a non-zero Updates count amber", async () => {
    stubIpc({
      tools: [
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("pnpm", "10.4.1"),
        tool("bun"),
      ],
    });
    const wrapper = await mountView();
    expect(tabCount(wrapper, "installed").text()).toBe("2");
    expect(tabCount(wrapper, "updates").text()).toBe("1");
    expect(tabCount(wrapper, "updates").classes()).toContain("text-warning");
    expect(tabCount(wrapper, "available").text()).toBe("1");
    expect(tabCount(wrapper, "all").text()).toBe("3");
    await openTab(wrapper, "updates");
    expect(tileIds(wrapper)).toEqual(["composer"]);
  });

  it("renders the sections in their fixed order, only non-empty ones", async () => {
    stubIpc({
      tools: [
        installed("adminer", "v6.3.2", { web_tool: { domain: "adminer.test", conflict: null } }),
        tool("zrok"),
        installed("node", "22.9.0"),
        installed("bun", "1.3.2"),
        tool("wp-cli"),
        installed("composer", "2.8.4"),
        installed("rustup", "1.29.0"),
      ],
    });
    const wrapper = await mountView();
    expect(sectionOrder(wrapper)).toEqual(["php", "javascript", "languages", "general"]);
    await openTab(wrapper, "all");
    expect(sectionOrder(wrapper)).toEqual(["php", "javascript", "languages", "tunnels", "general"]);
    expect(tileIds(wrapper)).toEqual(["composer", "wp-cli", "bun", "rustup", "zrok", "adminer"]);
    const heading = (c: string) =>
      wrapper.get(`[data-testid="tooling-section-${c}"] h2`).findAll("span").map((x) => x.text());
    expect(heading("php")).toEqual(["PHP", "2"]);
    expect(heading("tunnels")).toEqual(["Sharing Tunnels", "1"]);
  });

  it("stretches every tile to its row's height", async () => {
    stubIpc({
      tools: [installed("composer", "2.8.4"), tool("laravel"), installed("bun", "1.3.2"), tool("pnpm")],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    const tiles = wrapper.findAll('[data-testid^="tool-tile-"], [data-testid^="tool-card-"][data-state]');
    expect(tiles).toHaveLength(4);
    for (const t of tiles) {
      const grid = t.element.parentElement!.classList;
      expect(grid.contains("grid")).toBe(true);
      expect(grid.contains("items-stretch")).toBe(true);
      expect(grid.contains("items-start")).toBe(false);
    }
  });

  it("filters tiles by name, shows a no-match state and clears on Esc", async () => {
    stubIpc({
      tools: [installed("composer", "2.8.4"), installed("rustup", "1.29.0"), installed("bun", "1.3.2")],
    });
    const wrapper = await mountView();
    const input = wrapper.get('[data-testid="tooling-filter"] input');
    await input.setValue("  RUST ");
    expect(tileIds(wrapper)).toEqual(["rustup"]);
    expect(sectionOrder(wrapper)).toEqual(["languages"]);
    expect(tabCount(wrapper, "installed").text()).toBe("3");
    await input.setValue("zzz");
    expect(wrapper.get('[data-testid="tooling-no-match"]').text()).toContain('No tools match "zzz"');
    await input.trigger("keydown", { key: "Escape" });
    await flushPromises();
    expect((input.element as HTMLInputElement).value).toBe("");
    expect(tileIds(wrapper)).toEqual(["composer", "bun", "rustup"]);
  });

  it("switches to Available from Install tooling", async () => {
    stubIpc({ tools: [installed("composer", "2.8.4"), tool("bun")] });
    const wrapper = await mountView();
    expect(wrapper.find('header [data-testid="tooling-install-open"]').exists()).toBe(true);
    expect(
      wrapper.get('[data-testid="tooling-toolbar"]').find('[data-testid="tooling-install-open"]').exists(),
    ).toBe(false);
    await wrapper.get('[data-testid="tooling-install-open"]').trigger("click");
    await flushPromises();
    expect(tabRadio(wrapper, "available").attributes("aria-checked")).toBe("true");
    expect(tileIds(wrapper)).toEqual(["bun"]);
  });

  it("shows the Installed empty state, whose button opens Available", async () => {
    stubIpc({ tools: [tool("node"), tool("bun")] });
    const wrapper = await mountView();
    const empty = wrapper.get('[data-testid="tooling-empty-installed"]');
    expect(empty.text()).toContain("No tools installed yet");
    await buttonIn(wrapper, "tooling-empty-installed", "Install tooling").trigger("click");
    await flushPromises();
    expect(tileIds(wrapper)).toEqual(["bun"]);
  });

  it("shows the Updates empty state with the interval and last check", async () => {
    const checkedAt = Math.floor(Date.now() / 1000) - 7200;
    stubIpc({
      tools: [installed("composer", "2.8.4")],
      report: () => ({ tools_checked_at: checkedAt }),
    });
    useDaemon().report.value = statusReport({ tools_checked_at: checkedAt });
    const wrapper = await mountView();
    await openTab(wrapper, "updates");
    const empty = wrapper.get('[data-testid="tooling-empty-updates"]');
    expect(empty.text()).toContain("Everything's up to date");
    expect(empty.text()).toContain("every 12 hours");
    expect(wrapper.get('[data-testid="tooling-updates-last-checked"]').text()).toBe(
      "Last checked 2 hours ago.",
    );
    await buttonIn(wrapper, "tooling-empty-updates", "Check for updates").trigger("click");
    await flushPromises();
    expect(callsOf("check_tool_updates")).toHaveLength(1);
  });

  it("shows the Available empty state when everything is installed", async () => {
    stubIpc({ tools: [installed("bun", "1.3.2")] });
    const wrapper = await mountView();
    await openTab(wrapper, "available");
    expect(wrapper.get('[data-testid="tooling-empty-available"]').text()).toContain(
      "Everything's installed",
    );
  });

  it("checks for updates and replaces the tiles", async () => {
    let checkedAt: number | undefined;
    stubIpc({
      tools: [installed("composer", "2.8.4")],
      checked: [installed("composer", "2.8.4", { update_available: "2.8.5" })],
      report: () => ({ tools_checked_at: checkedAt }),
    });
    const wrapper = await mountView();
    const listsBefore = callsOf("list_tools").length;
    checkedAt = Math.floor(Date.now() / 1000);
    const button = wrapper.get('[data-testid="tooling-check-updates"]');
    await button.trigger("click");
    expect(button.attributes("disabled")).toBeDefined();
    await flushPromises();
    expect(callsOf("check_tool_updates")).toHaveLength(1);
    expect(callsOf("status").length).toBeGreaterThan(0);
    expect(wrapper.get('[data-testid="tool-update-composer"]').text()).toBe("→ 2.8.5");
    expect(wrapper.find('[data-testid="tooling-checked-at"]').exists()).toBe(false);
    expect(button.attributes("disabled")).toBeUndefined();
    expect(callsOf("list_tools").length).toBe(listsBefore);
    expect(toasts()).toEqual([]);
  });

  it("says the servers were unreachable when the check time doesn't move", async () => {
    const checkedAt = Math.floor(Date.now() / 1000) - 7200;
    stubIpc({
      tools: [installed("composer", "2.8.4")],
      checked: [installed("composer", "2.8.4")],
      report: () => ({ tools_checked_at: checkedAt }),
    });
    useDaemon().report.value = statusReport({ tools_checked_at: checkedAt });
    const wrapper = await mountView();
    await wrapper.get('[data-testid="tooling-check-updates"]').trigger("click");
    await flushPromises();
    expect(callsOf("check_tool_updates")).toHaveLength(1);
    expect(toasts()).toEqual([
      { title: "Couldn't reach the update servers. Try again later.", detail: undefined },
    ]);
  });

  it("toasts when the update check fails", async () => {
    stubIpc({ tools: [installed("composer", "2.8.4")], checkError: "offline" });
    const wrapper = await mountView();
    await wrapper.get('[data-testid="tooling-check-updates"]').trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual({ title: "Couldn't check for updates", detail: "offline" });
  });

  it("re-lists once when the daemon's check time moves while open", async () => {
    useDaemon().report.value = statusReport({ tools_checked_at: 100 });
    stubIpc({ tools: [installed("composer", "2.8.4")] });
    const wrapper = await mountView();
    expect(callsOf("list_tools")).toHaveLength(1);
    useDaemon().report.value = statusReport({ tools_checked_at: 100 });
    await flushPromises();
    expect(callsOf("list_tools")).toHaveLength(1);
    useDaemon().report.value = statusReport({ tools_checked_at: 200 });
    await flushPromises();
    expect(callsOf("list_tools")).toHaveLength(2);
    expect(wrapper.find('[data-testid="tool-tile-composer"]').exists()).toBe(true);
  });

  it("shows a visible Update on an update tile and keeps Uninstall in its menu", async () => {
    stubIpc({
      tools: [
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("pnpm", "10.4.1"),
      ],
    });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-composer"]');
    expect(tile.classes()).toContain("border-warning/50");
    expect(wrapper.get('[data-testid="tool-update-composer"]').text()).toBe("→ 2.8.5");
    const composerUpdate = buttonIn(wrapper, "tool-tile-composer", "Update");
    expect(composerUpdate.attributes("title")).toBe("Update to 2.8.5");
    expect(composerUpdate.attributes("disabled")).toBeUndefined();
    expect(tile.find('[data-testid="tool-menu-update-composer"]').exists()).toBe(false);
    expect(tile.find('[data-testid="tool-menu-uninstall-composer"]').exists()).toBe(true);
  });

  it("puts a disabled Update with its reason in an up-to-date tile's menu", async () => {
    stubIpc({ tools: [installed("pnpm", "10.4.1")] });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-pnpm"]');
    expect(tile.find('[data-testid="tool-update-pnpm"]').exists()).toBe(false);
    expect(tile.findAll("button").some((b) => b.text().trim() === "Update")).toBe(false);
    const item = menuItem(wrapper, "tool-menu-update-pnpm");
    expect(item.attributes("data-disabled")).toBeDefined();
    expect(item.attributes("title")).toBe("Up to date");
    expect(item.text()).toContain("Up to date");
  });

  it("opens the log on Update and toasts the refreshed version", async () => {
    stubIpc({
      tools: [installed("composer", "1.0.0", { update_available: "2.0.0" })],
      after: [installed("composer", "2.0.0")],
    });
    job.lines = ["Installing Composer…"];
    const wrapper = await mountView();
    await buttonIn(wrapper, "tool-tile-composer", "Update").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "composer" });
    expect(wrapper.get('[data-testid="tool-install-title"]').text()).toBe("Updating Composer");
    expect(logText(wrapper)).toContain("Installing Composer…");
    await finishJob({ state: "succeeded" }, "Updated Composer 2.0.0");
    expect(toasts()).toContainEqual({
      title: "Updated Composer 2.0.0",
      detail: "composer is on your PATH",
    });
  });

  it("shows Update all only when an installed tool has an update", async () => {
    stubIpc({ tools: [installed("composer", "2.8.4"), tool("bun")] });
    let wrapper = await mountView();
    expect(wrapper.find('[data-testid="tooling-update-all"]').exists()).toBe(false);
    resetResourceCache();
    stubIpc({ tools: [installed("composer", "2.8.4", { update_available: "2.8.5" })] });
    wrapper = await mountView();
    const button = wrapper.get('[data-testid="tooling-update-all"]');
    expect(button.text()).toBe("Update all");
    expect(button.attributes("disabled")).toBeUndefined();
    resetResourceCache();
    stubIpc({ tools: [installed("laravel", "5.10.0", { update_available: "5.11.0" })] });
    wrapper = await mountView();
    expect(wrapper.find('[data-testid="tooling-update-all"]').exists()).toBe(false);
  });

  it("updates every tool in tile order and carries on past a failure", async () => {
    stubIpc({
      tools: [
        installed("bun", "1.3.1", { update_available: "1.3.2" }),
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("pnpm", "10.0.0", { update_available: "10.1.0" }),
      ],
      finals: {
        composer: { state: "succeeded" },
        pnpm: { state: "failed", error: "network down" },
        bun: { state: "succeeded" },
      },
    });
    const wrapper = await mountView();
    const button = wrapper.get('[data-testid="tooling-update-all"]');
    await button.trigger("click");
    expect(button.attributes("disabled")).toBeDefined();
    expect(buttonIn(wrapper, "tool-tile-bun", "Update").attributes("disabled")).toBeDefined();
    await vi.waitFor(
      () =>
        expect(callsOf("install_tool_streamed").map((c) => c[1])).toEqual([
          { tool: "composer" },
          { tool: "pnpm" },
          { tool: "bun" },
        ]),
      { timeout: 2000 },
    );
    await vi.waitFor(
      () => expect(toasts().some((t) => t.title.startsWith("Updated Bun"))).toBe(true),
      { timeout: 2000 },
    );
    await flushPromises();
    const titles = toasts().map((t) => t.title);
    expect(titles).toContain("Install of pnpm failed");
    expect(titles.some((t) => t.startsWith("Updated Composer"))).toBe(true);
    expect(titles.some((t) => t.startsWith("Updated Bun"))).toBe(true);
    expect(wrapper.get('[data-testid="tooling-update-all"]').attributes("disabled")).toBeUndefined();
  });

  it("opens the log once for the run", async () => {
    stubIpc({
      tools: [
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("bun", "1.3.1", { update_available: "1.3.2" }),
      ],
    });
    job.lines = ["Installing Composer…"];
    const wrapper = await mountView();
    await wrapper.get('[data-testid="tooling-update-all"]').trigger("click");
    await flushPromises();
    expect(wrapper.find('[role="dialog"]').exists()).toBe(true);
    await dialogClose(wrapper).trigger("click");
    await flushPromises();
    job.final = { state: "succeeded" };
    await vi.waitFor(() => expect(callsOf("install_tool_streamed")).toHaveLength(2), {
      timeout: 2000,
    });
    expect(wrapper.find('[role="dialog"]').exists()).toBe(false);
    await vi.waitFor(
      () => expect(toasts().some((t) => t.title.startsWith("Updated Bun"))).toBe(true),
      { timeout: 2000 },
    );
    await flushPromises();
  });

  it("keeps Update all running and the tiles locked after a remount", async () => {
    stubIpc({
      tools: [
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("bun", "1.3.1", { update_available: "1.3.2" }),
      ],
    });
    const first = await mountView();
    await first.get('[data-testid="tooling-update-all"]').trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")).toHaveLength(1);
    first.unmount();
    mounted.splice(mounted.indexOf(first), 1);
    const wrapper = await mountView();
    const button = wrapper.get('[data-testid="tooling-update-all"]');
    expect(button.attributes("disabled")).toBeDefined();
    expect(button.find(".animate-spin").exists()).toBe(true);
    expect(buttonIn(wrapper, "tool-tile-composer", "Update").attributes("disabled")).toBeDefined();
    expect(buttonIn(wrapper, "tool-tile-bun", "Update").attributes("disabled")).toBeDefined();
    job.final = { state: "succeeded" };
    await vi.waitFor(
      () => expect(toasts().some((t) => t.title.startsWith("Updated Bun"))).toBe(true),
      { timeout: 2000 },
    );
    await flushPromises();
    expect(callsOf("install_tool_streamed").map((c) => c[1])).toEqual([
      { tool: "composer" },
      { tool: "bun" },
    ]);
    expect(button.attributes("disabled")).toBeUndefined();
    expect(button.find(".animate-spin").exists()).toBe(false);
    expect(buttonIn(wrapper, "tool-tile-composer", "Update").attributes("disabled")).toBeUndefined();
  });

  it("skips a tool whose update is gone by its turn", async () => {
    stubIpc({
      tools: [
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("bun", "1.3.1", { update_available: "1.3.2" }),
      ],
      after: [installed("composer", "2.8.5"), installed("bun", "1.3.2")],
      finals: { composer: { state: "succeeded" } },
    });
    const wrapper = await mountView();
    await wrapper.get('[data-testid="tooling-update-all"]').trigger("click");
    await vi.waitFor(() => expect(toasts().map((t) => t.title)).toContain("Updated Composer 2.8.5"), {
      timeout: 2000,
    });
    await flushPromises();
    expect(callsOf("install_tool_streamed").map((c) => c[1])).toEqual([{ tool: "composer" }]);
  });

  it("installs from a card without opening the log, then moves it to Installed", async () => {
    stubIpc({ tools: [tool("bun")], after: [installed("bun", "1.3.2")] });
    job.lines = ["Installing Bun…", "Fetching bun-darwin-aarch64.zip"];
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    await buttonIn(wrapper, "tool-card-bun", "Install").trigger("click");
    await flushPromises();
    expect(wrapper.find('[role="dialog"]').exists()).toBe(false);
    const card = wrapper.get('[data-testid="tool-card-bun"]');
    expect(card.attributes("data-state")).toBe("installing");
    expect(card.get('[data-testid="tool-card-detail"]').text()).toBe(
      "Fetching bun-darwin-aarch64.zip",
    );
    await buttonIn(wrapper, "tool-card-bun", "Show log").trigger("click");
    await flushPromises();
    expect(wrapper.get('[data-testid="tool-install-title"]').text()).toBe("Installing Bun");
    expect(logText(wrapper)).toContain("Installing Bun…");
    expect(logText(wrapper)).toContain("Fetching bun-darwin-aarch64.zip");
    await finishJob({ state: "succeeded" }, "Installed Bun 1.3.2");
    expect(toasts()).toContainEqual({
      title: "Installed Bun 1.3.2",
      detail: "bun and bunx are on your PATH",
    });
    expect(wrapper.find('[data-testid="tool-card-bun"]').exists()).toBe(false);
    expect(wrapper.find('[data-testid="tool-tile-bun"]').exists()).toBe(true);
  });

  it("refreshes Share's cached status when a cloudflared install finishes", async () => {
    const shareFetch = vi.fn(() => Promise.resolve({}));
    const SharePage = defineComponent({
      setup() {
        useResource("share-page", shareFetch);
        return () => h("div");
      },
    });
    mounted.push(mount(SharePage));
    await flushPromises();
    expect(shareFetch).toHaveBeenCalledTimes(1);
    stubIpc({ tools: [tool("cloudflared")], after: [installed("cloudflared", "2026.10.0")] });
    const wrapper = await mountView();
    await openTab(wrapper, "available");
    await buttonIn(wrapper, "tool-card-cloudflared", "Install").trigger("click");
    await finishJob({ state: "succeeded" }, "Installed cloudflared 2026.10.0");
    expect(shareFetch).toHaveBeenCalledTimes(2);
  });

  it("keeps polling after the log is closed mid-install", async () => {
    stubIpc({ tools: [tool("bun")], after: [installed("bun", "1.3.2")] });
    job.lines = ["Installing Bun…"];
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    await buttonIn(wrapper, "tool-card-bun", "Install").trigger("click");
    await flushPromises();
    await buttonIn(wrapper, "tool-card-bun", "Show log").trigger("click");
    await flushPromises();
    await dialogClose(wrapper).trigger("click");
    await flushPromises();
    expect(wrapper.find('[data-testid="tool-install-log"]').exists()).toBe(false);
    await finishJob({ state: "succeeded" }, "Installed Bun 1.3.2");
    expect(wrapper.find('[data-testid="tool-tile-bun"]').exists()).toBe(true);
  });
  it("shows the failed state with the job error, its log and Try again", async () => {
    stubIpc({ tools: [tool("bun")] });
    job.lines = ["Installing Bun…", "Error: network down"];
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    await buttonIn(wrapper, "tool-card-bun", "Install").trigger("click");
    await flushPromises();
    await finishJob({ state: "failed", error: "network down" }, "Install of Bun failed");
    const card = wrapper.get('[data-testid="tool-card-bun"]');
    expect(card.attributes("data-state")).toBe("failed");
    expect(card.text()).toContain("Install failed");
    expect(card.get('[data-testid="tool-card-error"]').text()).toBe("network down");
    await buttonIn(wrapper, "tool-card-bun", "Show log").trigger("click");
    await flushPromises();
    expect(wrapper.get('[data-testid="tool-install-title"]').text()).toBe("Installing Bun");
    expect(wrapper.get('[role="dialog"]').find(".text-destructive").exists()).toBe(true);
    expect(logText(wrapper)).toContain("Error: network down");
    await dialogClose(wrapper).trigger("click");
    await flushPromises();
    for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
    stubIpc({ tools: [tool("bun")], after: [installed("bun", "1.3.2")] });
    await buttonIn(wrapper, "tool-card-bun", "Try again").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")).toHaveLength(2);
    expect(wrapper.get('[data-testid="tool-card-bun"]').attributes("data-state")).toBe(
      "installing",
    );
    await finishJob({ state: "succeeded" }, "Installed Bun 1.3.2");
  });

  it("disables every mutating action while one install runs", async () => {
    stubIpc({
      tools: [installed("composer", "2.8.4", { update_available: "2.8.5" }), tool("bun"), tool("pnpm")],
      after: [
        installed("composer", "2.8.4", { update_available: "2.8.5" }),
        installed("bun", "1.3.2"),
        tool("pnpm"),
      ],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    await buttonIn(wrapper, "tool-card-bun", "Install").trigger("click");
    await flushPromises();
    expect(buttonIn(wrapper, "tool-card-pnpm", "Install").attributes("disabled")).toBeDefined();
    expect(buttonIn(wrapper, "tool-tile-composer", "Update").attributes("disabled")).toBeDefined();
    expect(
      wrapper.get('[aria-label="More actions for Composer"]').attributes("disabled"),
    ).toBeDefined();
    await finishJob({ state: "succeeded" }, "Installed Bun 1.3.2");
    expect(buttonIn(wrapper, "tool-card-pnpm", "Install").attributes("disabled")).toBeUndefined();
  });

  it("shows a running install's last line after a remount", async () => {
    stubIpc({ tools: [tool("bun")] });
    useOperations().begin({
      id: "tool-install:bun",
      kind: "tool-install",
      label: "Installing Bun",
      detail: "Fetching bun-darwin-aarch64.zip",
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    const card = wrapper.get('[data-testid="tool-card-bun"]');
    expect(card.attributes("data-state")).toBe("installing");
    expect(card.get('[data-testid="tool-card-detail"]').text()).toBe(
      "Fetching bun-darwin-aarch64.zip",
    );
    await buttonIn(wrapper, "tool-card-bun", "Show log").trigger("click");
    await flushPromises();
    expect(logText(wrapper)).toBe("Fetching bun-darwin-aarch64.zip");
  });

  it("gates the Composer-built tools on Yerd's own Composer", async () => {
    for (const composer of [null, tool("composer", { external: true })]) {
      resetResourceCache();
      stubIpc({ tools: [...(composer ? [composer] : []), tool("laravel")] });
      const wrapper = await mountView();
      await openTab(wrapper, "available");
      expect(
        wrapper.find('[data-testid="tool-card-laravel"] [data-testid="tool-card-needs-composer"]')
          .exists(),
      ).toBe(true);
      expect(buttonIn(wrapper, "tool-card-laravel", "Install").attributes("disabled")).toBeDefined();
    }
  });

  it("installs Composer from the needs-Composer row", async () => {
    stubIpc({
      tools: [tool("composer"), tool("laravel")],
      after: [installed("composer", "2.8.4"), tool("laravel")],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    await buttonIn(wrapper, "tool-card-laravel", "install it first").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "composer" });
    await finishJob({ state: "succeeded" }, "Installed Composer 2.8.4");
    expect(wrapper.find('[data-testid="tool-card-needs-composer"]').exists()).toBe(false);
  });

  it("disables Update on an installed Laravel installer without Composer", async () => {
    stubIpc({ tools: [installed("laravel", "5.10.0")] });
    const wrapper = await mountView();
    const update = menuItem(wrapper, "tool-menu-update-laravel");
    expect(update.attributes("data-disabled")).toBeDefined();
    expect(update.attributes("title")).toContain("Composer");
    expect(update.text()).toContain("Composer");
  });

  it("shows an external tool's location, reveals it and installs Yerd's copy", async () => {
    stubIpc({
      tools: [tool("bun", { external: true, external_path: "/opt/homebrew/bin/bun" })],
      after: [installed("bun", "1.3.2")],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    const card = wrapper.get('[data-testid="tool-card-bun"]');
    expect(card.text()).toContain("External");
    expect(card.get('[data-testid="tool-card-location"]').text()).toBe("/opt/homebrew/bin/bun");
    expect(card.get('[data-testid="tool-card-note"]').text()).toContain(
      "This is the bun your terminal runs now.",
    );
    await card.get('[aria-label="Reveal /opt/homebrew/bin/bun"]').trigger("click");
    await flushPromises();
    expect(revealMock).toHaveBeenCalledWith("/opt/homebrew/bin/bun");
    await buttonIn(wrapper, "tool-card-bun", "Install Yerd's copy").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "bun" });
    await finishJob({ state: "succeeded" }, "Installed Bun 1.3.2");
  });

  it("keeps the note but omits the location for an external tool without a path", async () => {
    stubIpc({ tools: [tool("pnpm", { external: true })] });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    const card = wrapper.get('[data-testid="tool-card-pnpm"]');
    expect(card.find('[data-testid="tool-card-location"]').exists()).toBe(false);
    expect(card.find('[data-testid="tool-card-note"]').exists()).toBe(true);
  });

  it("shows a satisfying external Go with its version and offers Yerd's copy", async () => {
    stubIpc({
      tools: [
        tool("go", {
          external: true,
          external_path: "/usr/local/go/bin/go",
          external_version: "1.27.4",
        }),
      ],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    const card = wrapper.get('[data-testid="tool-card-go"]');
    expect(card.text()).toContain("External 1.27.4");
    expect(card.get('[data-testid="tool-card-location"]').text()).toBe("/usr/local/go/bin/go");
    expect(card.find('[data-testid="tool-card-found"]').exists()).toBe(false);
    expect(buttonIn(wrapper, "tool-card-go", "Install Yerd's copy").exists()).toBe(true);
  });

  it("shows an outdated Go's version, location and fix with Install Go", async () => {
    stubIpc({
      tools: [
        tool("go", { external_path: "/usr/local/go/bin/go", external_version: "1.26.1" }),
      ],
      after: [installed("go", "1.27.4")],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    const card = wrapper.get('[data-testid="tool-card-go"]');
    expect(card.text()).not.toContain("External");
    expect(card.get('[data-testid="tool-card-found"]').text()).toBe(
      "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Install Yerd's Go, which goes ahead of it on your PATH, or run `yerd install tool go`.",
    );
    expect(card.find('[data-testid="tool-card-note"]').exists()).toBe(false);
    await buttonIn(wrapper, "tool-card-go", "Install Go").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "go" });
    await finishJob({ state: "succeeded" }, "Installed Go 1.27.4");
  });

  it("offers Update for a managed Go with a newer release", async () => {
    stubIpc({
      tools: [installed("go", "1.27.4", { update_available: "1.27.5" })],
      after: [installed("go", "1.27.5")],
    });
    const wrapper = await mountView();
    expect(wrapper.get('[data-testid="tool-update-go"]').text()).toBe("→ 1.27.5");
    const update = buttonIn(wrapper, "tool-tile-go", "Update");
    expect(update.attributes("disabled")).toBeUndefined();
    await update.trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "go" });
    await finishJob({ state: "succeeded" }, "Updated Go 1.27.5");
  });

  it("shows an up-to-date Rust with its rustc version, a disabled Update in its menu and no Uninstall", async () => {
    stubIpc({
      tools: [
        installed("composer", "2.8.4"),
        installed("rustup", "1.29.0", {
          components: [
            { name: "cargo", version: "1.96.0" },
            { name: "rustc", version: "1.96.0" },
          ],
        }),
      ],
    });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-rustup"]');
    expect(tile.text()).toContain("Rust");
    expect(tile.get('[data-testid="tool-version-rustup"]').text()).toBe("rustc 1.96.0");
    expect(tile.text()).toContain("rustup cargo rustc");
    expect(tile.find('[data-testid="tool-update-rustup"]').exists()).toBe(false);
    expect(tile.findAll("button").some((b) => b.text().trim() === "Update")).toBe(false);
    expect(wrapper.find('[aria-label="More actions for Rust"]').exists()).toBe(true);
    expect(wrapper.find('[aria-label="More actions for Composer"]').exists()).toBe(true);
    expect(wrapper.text()).toContain("rustup installs into ~/.cargo");
    const item = menuItem(wrapper, "tool-menu-update-rustup");
    expect(item.attributes("data-disabled")).toBeDefined();
    expect(item.attributes("title")).toBe("Up to date");
    expect(item.text()).toContain("Up to date");
    expect(wrapper.find('[data-testid="tool-menu-uninstall-rustup"]').exists()).toBe(false);
  });

  it("explains a pinned default in the disabled Update of the Rust tile's menu", async () => {
    stubIpc({
      tools: [
        installed("rustup", "1.29.0", {
          default_toolchain: "1.85.0-aarch64-apple-darwin",
          components: [{ name: "rustc", version: "1.85.0" }],
        }),
      ],
    });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-rustup"]');
    expect(tile.findAll("button").some((b) => b.text().trim() === "Update")).toBe(false);
    const reason =
      "Your default Rust toolchain is pinned or a nightly: run `rustup default stable` to follow stable updates";
    const item = menuItem(wrapper, "tool-menu-update-rustup");
    expect(item.attributes("data-disabled")).toBeDefined();
    expect(item.attributes("title")).toBe(reason);
    expect(item.text()).toContain(reason);
    expect(wrapper.find('[data-testid="tool-menu-uninstall-rustup"]').exists()).toBe(false);
  });

  it("shows a visible Update on the Rust tile when a newer stable is known", async () => {
    stubIpc({
      tools: [
        installed("rustup", "1.29.0", {
          update_available: "1.101.0",
          components: [{ name: "rustc", version: "1.96.0" }],
        }),
      ],
    });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-rustup"]');
    expect(tile.classes()).toContain("border-warning/50");
    expect(tile.get('[data-testid="tool-update-rustup"]').text()).toBe("→ 1.101.0");
    const update = buttonIn(wrapper, "tool-tile-rustup", "Update");
    expect(update.attributes("disabled")).toBeUndefined();
    expect(update.attributes("title")).toBe("Update to 1.101.0");
    expect(wrapper.find('[aria-label="More actions for Rust"]').exists()).toBe(false);
    expect(wrapper.find('[data-testid="tool-menu-uninstall-rustup"]').exists()).toBe(false);
  });

  it("updates the Rust toolchain from the rustup row", async () => {
    const rustup = (rustc: string, update?: string) =>
      installed("rustup", "1.29.0", {
        update_available: update,
        components: [
          { name: "cargo", version: rustc },
          { name: "rustc", version: rustc },
        ],
      });
    stubIpc({ tools: [rustup("1.95.0", "1.100.1")], after: [rustup("1.100.1")] });
    const wrapper = await mountView();
    expect(wrapper.get('[data-testid="tool-update-rustup"]').text()).toBe("→ 1.100.1");
    await buttonIn(wrapper, "tool-tile-rustup", "Update").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "rustup" });
    await finishJob({ state: "succeeded" }, "Updated Rust to 1.100.1");
    expect(toasts()).toContainEqual({ title: "Updated Rust to 1.100.1", detail: undefined });
    expect(wrapper.find('[data-testid="tool-update-rustup"]').exists()).toBe(false);
  });

  it("points at rustup default when the default Rust is unchanged by the update", async () => {
    const before = installed("rustup", "1.29.0", {
      update_available: "1.100.1",
      components: [{ name: "rustc", version: "1.85.0" }],
    });
    const after = installed("rustup", "1.29.0", {
      default_toolchain: "1.85.0-aarch64-apple-darwin",
      components: [{ name: "rustc", version: "1.85.0" }],
    });
    stubIpc({ tools: [before], after: [after] });
    const wrapper = await mountView();
    await buttonIn(wrapper, "tool-tile-rustup", "Update").trigger("click");
    await flushPromises();
    await finishJob({ state: "succeeded" }, "Updated the stable Rust toolchain");
    expect(toasts()).toContainEqual({
      title: "Updated the stable Rust toolchain",
      detail: "Rust 1.85.0 is still your default: run `rustup default stable`",
    });
  });

  it("points at rustup default when an unknown default keeps its update", async () => {
    const rustup = installed("rustup", "1.29.0", {
      update_available: "1.100.1",
      components: [{ name: "rustc", version: "1.95.0" }],
    });
    stubIpc({ tools: [rustup], after: [rustup] });
    const wrapper = await mountView();
    await buttonIn(wrapper, "tool-tile-rustup", "Update").trigger("click");
    await flushPromises();
    await finishJob({ state: "succeeded" }, "Updated the stable Rust toolchain");
    expect(toasts()).toContainEqual({
      title: "Updated the stable Rust toolchain",
      detail: "Rust 1.95.0 is still your default: run `rustup default stable`",
    });
  });

  it("names no version when the default Rust is unchanged", async () => {
    const before = installed("rustup", "1.29.0", {
      update_available: "1.100.1",
      components: [{ name: "rustc", version: "1.85.0" }],
    });
    const after = installed("rustup", "1.29.0", {
      components: [{ name: "rustc", version: "1.85.0" }],
    });
    stubIpc({ tools: [before], after: [after] });
    const wrapper = await mountView();
    await buttonIn(wrapper, "tool-tile-rustup", "Update").trigger("click");
    await flushPromises();
    await finishJob({ state: "succeeded" }, "Updated the stable Rust toolchain");
    expect(toasts()).toContainEqual({ title: "Updated the stable Rust toolchain", detail: undefined });
  });

  it("names the new version when a stable default Rust changes", async () => {
    const rustup = (rustc: string, update?: string) =>
      installed("rustup", "1.29.0", {
        update_available: update,
        components: [{ name: "rustc", version: rustc }],
      });
    stubIpc({ tools: [rustup("1.95.0", "1.100.1")], after: [rustup("1.100.1")] });
    const wrapper = await mountView();
    await buttonIn(wrapper, "tool-tile-rustup", "Update").trigger("click");
    await flushPromises();
    await finishJob({ state: "succeeded" }, "Updated Rust to 1.100.1");
    expect(toasts()).toContainEqual({ title: "Updated Rust to 1.100.1", detail: undefined });
  });

  it("reports a failed Rust update", async () => {
    stubIpc({ tools: [installed("rustup", "1.29.0", { update_available: "1.100.1" })] });
    const wrapper = await mountView();
    await buttonIn(wrapper, "tool-tile-rustup", "Update").trigger("click");
    await flushPromises();
    await finishJob({ state: "failed", error: "rustup update failed" }, "Couldn't update Rust");
  });

  it("installs a missing rustup from its card", async () => {
    stubIpc({
      tools: [tool("rustup")],
      after: [
        installed("rustup", "1.29.0", {
          components: [
            { name: "cargo", version: "1.96.0" },
            { name: "rustc", version: "1.96.0" },
          ],
        }),
      ],
    });
    const wrapper = await mountView();
    await openTab(wrapper, "all");
    await buttonIn(wrapper, "tool-card-rustup", "Install").trigger("click");
    await flushPromises();
    expect(callsOf("install_tool_streamed")[0]?.[1]).toEqual({ tool: "rustup" });
    await finishJob({ state: "succeeded" }, "Installed rustup 1.29.0");
    expect(toasts()).toContainEqual({
      title: "Installed rustup 1.29.0",
      detail: "Open a new terminal to use rustup, cargo and rustc",
    });
    await openTab(wrapper, "installed");
    expect(wrapper.find('[data-testid="tool-tile-rustup"]').exists()).toBe(true);
  });

  it("calls nothing when the uninstall confirm is cancelled", async () => {
    stubIpc({ tools: [installed("bun", "1.3.2")] });
    const wrapper = await mountView();
    await menuItem(wrapper, "tool-menu-uninstall-bun").trigger("click");
    await flushPromises();
    expect(wrapper.get('[data-testid="tool-uninstall-body"]').text()).toContain(
      "bun and bunx leave your PATH",
    );
    await confirmButton(wrapper, "Cancel").trigger("click");
    await flushPromises();
    expect(wrapper.find('[role="alertdialog"]').exists()).toBe(false);
    expect(callsOf("uninstall_tool")).toHaveLength(0);
  });

  it("uninstalls through the confirm and toasts", async () => {
    stubIpc({ tools: [installed("bun", "1.3.2")], after: [tool("bun")] });
    const wrapper = await mountView();
    await menuItem(wrapper, "tool-menu-uninstall-bun").trigger("click");
    await flushPromises();
    await confirmButton(wrapper, "Uninstall").trigger("click");
    await flushPromises();
    expect(callsOf("uninstall_tool")[0]?.[1]).toEqual({ tool: "bun" });
    expect(toasts()).toContainEqual({
      title: "Removed Bun",
      detail: "Its commands are off your PATH",
    });
    await openTab(wrapper, "available");
    expect(wrapper.find('[data-testid="tool-card-bun"]').exists()).toBe(true);
  });

  it("lists the Laravel CLI with no commands, off PATH, and lets it update", async () => {
    stubIpc({ tools: [installed("laravel-cli", "0.4.2", { update_available: "0.5.0" })] });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-laravel-cli"]');
    expect(tile.text()).toContain("Used by New site; not on your PATH");
    expect(tile.get('[data-testid="tool-update-laravel-cli"]').text()).toContain("0.5.0");
    expect(buttonIn(wrapper, "tool-tile-laravel-cli", "Update").attributes("disabled")).toBeUndefined();
  });

  it("words the Laravel CLI uninstall for a tool with no commands", async () => {
    stubIpc({
      tools: [installed("laravel-cli", "0.5.0")],
      after: [tool("laravel-cli")],
    });
    const wrapper = await mountView();
    await menuItem(wrapper, "tool-menu-uninstall-laravel-cli").trigger("click");
    await flushPromises();
    expect(wrapper.get('[data-testid="tool-uninstall-body"]').text()).toContain(
      "Removes the Laravel CLI from Yerd's data folder. Your projects aren't touched, and you can reinstall it any time.",
    );
    await confirmButton(wrapper, "Uninstall").trigger("click");
    await flushPromises();
    expect(toasts()).toContainEqual({
      title: "Removed Laravel CLI",
      detail: "Removed from Yerd's data folder",
    });
  });

  it("shows Adminer's domain link and Change on its tile", async () => {
    stubIpc({
      tools: [installed("adminer", "v6.3.2", { web_tool: { domain: "adminer.test", conflict: null } })],
    });
    const wrapper = await mountView();
    const tile = wrapper.get('[data-testid="tool-tile-adminer"]');
    expect(tile.get('[data-testid="web-tool-fqdn"]').text()).toBe("adminer.test");
    expect(buttonIn(wrapper, "tool-tile-adminer", "Change").exists()).toBe(true);
  });
});
