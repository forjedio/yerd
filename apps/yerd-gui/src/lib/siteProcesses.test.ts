import { describe, expect, it } from "vitest";

import { isLive, readinessFrom, readinessLabel, readinessParts, wholeNumber } from "./siteProcesses";

describe("wholeNumber", () => {
  it.each([
    ["15", 15],
    [" 7 ", 7],
    ["0", null],
    ["-3", null],
    ["1.5", null],
    ["abc", null],
    ["", null],
  ])("%j -> %j", (text, expected) => {
    expect(wholeNumber(text)).toBe(expected);
  });

  it("honours the range", () => {
    expect(wholeNumber("65536", 1, 65535)).toBeNull();
    expect(wholeNumber("65535", 1, 65535)).toBe(65535);
  });
});

describe("readiness", () => {
  it.each([
    ["default", "", undefined],
    ["tcp", "5173", { tcp: 5173 }],
    ["tcp", "0", null],
    ["file", " public/hot ", { file: "public/hot" }],
    ["file", "", null],
    ["delay", "4", { delay: 4 }],
    ["delay", "x", null],
  ] as const)("%s %j", (kind, value, expected) => {
    expect(readinessFrom(kind, value)).toEqual(expected);
  });

  it("round-trips through the dialog fields", () => {
    for (const r of [{ tcp: 8080 }, { file: "storage/ready" }, { delay: 2 }]) {
      const parts = readinessParts(r);
      expect(readinessFrom(parts.kind, parts.value)).toEqual(r);
    }
    expect(readinessParts(undefined)).toEqual({ kind: "default", value: "" });
  });

  it("labels each kind", () => {
    expect(readinessLabel({ tcp: 5173 })).toBe("port 5173");
    expect(readinessLabel({ file: "public/hot" })).toBe("file public/hot");
    expect(readinessLabel({ delay: 3 })).toBe("after 3s");
    expect(readinessLabel(undefined)).toBeNull();
  });
});

describe("isLive", () => {
  it.each([
    ["running", true],
    ["starting", true],
    ["stopping", true],
    ["stopped", false],
    ["exited", false],
    ["failed", false],
  ] as const)("%s -> %s", (state, expected) => {
    expect(isLive(state)).toBe(expected);
  });
});
