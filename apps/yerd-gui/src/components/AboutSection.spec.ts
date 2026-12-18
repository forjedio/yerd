import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { StatusReport, UpdateStatusResponse } from "@/ipc/types";

const mocks = vi.hoisted(() => ({
  cachedUpdateStatus: vi.fn(),
  checkUpdates: vi.fn(),
  setUpdateChannel: vi.fn(),
  applyUpdate: vi.fn(),
  protocolVersion: vi.fn(),
  status: vi.fn(),
  openInBrowser: vi.fn(),
}));

vi.mock("@/ipc/client", () => ({
  IpcError: class IpcError extends Error {},
  ...mocks,
}));

const appRouter = vi.hoisted(() => ({ push: vi.fn() }));
vi.mock("@/router", () => ({ router: appRouter }));

vi.mock("@tauri-apps/api/app", () => ({ getVersion: vi.fn(async () => "2.1.0") }));

const navigateHandlers = vi.hoisted(() => [] as ((event: { payload: string }) => void)[]);
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (_name: string, handler: (event: { payload: string }) => void) => {
    navigateHandlers.push(handler);
    return () => {
      navigateHandlers.splice(navigateHandlers.indexOf(handler), 1);
    };
  }),
}));

vi.mock("@/composables/useDaemon", async () => {
  const { ref } = await import("vue");
  const state = { connected: ref<boolean | null>(true) };
  return { useDaemon: () => state, daemonState: state };
});

import * as daemonModule from "@/composables/useDaemon";

import { defineComponent, h } from "vue";

import { useToast } from "@/composables/useToast";
import { type UpdateCheck, useAboutRequests, useUpdateCheck } from "@/composables/useUpdateCheck";

import AboutSection from "./AboutSection.vue";

const daemon = (daemonModule as unknown as { daemonState: { connected: { value: boolean | null } } })
  .daemonState;

const mounted: VueWrapper[] = [];
const LAYOUTS = ["column", "card"] as const;

function upd(over: Partial<UpdateStatusResponse> = {}): UpdateStatusResponse {
  return {
    type: "update_status",
    current: "2.1.0-rc.1",
    latest_stable: "2.0.4",
    latest_edge: "2.1.0",
    channel: "edge",
    available: false,
    target: null,
    ahead_of_stable: false,
    source: "live",
    checked_at_epoch: Date.now() / 1000 - 240,
    ...over,
  };
}

async function mountAbout(layout: "column" | "card", updates: UpdateCheck = useUpdateCheck()) {
  const w = mount(AboutSection, { props: { layout, updates } });
  mounted.push(w);
  await flushPromises();
  return w;
}

function button(w: VueWrapper, label: string) {
  return w.findAll("button").find((b) => b.text().trim() === label);
}

beforeEach(() => {
  daemon.connected.value = true;
  mocks.cachedUpdateStatus.mockReset().mockResolvedValue(upd());
  mocks.checkUpdates.mockReset().mockResolvedValue(upd());
  mocks.setUpdateChannel.mockReset().mockResolvedValue(undefined);
  mocks.applyUpdate.mockReset();
  mocks.protocolVersion.mockReset().mockResolvedValue(1);
  mocks.status
    .mockReset()
    .mockResolvedValue({ daemon_version: "2.1.0-rc.1" } as unknown as StatusReport);
  mocks.openInBrowser.mockReset();
  appRouter.push.mockReset().mockResolvedValue(undefined);
});

afterEach(() => {
  mounted.forEach((w) => w.unmount());
  mounted.length = 0;
  const { toasts, dismiss } = useToast();
  for (const t of [...toasts.value]) dismiss(t.id);
});

describe("AboutSection", () => {
  it.each(LAYOUTS)("%s: renders the versions", async (layout) => {
    const w = await mountAbout(layout);
    expect(w.find('[data-testid="about-app-version"]').text()).toBe("2.1.0");
    expect(w.find('[data-testid="about-daemon-version"]').text()).toBe("2.1.0-rc.1");
    expect(w.find('[data-testid="about-protocol"]').text()).toBe("1");
  });

  it.each(LAYOUTS)("%s: up to date offers Check now, not Update", async (layout) => {
    const w = await mountAbout(layout);
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Up to date");
    expect(button(w, "Check now")).toBeDefined();
    expect(button(w, "Update")).toBeUndefined();
    await button(w, "Check now")?.trigger("click");
    await flushPromises();
    expect(mocks.checkUpdates).toHaveBeenCalledTimes(1);
  });

  it.each(LAYOUTS)("%s: an available update offers Update instead", async (layout) => {
    let fail: (e: Error) => void = () => {};
    mocks.cachedUpdateStatus.mockResolvedValue(upd({ available: true, target: "2.1.0" }));
    mocks.applyUpdate.mockReturnValue(new Promise((_, reject) => (fail = reject)));
    const w = await mountAbout(layout);
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Yerd 2.1.0 is available");
    expect(button(w, "Check now")).toBeUndefined();
    await button(w, "Update")?.trigger("click");
    expect(mocks.applyUpdate).toHaveBeenCalledWith("edge");
    expect(button(w, "Updating…")?.attributes("disabled")).toBeDefined();
    fail(new Error("offline"));
    await flushPromises();
  });

  it.each(LAYOUTS)("%s: an unverified cached update offers Check now, not Update", async (layout) => {
    mocks.cachedUpdateStatus.mockResolvedValue(
      upd({ source: "unverified", available: true, target: "2.1.0" }),
    );
    const w = await mountAbout(layout);
    expect(w.find('[data-testid="update-headline"]').text()).toContain(
      "Couldn't verify the update information",
    );
    expect(button(w, "Update")).toBeUndefined();
    expect(button(w, "Check now")).toBeDefined();
  });

  it("Check now toasts a View update action that opens About", async () => {
    mocks.checkUpdates.mockResolvedValue(upd({ available: true, target: "2.1.0" }));
    const w = await mountAbout("column");
    await button(w, "Check now")?.trigger("click");
    await flushPromises();

    const toasts = useToast().toasts.value;
    const toast = toasts[toasts.length - 1];
    expect(toast?.title).toBe("Update available");
    expect(toast?.action?.label).toBe("View update");
    toast?.action?.run();
    expect(appRouter.push).toHaveBeenCalledOnce();
    expect(appRouter.push).toHaveBeenCalledWith("/about");
  });

  it.each([
    ["unverified, even with a cached update", upd({ source: "unverified", available: true, target: "2.1.0" }), "Couldn't verify the update information"],
    ["cached", upd({ source: "cached" }), "Couldn't reach the update server"],
  ])("Check now toasts the %s source", async (_name, result, title) => {
    mocks.checkUpdates.mockResolvedValue(result);
    const w = await mountAbout("column");
    await button(w, "Check now")?.trigger("click");
    await flushPromises();

    const toasts = useToast().toasts.value;
    expect(toasts[toasts.length - 1]?.title).toBe(title);
  });

  it("keeps Update disabled when it remounts mid-apply", async () => {
    let fail: (e: Error) => void = () => {};
    mocks.cachedUpdateStatus.mockResolvedValue(upd({ available: true, target: "2.1.0" }));
    mocks.applyUpdate.mockReturnValue(new Promise((_, reject) => (fail = reject)));
    const updates = useUpdateCheck();
    const first = await mountAbout("column", updates);
    await button(first, "Update")?.trigger("click");
    first.unmount();
    mounted.length = 0;

    const second = await mountAbout("card", updates);
    expect(button(second, "Updating…")?.attributes("disabled")).toBeDefined();

    fail(new Error("offline"));
    await flushPromises();
    expect(button(second, "Update")?.attributes("disabled")).toBeUndefined();
  });

  it("keeps an in-flight Check now and its result across a layout switch", async () => {
    let resolve: (s: UpdateStatusResponse) => void = () => {};
    mocks.checkUpdates.mockReturnValue(new Promise((r) => (resolve = r)));
    const updates = useUpdateCheck();
    const first = await mountAbout("column", updates);
    await button(first, "Check now")?.trigger("click");
    first.unmount();
    mounted.length = 0;

    const second = await mountAbout("card", updates);
    expect(button(second, "Check now")?.attributes("disabled")).toBeDefined();

    resolve(upd({ available: true, target: "2.1.0" }));
    await flushPromises();
    expect(second.find('[data-testid="update-headline"]').text()).toContain("Yerd 2.1.0 is available");
  });

  it("card: shows the pre-release line when ahead of stable", async () => {
    mocks.cachedUpdateStatus.mockResolvedValue(upd({ ahead_of_stable: true }));
    const w = await mountAbout("card");
    expect(w.find('[data-testid="update-prerelease"]').text()).toBe("On a pre-release ahead of stable.");
  });

  it.each(LAYOUTS)("%s: daemon down disables the channel and Check now", async (layout) => {
    daemon.connected.value = false;
    mocks.cachedUpdateStatus.mockRejectedValue(new Error("down"));
    const w = await mountAbout(layout);
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Start the daemon");
    expect(button(w, "Check now")?.attributes("disabled")).toBeDefined();
    expect(w.find('[role="radiogroup"]').attributes("data-disabled")).toBeDefined();
  });

  it.each(LAYOUTS)("%s: switching channel saves then re-checks", async (layout) => {
    const w = await mountAbout(layout);
    await w.findAll('[role="radio"]')[0]?.trigger("click");
    await flushPromises();
    expect(mocks.setUpdateChannel).toHaveBeenCalledWith("stable");
    expect(mocks.checkUpdates).toHaveBeenCalledTimes(1);
  });

  it.each(LAYOUTS)("%s: each link opens its URL", async (layout) => {
    const w = await mountAbout(layout);
    for (const label of ["yerd.app", "GitHub", "MIT licence", "mdbin.app"]) {
      await button(w, label)?.trigger("click");
    }
    expect(mocks.openInBrowser.mock.calls.map((c) => c[0])).toEqual([
      "https://yerd.app",
      "https://github.com/forjedio/yerd",
      "https://github.com/forjedio/yerd/blob/main/LICENSE.md",
      "https://mdbin.app/?utm=yerdapp",
    ]);
  });

  it.each(LAYOUTS)("%s: Logs and Diagnostics emit their events", async (layout) => {
    const w = await mountAbout(layout);
    await button(w, "Logs")?.trigger("click");
    await button(w, "Diagnostics")?.trigger("click");
    expect(w.emitted("logs")).toHaveLength(1);
    expect(w.emitted("diagnostics")).toHaveLength(1);
  });

  it("keeps the IPC protocol when the daemon is down and fills the daemon in once it answers", async () => {
    daemon.connected.value = false;
    mocks.status.mockRejectedValue(Object.assign(new Error("down"), { unreachable: true }));
    mocks.cachedUpdateStatus.mockRejectedValue(new Error("down"));
    const w = await mountAbout("column");
    expect(w.find('[data-testid="about-protocol"]').text()).toBe("1");
    expect(w.find('[data-testid="about-daemon-version"]').text()).toBe("unknown");

    mocks.status.mockResolvedValue({ daemon_version: "2.1.0-rc.1" } as unknown as StatusReport);
    mocks.cachedUpdateStatus.mockResolvedValue(upd({ available: true, target: "2.1.0" }));
    daemon.connected.value = true;
    await flushPromises();
    expect(w.find('[data-testid="about-daemon-version"]').text()).toBe("2.1.0-rc.1");
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Yerd 2.1.0 is available");
  });

  it("replaces a stale up-to-date status when the tray asks for About", async () => {
    const updates = useUpdateCheck();
    const Host = defineComponent({
      setup() {
        useAboutRequests(() => void updates.refreshCached());
        return () => h(AboutSection, { layout: "column", updates });
      },
    });
    const w = mount(Host);
    mounted.push(w);
    await flushPromises();
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Up to date");

    mocks.cachedUpdateStatus.mockResolvedValue(upd({ available: true, target: "2.1.0" }));
    navigateHandlers.forEach((handler) => handler({ payload: "/sites" }));
    await flushPromises();
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Up to date");

    navigateHandlers.forEach((handler) => handler({ payload: "/about" }));
    await flushPromises();
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Yerd 2.1.0 is available");
    expect(button(w, "Update")).toBeDefined();
  });

  it("refreshes a stale Settings About from the update toast's action", async () => {
    const settings = useUpdateCheck();
    const Host = defineComponent({
      setup() {
        useAboutRequests(() => void settings.refreshCached());
        return () => h(AboutSection, { layout: "column", updates: settings });
      },
    });
    const w = mount(Host);
    mounted.push(w);
    await flushPromises();
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Up to date");

    const available = upd({ available: true, target: "2.1.0" });
    mocks.checkUpdates.mockResolvedValue(available);
    mocks.cachedUpdateStatus.mockResolvedValue(available);
    await useUpdateCheck().check(true);
    await flushPromises();
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Up to date");

    const toasts = useToast().toasts.value;
    toasts[toasts.length - 1]?.action?.run();
    await flushPromises();
    expect(appRouter.push).toHaveBeenCalledWith("/about");
    expect(w.find('[data-testid="update-headline"]').text()).toContain("Yerd 2.1.0 is available");
  });
});
