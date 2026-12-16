import { flushPromises, shallowMount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";
import { createMemoryHistory, createRouter } from "vue-router";

import type { StatusReport } from "@/ipc/types";

vi.mock("@/composables/useDaemon", async () => {
  const { ref } = await import("vue");
  const state = {
    connected: ref<boolean | null>(true),
    unreachable: ref(false),
    report: ref<StatusReport | null>(null),
    refresh: vi.fn(async () => {}),
  };
  return { useDaemon: () => state, daemonState: state };
});

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async () => ({ type: "ok" })),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ label: "main" }),
}));

const listeners = new Map<string, () => void>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (name: string, cb: () => void) => {
    listeners.set(name, cb);
    return () => listeners.delete(name);
  }),
}));

import AppShell from "./AppShell.vue";
import CommandPalette from "./CommandPalette.vue";

describe("AppShell", () => {
  /** The tray's `open-palette` event (Linux "Jump to site…") opens the palette. */
  it("opens the command palette on open-palette", async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: "/", name: "overview", component: { template: "<div />" } }],
    });
    await router.push("/");
    const w = shallowMount(AppShell, { global: { plugins: [router] } });
    await flushPromises();
    expect(w.findComponent(CommandPalette).props("open")).toBe(false);
    listeners.get("open-palette")?.();
    await flushPromises();
    expect(w.findComponent(CommandPalette).props("open")).toBe(true);
    w.unmount();
  });
});
