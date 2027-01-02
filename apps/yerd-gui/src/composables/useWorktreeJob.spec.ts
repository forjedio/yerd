import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent } from "vue";

const mocks = vi.hoisted(() => ({
  worktreeAdd: vi.fn(),
  worktreeSetup: vi.fn(),
  jobStatus: vi.fn(),
  jobCancel: vi.fn(),
  success: vi.fn(),
  error: vi.fn(),
  invalidate: vi.fn(),
}));

vi.mock("@/ipc/client", () => {
  class IpcError extends Error {
    readonly code: string;
    constructor(message: string, code = "internal") {
      super(message);
      this.code = code;
    }
  }
  return {
    IpcError,
    createSite: vi.fn(),
    worktreeAdd: mocks.worktreeAdd,
    worktreeSetup: mocks.worktreeSetup,
    jobStatus: mocks.jobStatus,
    jobCancel: mocks.jobCancel,
  };
});

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: mocks.success, error: mocks.error }),
}));

vi.mock("@/composables/useResource", () => ({ invalidate: mocks.invalidate }));

import { IpcError } from "@/ipc/client";
import type { JobState } from "@/ipc/types";
import { useOperations } from "./useOperations";
import { resetWorktreeJob, useWorktreeJob } from "./useWorktreeJob";

function status(state: JobState, phase: string, log: string[] = [], error: string | null = null) {
  return { log, next_cursor: log.length, phase, state, error };
}

function mountJob(isOpen = true, onFinished: () => Promise<void> = () => Promise.resolve()) {
  let job!: ReturnType<typeof useWorktreeJob>;
  const w = mount(
    defineComponent({
      setup() {
        job = useWorktreeJob({ isOpen: () => isOpen, onFinished });
        return () => null;
      },
    }),
  );
  return { w, job };
}

const SPEC = { site: "shop", branch: "feature/x" };

beforeEach(() => {
  vi.useFakeTimers();
  resetWorktreeJob();
  Object.values(mocks).forEach((m) => m.mockReset());
  mocks.worktreeAdd.mockResolvedValue({ provisioned: false, ready: false, state: "adding", job_id: "j1" });
  mocks.worktreeSetup.mockResolvedValue("j2");
  mocks.jobCancel.mockResolvedValue(undefined);
  mocks.invalidate.mockResolvedValue(undefined);
  const ops = useOperations();
  ops.active.value.forEach((o) => ops.end(o.id));
});

afterEach(() => {
  vi.useRealTimers();
});

describe("useWorktreeJob", () => {
  it("adds without waiting, then follows the job to its end", async () => {
    mocks.jobStatus
      .mockResolvedValueOnce(status("running", "Creating worktree", ["a"]))
      .mockResolvedValueOnce(status("running", "Done"))
      .mockResolvedValue(status("succeeded", "Done"));
    const { job } = mountJob();
    void job.add(SPEC);
    await flushPromises();
    expect(mocks.worktreeAdd).toHaveBeenCalledWith({ ...SPEC, wait: false });
    expect(job.snapshot.value?.phases[0]).toBe("Creating worktree");
    expect(job.log.value).toEqual(["a"]);
    await vi.advanceTimersByTimeAsync(600);
    expect(job.phase.value).toBe("Creating worktree");
    await vi.advanceTimersByTimeAsync(600);
    expect(job.state.value).toBe("succeeded");
    expect(mocks.success).not.toHaveBeenCalled();
    expect(useOperations().isRunning("worktree-setup")).toBe(false);
  });

  it("refreshes the site list before it reports the end", async () => {
    mocks.jobStatus.mockResolvedValue(status("succeeded", "Done"));
    let release!: () => void;
    const { job } = mountJob(true, () => new Promise<void>((resolve) => (release = resolve)));
    void job.add(SPEC);
    await flushPromises();
    expect(job.state.value).toBe("running");
    release();
    await flushPromises();
    expect(job.state.value).toBe("succeeded");
  });

  it("keeps the daemon's code when it refuses to start", async () => {
    mocks.worktreeAdd.mockRejectedValue(new IpcError("kept", "database_kept"));
    const { job } = mountJob();
    await job.add(SPEC);
    expect(job.refusal.value).toBe("database_kept");
    expect(job.error.value).toBe("kept");
    expect(job.inFlight.value).toBe(false);
    expect(mocks.jobStatus).not.toHaveBeenCalled();
  });

  it("sets up with no options, and no Creating worktree phase", async () => {
    mocks.jobStatus.mockResolvedValue(status("failed", "Migrating", [], "boom"));
    const { job } = mountJob();
    await job.setUp("/code/shop-x", "feature/x", "shop");
    expect(mocks.worktreeSetup).toHaveBeenCalledWith("/code/shop-x");
    expect(job.snapshot.value?.phases).not.toContain("Creating worktree");
    expect(job.state.value).toBe("failed");
    expect(job.refusal.value).toBeNull();
    expect(job.error.value).toBe("boom");
  });

  it("toasts the end and refreshes the sites when nobody is watching", async () => {
    mocks.jobStatus
      .mockResolvedValueOnce(status("running", "Building"))
      .mockResolvedValue(status("succeeded", "Done"));
    const { w, job } = mountJob(false);
    void job.add(SPEC);
    await flushPromises();
    w.unmount();
    await vi.advanceTimersByTimeAsync(600);
    expect(mocks.invalidate).toHaveBeenCalledWith("sites");
    expect(mocks.success).toHaveBeenCalledWith("feature/x is ready");
  });

  it("runs one job at a time and cancels it once", async () => {
    mocks.jobStatus.mockResolvedValue(status("running", "Building"));
    const { job } = mountJob();
    void job.add(SPEC);
    await flushPromises();
    await job.setUp("/code/other", "other");
    expect(mocks.worktreeSetup).not.toHaveBeenCalled();
    await job.cancel();
    await job.cancel();
    expect(mocks.jobCancel).toHaveBeenCalledTimes(1);
    expect(mocks.jobCancel).toHaveBeenCalledWith("j1");
  });

  it("can cancel again after the request failed", async () => {
    mocks.jobStatus.mockResolvedValue(status("running", "Building"));
    mocks.jobCancel.mockRejectedValueOnce(new IpcError("no reply"));
    const { job } = mountJob();
    void job.add(SPEC);
    await flushPromises();
    await job.cancel();
    expect(job.cancelRequested.value).toBe(false);
    expect(mocks.error).toHaveBeenCalledWith("Couldn't cancel the setup", "no reply");
    await job.cancel();
    expect(job.cancelRequested.value).toBe(true);
    expect(mocks.jobCancel).toHaveBeenCalledTimes(2);
  });

  it("keeps following the job through failed polls", async () => {
    mocks.jobStatus
      .mockRejectedValueOnce(new IpcError("no reply"))
      .mockRejectedValueOnce(new IpcError("no reply"))
      .mockResolvedValueOnce(status("running", "Building", ["a"]))
      .mockResolvedValue(status("succeeded", "Done"));
    const { job } = mountJob();
    void job.add(SPEC);
    await flushPromises();
    await vi.advanceTimersByTimeAsync(1200);
    expect(job.state.value).toBe("running");
    expect(job.log.value).toEqual(["a"]);
    await vi.advanceTimersByTimeAsync(600);
    expect(job.state.value).toBe("succeeded");
  });

  it("gives up after five failed polls in a row, or at once for an unknown job", async () => {
    for (const [code, polls] of [
      ["internal", 5],
      ["not_found", 1],
    ] as const) {
      resetWorktreeJob();
      mocks.jobStatus.mockReset().mockRejectedValue(new IpcError("gone", code));
      const { w, job } = mountJob();
      void job.add(SPEC);
      await flushPromises();
      await vi.advanceTimersByTimeAsync(6000);
      expect(job.state.value).toBe("failed");
      expect(job.error.value).toBe("gone");
      expect(mocks.jobStatus).toHaveBeenCalledTimes(polls);
      w.unmount();
    }
  });
});
