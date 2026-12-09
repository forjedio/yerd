import { beforeEach, describe, expect, it, vi } from "vitest";

const storage = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (k: string) => storage.get(k) ?? null,
  setItem: (k: string, v: string) => void storage.set(k, v),
  removeItem: (k: string) => void storage.delete(k),
  clear: () => storage.clear(),
});

import {
  TINKER_HISTORY_LIMIT,
  loadTinkerHistory,
  rememberTinkerSnippet,
  snippetLabel,
  withSnippet,
} from "./tinkerHistory";

describe("tinker history", () => {
  beforeEach(() => localStorage.clear());

  it("puts the newest snippet first and drops an earlier copy", () => {
    expect(withSnippet(["a", "b", "c"], "b")).toEqual(["b", "a", "c"]);
    expect(withSnippet(["a"], "  a\n")).toEqual(["  a\n"]);
  });

  it("ignores blank snippets", () => {
    expect(withSnippet(["a"], "   ")).toEqual(["a"]);
  });

  it("keeps at most the limit", () => {
    const full = Array.from({ length: TINKER_HISTORY_LIMIT }, (_, i) => `s${i}`);
    const next = withSnippet(full, "new");
    expect(next).toHaveLength(TINKER_HISTORY_LIMIT);
    expect(next[0]).toBe("new");
    expect(next).not.toContain(`s${TINKER_HISTORY_LIMIT - 1}`);
  });

  it("persists per site", () => {
    rememberTinkerSnippet("acme", "User::count()");
    rememberTinkerSnippet("acme", "now()");
    rememberTinkerSnippet("blog", "1 + 1");
    expect(loadTinkerHistory("acme")).toEqual(["now()", "User::count()"]);
    expect(loadTinkerHistory("blog")).toEqual(["1 + 1"]);
    expect(loadTinkerHistory("other")).toEqual([]);
  });

  it("reads malformed storage as empty", () => {
    localStorage.setItem("yerd.tinker.acme", "{not json");
    expect(loadTinkerHistory("acme")).toEqual([]);
    localStorage.setItem("yerd.tinker.acme", JSON.stringify({ a: 1 }));
    expect(loadTinkerHistory("acme")).toEqual([]);
    localStorage.setItem("yerd.tinker.acme", JSON.stringify(["ok", 3, null]));
    expect(loadTinkerHistory("acme")).toEqual(["ok"]);
  });

  it("labels a snippet by its first line", () => {
    expect(snippetLabel("User::count()")).toBe("User::count()");
    expect(snippetLabel("\n$u = User::first();\n$u->name\n")).toBe("$u = User::first(); …");
    expect(snippetLabel("x".repeat(80), 10)).toBe(`${"x".repeat(9)}…`);
  });
});
