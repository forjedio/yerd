import { beforeEach, describe, expect, it, vi } from "vitest";

const storage = new Map<string, string>();
const storageStub = {
  getItem: (k: string) => storage.get(k) ?? null,
  setItem: (k: string, v: string) => void storage.set(k, v),
  removeItem: (k: string) => void storage.delete(k),
  clear: () => storage.clear(),
};
vi.stubGlobal("localStorage", storageStub);

import type { SiteEntry, StatusReport } from "@/ipc/types";

import {
  RECENT_LIMIT,
  buildJumpList,
  flatJumpList,
  healthStrip,
  loadRecent,
  rememberRecent,
  withRecent,
} from "./trayPanel";

function site(name: string, overrides: Partial<SiteEntry> = {}): SiteEntry {
  return {
    name,
    document_root: `/Users/me/Code/${name}`,
    php: "8.4",
    secure: false,
    kind: "parked",
    ...overrides,
  } as SiteEntry;
}

function report(overrides: Partial<StatusReport> = {}): StatusReport {
  return {
    tld: "test",
    http: { requested: 80, bound: 80, fell_back: false },
    https: { requested: 443, bound: 443, fell_back: false },
    ca: { trusted_system: true },
    resolver_installed: true,
    ...overrides,
  } as unknown as StatusReport;
}

function names(groups: ReturnType<typeof buildJumpList>): [string, string[]][] {
  return groups.map((g) => [g.key, g.sites.map((s) => s.name)]);
}

const SITES = [
  site("zeta"),
  site("alpha", { favourite: true }),
  site("blog", { domains: ["blog.test", "admin.blog.test"] }),
  site("shop", { favourite: true }),
  site("api", { document_root: "/Users/me/Code/clients/api" }),
];

describe("buildJumpList", () => {
  it.each([
    [
      "groups favourites, then recent, then the rest by name",
      ["zeta"],
      "",
      [
        ["favourites", ["alpha", "shop"]],
        ["recent", ["zeta"]],
        ["sites", ["api", "blog"]],
      ],
    ],
    [
      "keeps a recent favourite under Favourites only and skips unknown names",
      ["shop", "gone", "blog"],
      "",
      [
        ["favourites", ["alpha", "shop"]],
        ["recent", ["blog"]],
        ["sites", ["api", "zeta"]],
      ],
    ],
    ["matches an extra domain", [], "admin.", [["sites", ["blog"]]]],
    ["matches the tildified path", [], "clients/", [["sites", ["api"]]]],
    ["drops every empty group", ["zeta"], "nomatch", []],
  ] as const)("%s", (_name, recent, query, expected) => {
    expect(names(buildJumpList(SITES, recent, query, "test", "/Users/me"))).toEqual(expected);
  });

  it("flattens the groups in display order", () => {
    const groups = buildJumpList(SITES, ["zeta"], "", "test", "/Users/me");
    expect(flatJumpList(groups).map((s) => s.name)).toEqual(["alpha", "shop", "zeta", "api", "blog"]);
  });
});

describe("recent sites", () => {
  beforeEach(() => {
    storage.clear();
    storageStub.setItem = (k: string, v: string) => void storage.set(k, v);
  });

  it.each([
    ["puts the newest first", ["a", "b"], "c", ["c", "a", "b"]],
    ["moves an existing name to the front", ["a", "b", "c"], "b", ["b", "a", "c"]],
    ["caps the list", ["a", "b", "c", "d", "e"], "f", ["f", "a", "b", "c", "d"]],
  ] as const)("%s", (_name, list, name, expected) => {
    expect(withRecent(list, name)).toEqual(expected);
    expect(withRecent(list, name).length).toBeLessThanOrEqual(RECENT_LIMIT);
  });

  it.each([
    ["nothing stored", null, []],
    ["malformed JSON", "{not json", []],
    ["not an array", '{"a":1}', []],
    ["non-string entries", '["a", 2, "b"]', ["a", "b"]],
  ] as const)("reads %s", (_name, raw, expected) => {
    if (raw !== null) storage.set("yerd.trayPanel.recent", raw);
    expect(loadRecent()).toEqual(expected);
  });

  it("persists what it remembers", () => {
    const first = rememberRecent([], "a");
    expect(rememberRecent(first, "b")).toEqual(["b", "a"]);
    expect(loadRecent()).toEqual(["b", "a"]);
  });

  it("still returns the new list when saving throws", () => {
    storageStub.setItem = () => {
      throw new Error("quota");
    };
    expect(rememberRecent([], "a")).toEqual(["a"]);
  });

  it("keeps in-session history across consecutive failed saves", () => {
    storageStub.setItem = () => {
      throw new Error("quota");
    };
    const first = rememberRecent([], "a");
    expect(rememberRecent(first, "b")).toEqual(["b", "a"]);
  });
});

describe("healthStrip", () => {
  it.each([
    ["no report", null, { tone: "down", text: "Yerd isn't running", to: "/overview" }],
    ["all healthy", report(), { tone: "ok", text: "Everything is working", to: "/overview" }],
    [
      "the first problem with its link",
      report({ ca: { trusted_system: false } } as Partial<StatusReport>),
      { tone: "warn", text: "Local CA isn't trusted", to: "/doctor" },
    ],
    [
      "a bad problem ahead of an earlier warning",
      report({
        ca: { trusted_system: false },
        web_unbound: { http: 80, https: 443 },
      } as Partial<StatusReport>),
      { tone: "bad", text: "Couldn't bind web ports 80/443 — they're in use", to: "/general" },
    ],
    [
      "the first of several equally severe problems",
      report({
        ca: { trusted_system: false },
        resolver_installed: false,
      } as Partial<StatusReport>),
      { tone: "warn", text: "Local CA isn't trusted", to: "/doctor" },
    ],
    [
      "the first of several bad problems",
      report({
        dns_unbound: 53,
        web_unbound: { http: 80, https: 443 },
      } as Partial<StatusReport>),
      { tone: "bad", text: "Couldn't bind DNS port 53 — .test names won't resolve", to: "/general" },
    ],
  ] as const)("%s", (_name, input, expected) => {
    expect(healthStrip(input)).toEqual(expected);
  });
});
