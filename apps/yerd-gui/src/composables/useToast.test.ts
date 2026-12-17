import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useToast } from "./useToast";

// The store is a module-level singleton; drain it between cases so one test's
// toasts can't be seen by the next.
afterEach(() => {
  const { toasts, dismiss } = useToast();
  [...toasts.value].forEach((t) => dismiss(t.id));
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
});

describe("useToast auto-dismiss", () => {
  const cases = [
    { kind: "success", ttl: 4000 },
    { kind: "info", ttl: 4000 },
    { kind: "error", ttl: 8000 },
  ] as const;

  for (const { kind, ttl } of cases) {
    it(`dismisses a ${kind} toast after ${ttl}ms by default`, () => {
      const toast = useToast();
      toast[kind]("hello");
      expect(toast.toasts.value).toHaveLength(1);

      vi.advanceTimersByTime(ttl - 1);
      expect(toast.toasts.value).toHaveLength(1);

      vi.advanceTimersByTime(1);
      expect(toast.toasts.value).toHaveLength(0);
    });

    it(`honours an explicit ttl on a ${kind} toast`, () => {
      const toast = useToast();
      toast[kind]("hello", undefined, 1500);

      vi.advanceTimersByTime(1499);
      expect(toast.toasts.value).toHaveLength(1);

      vi.advanceTimersByTime(1);
      expect(toast.toasts.value).toHaveLength(0);
    });
  }
});

describe("useToast action", () => {
  it("keeps an action on the stored toast", () => {
    const toast = useToast();
    const action = { label: "Open", run: vi.fn() };
    toast.success("hello", undefined, undefined, action);

    expect(toast.toasts.value[0]?.action?.label).toBe("Open");
    toast.toasts.value[0]?.action?.run();
    expect(action.run).toHaveBeenCalledOnce();
  });

  it("keeps an action on an info toast", () => {
    const toast = useToast();
    const action = { label: "Import…", run: vi.fn() };
    toast.info("found", "detail", 10000, action);

    expect(toast.toasts.value[0]?.kind).toBe("info");
    toast.toasts.value[0]?.action?.run();
    expect(action.run).toHaveBeenCalledOnce();
  });

  it("leaves action undefined when none is given", () => {
    const toast = useToast();
    toast.success("hello");

    expect(toast.toasts.value[0]?.action).toBeUndefined();
  });

  it("keeps the default ttl when an action is given", () => {
    const toast = useToast();
    toast.success("hello", undefined, undefined, { label: "Open", run: vi.fn() });

    vi.advanceTimersByTime(3999);
    expect(toast.toasts.value).toHaveLength(1);

    vi.advanceTimersByTime(1);
    expect(toast.toasts.value).toHaveLength(0);
  });
});
