import { afterEach, describe, expect, it } from "vitest";

import { setLocale } from "@/i18n";

import {
  formatLoadAvg,
  humaniseAgo,
  humaniseBytes,
  humaniseUptime,
  joinWithAnd,
  runStateDotClass,
} from "./utils";

afterEach(() => {
  setLocale("en");
});

describe("humaniseAgo", () => {
  const now = 1_000_000;
  it.each([
    ["en", 10, "just now"],
    ["en", 60, "1 minute ago"],
    ["en", 240, "4 minutes ago"],
    ["en", 7_200, "2 hours ago"],
    ["en", 86_400, "1 day ago"],
    ["fr", 60, "il y a 1 minute"],
    ["fr", 3_600, "il y a 1 heure"],
    ["fr", 172_800, "il y a 2 jours"],
    ["es", 240, "hace 4 minutos"],
    ["es", 86_400, "hace 1 día"],
    ["nl", 240, "4 minuten geleden"],
    ["de", 60, "vor 1 Minute"],
    ["de", 172_800, "vor 2 Tagen"],
    ["zh", 60, "1 分钟前"],
    ["zh", 172_800, "2 天前"],
  ] as const)("%s, %i seconds ago", (lang, age, expected) => {
    setLocale(lang);
    expect(humaniseAgo(now - age, now)).toBe(expected);
  });
});

describe("joinWithAnd", () => {
  it.each([
    ["en", [], ""],
    ["en", ["a"], "a"],
    ["en", ["a", "b", "c"], "a, b and c"],
    ["fr", ["a", "b"], "a et b"],
    ["es", ["a", "b", "c"], "a, b y c"],
    ["nl", ["a", "b", "c"], "a, b en c"],
    ["de", ["a", "b"], "a und b"],
    ["zh", ["a", "b", "c"], "a、b和c"],
  ] as const)("%s %j", (lang, names, expected) => {
    setLocale(lang);
    expect(joinWithAnd(names)).toBe(expected);
  });
});

describe("humaniseBytes", () => {
  it("renders base-2 units", () => {
    expect(humaniseBytes(512)).toBe("512 B");
    expect(humaniseBytes(1536)).toBe("1.5 KB");
    expect(humaniseBytes(5 * 1024 * 1024)).toBe("5.0 MB");
  });
  it("dashes on null/undefined", () => {
    expect(humaniseBytes(null)).toBe("-");
    expect(humaniseBytes(undefined)).toBe("-");
  });
});

describe("humaniseUptime", () => {
  it("composes d/h/m", () => {
    expect(humaniseUptime(90061)).toBe("1d 1h 1m");
    expect(humaniseUptime(3661)).toBe("1h 1m");
    expect(humaniseUptime(0)).toBe("0s");
  });
});

describe("formatLoadAvg", () => {
  it("converts hundredths back to x.xx (per status.rs)", () => {
    // load_avg is each value × 100; 100 -> 1.00, 50 -> 0.50, 25 -> 0.25.
    expect(formatLoadAvg([100, 50, 25])).toBe("1.00  0.50  0.25");
  });
  it("dashes when unavailable", () => {
    expect(formatLoadAvg(null)).toBe("-");
  });
});

describe("runStateDotClass", () => {
  const cases = [
    { state: "running", dot: "bg-success" },
    { state: "failed", dot: "bg-destructive" },
    { state: "stopped", dot: "bg-faint" },
    { state: undefined, dot: "bg-faint" },
  ] as const;

  for (const { state, dot } of cases) {
    it(`colours ${state ?? "an unreported state"} ${dot}`, () => {
      expect(runStateDotClass(state)).toBe(dot);
    });
  }
});
