import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { StatusReport } from "@/ipc/types";

const mocks = vi.hoisted(() => ({
  chooseLanguage: vi.fn(),
  cliPathStatus: vi.fn(),
}));

vi.mock("vue-router", () => ({ useRouter: () => ({ push: vi.fn() }) }));

vi.mock("@/composables/useDaemon", async () => {
  const { ref } = await import("vue");
  const state = {
    connected: ref<boolean | null>(false),
    report: ref<StatusReport | null>(null),
    refresh: vi.fn(),
  };
  return { useDaemon: () => state, daemonState: state };
});

vi.mock("@/composables/useDaemonStart", async () => {
  const { ref } = await import("vue");
  return {
    useDaemonStart: () => ({
      starting: ref(false),
      activeLabel: ref(""),
      pendingApproval: ref(false),
      diagnostics: ref(null),
      start: vi.fn(),
    }),
  };
});

vi.mock("@/composables/useOnboarding", () => ({
  useOnboarding: () => ({ finish: vi.fn() }),
}));

vi.mock("@/composables/usePlatform", async () => {
  const { ref } = await import("vue");
  return {
    loadPlatform: vi.fn(async () => {}),
    usePlatform: () => ({ supportsPathInstall: ref(false) }),
  };
});

vi.mock("@/ipc/client", () => ({
  IpcError: class IpcError extends Error {},
  chooseLanguage: mocks.chooseLanguage,
  cliPathStatus: mocks.cliPathStatus,
  availablePhp: vi.fn(async () => []),
  getAutostart: vi.fn(),
  installCliToPath: vi.fn(),
  installPhpWithProgress: vi.fn(),
  openLoginItems: vi.fn(),
  park: vi.fn(),
  pickDirectory: vi.fn(),
  setAutostartDaemon: vi.fn(),
  setAutostartGui: vi.fn(),
  setAutostartGuiMinimized: vi.fn(),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ label: "main", setTheme: vi.fn(async () => {}) }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  emit: vi.fn(async () => {}),
  listen: vi.fn(async () => () => {}),
}));

import { setLocale } from "@/i18n";

import WelcomeView from "./WelcomeView.vue";

const mounted: VueWrapper[] = [];

async function mountView(): Promise<VueWrapper> {
  const w = mount(WelcomeView, {
    global: { stubs: { TitleBar: true, DaemonDiagnosticsPanel: true, EnvironmentCard: true } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

beforeEach(() => {
  mocks.chooseLanguage.mockReset().mockResolvedValue(undefined);
  mocks.cliPathStatus.mockReset().mockResolvedValue(null);
  setLocale("en");
});

afterEach(() => {
  for (const w of mounted.splice(0)) w.unmount();
  setLocale("en");
});

describe("WelcomeView language picker", () => {
  it("starts in the detected language and offers the others", async () => {
    setLocale("es");
    const w = await mountView();
    const select = w.get('[data-testid="welcome-language"] select');
    expect((select.element as HTMLSelectElement).value).toBe("es");
    expect(select.findAll("option").map((o) => o.text())).toEqual([
      "English",
      "Français",
      "Español",
      "Nederlands",
      "Deutsch",
      "简体中文",
    ]);
  });

  it("switches the app before the daemon is running", async () => {
    const w = await mountView();
    await w.get('[data-testid="welcome-language"] select').setValue("fr");
    await flushPromises();
    expect(mocks.chooseLanguage).toHaveBeenCalledWith("fr");
    expect(w.text()).toContain("Bienvenue");
  });

  it("stays in the current language when the choice fails", async () => {
    mocks.chooseLanguage.mockRejectedValue(new Error("boom"));
    const w = await mountView();
    await w.get('[data-testid="welcome-language"] select').setValue("fr");
    await flushPromises();
    expect(w.text()).toContain("Welcome to Yerd");
  });
});
