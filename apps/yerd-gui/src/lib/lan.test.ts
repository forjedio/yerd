import { describe, expect, it } from "vitest";

import type { LanSite, SiteEntry } from "@/ipc/types";

import { codeMinutesLeft, lanSiteState, openableSites, remoteSetupCommand, warningText } from "./lan";

const lan = (over: Partial<LanSite> = {}): LanSite => ({
  site: "shop",
  port: 7400,
  listening: false,
  ...over,
});

describe("lan helpers", () => {
  it("lanSiteState reads the URL and the listener", () => {
    expect(lanSiteState(lan())).toBe("waiting");
    expect(lanSiteState(lan({ url: "http://10.0.0.2:7400", listening: true }))).toBe("serving");
    expect(lanSiteState(lan({ url: "http://10.0.0.2:7400", listening: false }))).toBe("unbound");
  });

  it("warningText names the .env key and explains Vite", () => {
    expect(warningText({ kind: "local_env_url", key: "ASSET_URL" }, "test")).toContain("ASSET_URL");
    expect(warningText({ kind: "local_env_url", key: "APP_URL" }, "yerd")).toContain("a .yerd host");
    expect(warningText({ kind: "vite" }, "test")).toContain("Vite");
  });

  it("remoteSetupCommand verifies the hash before running the script", () => {
    const cmd = remoteSetupCommand("http://10.0.0.2:1057/remote-setup?code=c", "ab12");
    expect(cmd).toContain("'http://10.0.0.2:1057/remote-setup?code=c'");
    expect(cmd).toContain('= "ab12" ]');
    expect(cmd.indexOf("openssl")).toBeLessThan(cmd.indexOf("sudo bash"));
  });

  it("openableSites skips open sites and sorts by name", () => {
    const sites = [{ name: "zeta" }, { name: "shop" }, { name: "blog" }] as SiteEntry[];
    expect(openableSites(sites, [lan()])).toEqual(["blog", "zeta"]);
  });

  it.each([
    [600_000, 0, 10],
    [600_000, 1, 10],
    [600_000, 540_001, 1],
    [600_000, 599_999, 1],
    [600_000, 600_000, null],
    [600_000, 700_000, null],
  ])("codeMinutesLeft(%i, %i) is %s", (deadline, now, want) => {
    expect(codeMinutesLeft(deadline, now)).toBe(want);
  });
});
