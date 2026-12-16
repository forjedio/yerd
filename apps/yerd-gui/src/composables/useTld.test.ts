import { afterEach, describe, expect, it } from "vitest";

import type { StatusReport } from "@/ipc/types";

import { useDaemon } from "./useDaemon";
import { DEFAULT_TLD, useTld } from "./useTld";

afterEach(() => {
  useDaemon().report.value = null;
});

describe("useTld", () => {
  it("falls back to test before the first report", () => {
    expect(useTld().value).toBe(DEFAULT_TLD);
  });

  it("follows the configured TLD in the status report", () => {
    const tld = useTld();
    useDaemon().report.value = { tld: "yerd" } as StatusReport;
    expect(tld.value).toBe("yerd");
    useDaemon().report.value = { tld: "lan" } as StatusReport;
    expect(tld.value).toBe("lan");
  });
});
