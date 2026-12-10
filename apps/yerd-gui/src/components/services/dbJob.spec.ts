import { describe, expect, it } from "vitest";

import { jobWarnings, warningDetail, withWarnings } from "./dbJob";

describe("dbJob", () => {
  it("keeps only warning lines, without the prefix", () => {
    expect(
      jobWarnings([
        "Read 1.0 MB",
        "warning: app may be partially restored",
        "warnings: no",
      ]),
    ).toEqual(["app may be partially restored"]);
  });

  it("appends warnings to a message and builds a toast detail", () => {
    expect(withWarnings("boom", [])).toBe("boom");
    expect(withWarnings("boom", ["a", "b"])).toBe("boom\na\nb");
    expect(warningDetail([])).toBeUndefined();
    expect(warningDetail(["a"])).toBe("a");
  });
});
