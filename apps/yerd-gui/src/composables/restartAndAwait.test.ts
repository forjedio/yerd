import { ref } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const restartDaemonMock = vi.hoisted(() => vi.fn());
vi.mock("@/ipc/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/ipc/client")>()),
  restartDaemon: restartDaemonMock,
}));

import { IpcError } from "@/ipc/client";
import type { StatusReport } from "@/ipc/types";

import { restartAndAwait } from "./restartAndAwait";

function handle(bootIds: (number | null)[]) {
  const report = ref<StatusReport | null>({ boot_id: bootIds[0], uptime_secs: 50 } as StatusReport);
  const connected = ref<boolean | null>(true);
  let i = 0;
  const refresh = vi.fn(async () => {
    i = Math.min(i + 1, bootIds.length - 1);
    report.value = { boot_id: bootIds[i], uptime_secs: 50 } as StatusReport;
  });
  const restarting: boolean[] = [];
  const setRestarting = vi.fn((on: boolean) => {
    restarting.push(on);
  });
  return { report, connected, refresh, setRestarting, restarting };
}

beforeEach(() => {
  vi.useFakeTimers();
  restartDaemonMock.mockReset().mockResolvedValue(undefined);
});

afterEach(() => vi.useRealTimers());

async function run(h: ReturnType<typeof handle>) {
  const pending = restartAndAwait(h);
  await vi.runAllTimersAsync();
  return pending;
}

describe("restartAndAwait", () => {
  it("resolves once the boot id changes", async () => {
    const h = handle([1, 1, 2]);
    await expect(run(h)).resolves.toEqual({ ok: true });
    expect(h.refresh).toHaveBeenCalledTimes(2);
  });

  it("tolerates the dropped connection of the restart itself", async () => {
    restartDaemonMock.mockRejectedValue(new IpcError("daemon unreachable", "unreachable"));
    await expect(run(handle([1, 2]))).resolves.toEqual({ ok: true });
  });

  it("returns a refused restart's message without polling", async () => {
    restartDaemonMock.mockRejectedValue(new IpcError("busy installing PHP", "conflict"));
    const h = handle([1, 2]);
    await expect(run(h)).resolves.toEqual({ ok: false, message: "busy installing PHP" });
    expect(h.refresh).not.toHaveBeenCalled();
  });

  it.each([
    ["a completed restart", null, [1, 2]],
    ["a refused restart", new IpcError("busy installing PHP", "conflict"), [1, 2]],
    ["a timed-out restart", null, [1]],
  ] as const)("marks the store restarting for the whole wait of %s", async (_, refusal, bootIds) => {
    if (refusal) restartDaemonMock.mockRejectedValue(refusal);
    const h = handle([...bootIds]);
    await run(h);
    expect(h.restarting).toEqual([true, false]);
  });

  it("gives up with no message when the daemon never comes back", async () => {
    await expect(run(handle([1]))).resolves.toEqual({ ok: false, message: null });
  });
});
