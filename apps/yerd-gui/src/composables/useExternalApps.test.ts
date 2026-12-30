import { afterEach, describe, expect, it, vi } from "vitest";

const getExternalApps = vi.fn();
vi.mock("@/ipc/client", () => ({
  getExternalApps: (...args: unknown[]) => getExternalApps(...args),
}));

import { loadApps, rescanApps, resetApps, useExternalApps } from "./useExternalApps";
import type { AppOption, AppsView } from "@/ipc/types";

function app(id: string): AppOption {
  return { id, label: id };
}

function apps(editors: string[], terminals: string[] = []): AppsView {
  return { editors: editors.map(app), terminals: terminals.map(app) };
}

function editorIds(): string[] {
  return useExternalApps().editors.value.map((a) => a.id);
}

afterEach(() => {
  resetApps();
  getExternalApps.mockReset();
});

describe("rescanApps", () => {
  it("caches both kinds and reports how many were found", async () => {
    getExternalApps.mockResolvedValue(apps(["vscode", "phpstorm"], ["iterm2"]));

    await expect(rescanApps()).resolves.toBe(3);
    expect(getExternalApps).toHaveBeenCalledWith(true);
    expect(editorIds()).toEqual(["vscode", "phpstorm"]);
    expect(useExternalApps().terminals.value.map((a) => a.id)).toEqual(["iterm2"]);
  });

  it("reports zero when the host has no apps", async () => {
    getExternalApps.mockResolvedValue(apps([]));

    await expect(rescanApps()).resolves.toBe(0);
  });

  it("waits for the newer scan when the superseded one resolves first", async () => {
    getExternalApps.mockResolvedValueOnce(apps(["vscode", "phpstorm"]));
    let releaseSecond!: (v: AppsView) => void;
    getExternalApps.mockReturnValueOnce(
      new Promise<AppsView>((resolve) => {
        releaseSecond = resolve;
      }),
    );

    const first = rescanApps();
    const second = rescanApps();

    releaseSecond(apps(["zed"]));
    await expect(first).resolves.toBe(1);
    await expect(second).resolves.toBe(1);
    expect(editorIds()).toEqual(["zed"]);
  });

  it("falls back to the cache when a reset supersedes an in-flight scan", async () => {
    let release!: (v: AppsView) => void;
    getExternalApps.mockReturnValueOnce(
      new Promise<AppsView>((resolve) => {
        release = resolve;
      }),
    );
    const scan = rescanApps();

    resetApps();
    release(apps(["vscode"]));

    await expect(scan).resolves.toBe(0);
  });

  it("reports the newer result when a later scan supersedes it", async () => {
    let releaseFirst!: (v: AppsView) => void;
    getExternalApps.mockReturnValueOnce(
      new Promise<AppsView>((resolve) => {
        releaseFirst = resolve;
      }),
    );
    const first = rescanApps();

    getExternalApps.mockResolvedValue(apps(["zed"]));
    await expect(rescanApps()).resolves.toBe(1);

    releaseFirst(apps(["vscode", "phpstorm"]));
    await expect(first).resolves.toBe(1);
    expect(editorIds()).toEqual(["zed"]);
  });
});

describe("loadApps", () => {
  it("uses the host's cached detection and loads once", async () => {
    getExternalApps.mockResolvedValue(apps(["zed"]));

    await loadApps();
    await loadApps();

    expect(getExternalApps).toHaveBeenCalledTimes(1);
    expect(getExternalApps).toHaveBeenCalledWith(false);
    expect(editorIds()).toEqual(["zed"]);
  });

  it("retries after a failed load", async () => {
    getExternalApps.mockRejectedValueOnce(new Error("scan failed"));
    await loadApps();

    getExternalApps.mockResolvedValue(apps(["zed"]));
    await loadApps();

    expect(editorIds()).toEqual(["zed"]);
  });
});
