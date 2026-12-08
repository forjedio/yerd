import { mount } from "@vue/test-utils";
import { defineComponent, h, nextTick } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { parseExpanded, resetStoredExpanded, useStoredExpanded } from "./useStoredExpanded";

const KEY = "yerd.test.expanded";

/** Minimal in-memory localStorage, as the jsdom unit env doesn't provide one. */
function stubLocalStorage(): Map<string, string> {
  const store = new Map<string, string>();
  vi.stubGlobal("localStorage", {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => void store.set(k, v),
    removeItem: (k: string) => void store.delete(k),
    clear: () => store.clear(),
  });
  return store;
}

describe("parseExpanded", () => {
  it.each([
    [null, true, true],
    [null, false, false],
    ["true", true, true],
    ["true", false, true],
    ["false", true, false],
    ["false", false, false],
    ["yes", true, true],
    ["yes", false, false],
  ] as const)("parses %j with fallback %j to %j", (raw, fallback, expected) => {
    expect(parseExpanded(raw, fallback)).toBe(expected);
  });
});

describe("useStoredExpanded", () => {
  let store: Map<string, string>;

  beforeEach(() => {
    store = stubLocalStorage();
    resetStoredExpanded();
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it.each([true, false])("returns fallback %j when nothing is stored", (fallback) => {
    expect(useStoredExpanded(KEY, fallback).value).toBe(fallback);
  });

  it("shares one ref per key", async () => {
    vi.stubGlobal("localStorage", {
      getItem: () => null,
      setItem: () => {
        throw new Error("quota");
      },
    });
    const first = useStoredExpanded(KEY, true);
    first.value = false;
    await nextTick();
    expect(useStoredExpanded(KEY, true).value).toBe(false);
    expect(useStoredExpanded("yerd.test.other", true).value).toBe(true);
  });

  it.each([
    ["false", true, false],
    ["true", false, true],
  ] as const)("restores a stored %j over fallback %j", (raw, fallback, expected) => {
    store.set(KEY, raw);
    expect(useStoredExpanded(KEY, fallback).value).toBe(expected);
  });

  it("writes nothing until the first change", async () => {
    useStoredExpanded(KEY, true);
    await nextTick();
    expect(store.has(KEY)).toBe(false);
  });

  it("writes the new value on change", async () => {
    const expanded = useStoredExpanded(KEY, true);
    expanded.value = false;
    await nextTick();
    expect(store.get(KEY)).toBe("false");
    expanded.value = true;
    await nextTick();
    expect(store.get(KEY)).toBe("true");
  });

  it("keeps persisting after the first component using it unmounts", async () => {
    const Panel = defineComponent({
      setup() {
        const expanded = useStoredExpanded(KEY, true);
        return () => h("button", { onClick: () => (expanded.value = !expanded.value) });
      },
    });

    const first = mount(Panel);
    await first.get("button").trigger("click");
    first.unmount();
    const second = mount(Panel);
    await second.get("button").trigger("click");
    second.unmount();
    expect(store.get(KEY)).toBe("true");
  });

  it.each([true, false])("falls back to %j when reading throws", (fallback) => {
    vi.stubGlobal("localStorage", {
      getItem: () => {
        throw new Error("denied");
      },
    });
    expect(useStoredExpanded(KEY, fallback).value).toBe(fallback);
  });

  it("keeps the in-memory value when writing throws", async () => {
    vi.stubGlobal("localStorage", {
      getItem: () => null,
      setItem: () => {
        throw new Error("quota");
      },
    });
    const expanded = useStoredExpanded(KEY, true);
    expanded.value = false;
    await expect(nextTick()).resolves.toBeUndefined();
    expect(expanded.value).toBe(false);
  });
});
