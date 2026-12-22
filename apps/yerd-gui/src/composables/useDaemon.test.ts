import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const statusMock = vi.hoisted(() => vi.fn());
vi.mock("@/ipc/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/ipc/client")>()),
  status: statusMock,
}));

import { IpcError } from "@/ipc/client";
import type { StatusReport } from "@/ipc/types";

import { useDaemon } from "./useDaemon";

const REPORT = { boot_id: 1, uptime_secs: 10 } as StatusReport;

beforeEach(async () => {
  const d = useDaemon();
  while (d.restarting.value) d.setRestarting(false);
  statusMock.mockReset().mockResolvedValue(REPORT);
  await d.refresh();
  d.stop();
});

afterEach(() => useDaemon().stop());

describe("useDaemon", () => {
  it.each([
    ["outside a restart", false, true, null],
    ["during a deliberate restart", true, false, REPORT],
  ] as const)("on a dropped socket %s", async (_, restarting, unreachable, report) => {
    const d = useDaemon();
    d.setRestarting(restarting);
    statusMock.mockRejectedValue(new IpcError("daemon unreachable", "unreachable"));

    await d.refresh();
    d.stop();

    expect(d.connected.value).toBe(false);
    expect(d.unreachable.value).toBe(unreachable);
    expect(d.report.value).toEqual(report);
  });

  it("stays restarting until the last of overlapping restarts ends", () => {
    const d = useDaemon();
    d.setRestarting(true);
    d.setRestarting(true);
    d.setRestarting(false);
    expect(d.restarting.value).toBe(true);
    d.setRestarting(false);
    expect(d.restarting.value).toBe(false);
  });

  it("ignores an unmatched end so a later restart still counts", () => {
    const d = useDaemon();
    d.setRestarting(false);
    d.setRestarting(true);
    expect(d.restarting.value).toBe(true);
    d.setRestarting(false);
    expect(d.restarting.value).toBe(false);
  });
});
