import { describe, expect, it } from "vitest";

import {
  categoryLabel,
  categoryOf,
  commandList,
  componentLabel,
  foundButUnusable,
  foundNote,
  inTab,
  installLabel,
  installedNote,
  isSelfManaged,
  isToolTab,
  matchesFilter,
  monogram,
  needsComposer,
  NODE_TOOL,
  onPathNote,
  pinnedDefault,
  statusText,
  tabCounts,
  tileName,
  TOOL_CATEGORIES,
  toolDescription,
  toolSections,
  updatedVersion,
  updateReason,
} from "./tooling";
import type { ToolStatus } from "@/ipc/types";

function tool(id: string, extra: Partial<ToolStatus> = {}): ToolStatus {
  return {
    id,
    display_name: id,
    installed: false,
    version: null,
    binaries: [id],
    ...extra,
  };
}

const ids = (list: ToolStatus[]) => list.map((t) => t.id);

describe("needsComposer", () => {
  it.each([
    { id: "laravel", composer: { installed: true }, expected: false },
    { id: "laravel", composer: { external: true }, expected: true },
    { id: "laravel", composer: null, expected: true },
    { id: "wp-cli", composer: { installed: true }, expected: false },
    { id: "wp-cli", composer: { external: true }, expected: true },
    { id: "wp-cli", composer: null, expected: true },
    { id: "bun", composer: null, expected: false },
    { id: "composer", composer: null, expected: false },
  ])("$id with composer $composer is $expected", ({ id, composer, expected }) => {
    const t = tool(id);
    const tools = composer ? [tool("composer", composer), t] : [t];
    expect(needsComposer(t, tools)).toBe(expected);
  });
});

describe("command copy", () => {
  it.each([
    [[], ""],
    [["composer"], "composer"],
    [["bun", "bunx"], "bun and bunx"],
    [["node", "npm", "npx"], "node, npm and npx"],
  ])("commandList(%j) is %j", (bins, expected) => {
    expect(commandList(bins)).toBe(expected);
  });

  it.each([
    [["composer"], "composer is on your PATH"],
    [["bun", "bunx"], "bun and bunx are on your PATH"],
    [["node", "npm", "npx"], "node, npm and npx are on your PATH"],
  ])("onPathNote(%j) is %j", (bins, expected) => {
    expect(onPathNote(bins)).toBe(expected);
  });
});

describe("isSelfManaged", () => {
  it.each([
    ["rustup", true],
    ["composer", false],
    ["bun", false],
    ["cloudflared", false],
  ])("%s is %s", (id, expected) => {
    expect(isSelfManaged(tool(id, { installed: true }))).toBe(expected);
  });
});

describe("pinnedDefault", () => {
  it.each([
    { id: "rustup", def: "1.85.0-aarch64-apple-darwin", want: true },
    { id: "rustup", def: "nightly-aarch64-apple-darwin", want: true },
    { id: "rustup", def: "nightly-x86_64-apple-darwin", want: true },
    { id: "rustup", def: "", want: false },
    { id: "rustup", def: null, want: false },
    { id: "rustup", def: undefined, want: false },
    { id: "composer", def: "1.85.0-aarch64-apple-darwin", want: false },
  ])("$id with $def is $want", ({ id, def, want }) => {
    expect(pinnedDefault(tool(id, { installed: true, default_toolchain: def }))).toBe(want);
  });
});

describe("updatedVersion", () => {
  it.each([
    [
      tool("rustup", { version: "1.29.0", components: [{ name: "rustc", version: "1.100.1" }] }),
      "1.100.1",
    ],
    [tool("rustup", { version: "1.29.0", components: [{ name: "rustc", version: null }] }), undefined],
    [tool("rustup", { version: "1.29.0" }), undefined],
    [tool("composer", { version: "2.8.4" }), "2.8.4"],
    [tool("composer"), undefined],
  ])("%j gives %s", (t, expected) => {
    expect(updatedVersion(t)).toBe(expected);
  });
});

describe("componentLabel", () => {
  it.each([
    [{ name: "cargo", version: "1.96.0" }, "cargo 1.96.0"],
    [{ name: "rustc", version: "1.99.0-nightly" }, "rustc 1.99.0-nightly"],
    [{ name: "rustc", version: null }, "rustc -"],
  ])("%j is %j", (c, expected) => {
    expect(componentLabel(c)).toBe(expected);
  });
});

describe("installedNote", () => {
  it.each([
    [
      tool("rustup", { binaries: ["rustup", "cargo", "rustc"] }),
      "Open a new terminal to use rustup, cargo and rustc",
    ],
    [tool("composer"), "composer is on your PATH"],
    [tool("bun", { binaries: ["bun", "bunx"] }), "bun and bunx are on your PATH"],
    [tool("laravel-cli", { binaries: [] }), "Used by New site; not on your PATH"],
    [
      tool("adminer", { binaries: [], web_tool: { domain: "db.test", conflict: null } }),
      "Open it from a database's menu in Services, or visit db.test",
    ],
    [
      tool("adminer", {
        display_name: "Adminer",
        binaries: [],
        web_tool: { domain: "db.test", conflict: "db" },
      }),
      "db.test is used by db, so Adminer isn't served there. Change its domain on the Adminer row in Tooling.",
    ],
  ])("$id", (t, expected) => {
    expect(installedNote(t)).toBe(expected);
  });
});

describe("toolDescription", () => {
  it.each([
    ["composer", "PHP dependency manager"],
    ["bun", "Fast JavaScript runtime and package manager"],
    ["wp-cli", "The wp command for managing WordPress sites"],
    ["cloudflared", "Cloudflare Tunnel connector - used by Share"],
    ["ngrok", "ngrok agent - public tunnels to your local sites"],
    ["zrok", "zrok (zrok2) - open-source public tunnels to your local sites"],
    ["rustup", "Rust toolchain installer - provides cargo and rustc in ~/.cargo"],
    ["go", "The Go toolchain (go, gofmt). Laravel for Go needs Go 1.27 or newer."],
    [
      "laravel-cli",
      "The official Laravel CLI, used by New site for Laravel Rust and Go. Not on your PATH: laravel stays the Laravel Installer.",
    ],
    [
      "adminer",
      "Web-based database manager for your MySQL, MariaDB and PostgreSQL services. Runs on your default PHP version.",
    ],
    ["unknown", ""],
  ])("%s", (id, expected) => {
    expect(toolDescription(id)).toBe(expected);
  });
});

describe("foundButUnusable", () => {
  it.each([
    { name: "found too old", extra: { external_path: "/usr/local/go/bin/go" }, expected: true },
    {
      name: "found, satisfying",
      extra: { external: true, external_path: "/usr/local/go/bin/go" },
      expected: false,
    },
    {
      name: "installed",
      extra: { installed: true, version: "1.27.4", external_path: "/usr/local/go/bin/go" },
      expected: false,
    },
    { name: "nothing found", extra: {}, expected: false },
  ])("$name is $expected", ({ extra, expected }) => {
    expect(foundButUnusable(tool("go", extra))).toBe(expected);
  });
});

describe("installLabel", () => {
  it.each([
    { name: "an outdated Go", t: tool("go", { display_name: "Go", external_path: "/usr/local/go/bin/go", external_version: "1.26.1" }), expected: "Install Go" },
    { name: "a missing Go", t: tool("go", { display_name: "Go" }), expected: "Install" },
    { name: "an external Composer", t: tool("composer", { display_name: "Composer", external: true, external_path: "/opt/homebrew/bin/composer" }), expected: "Install" },
  ])("$name reads $expected", ({ t, expected }) => {
    expect(installLabel(t)).toBe(expected);
  });
});

describe("foundNote", () => {
  it.each([
    [
      tool("go", { display_name: "Go", external_path: "/usr/local/go/bin/go", external_version: "1.26.1" }),
      "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Install Yerd's Go, which goes ahead of it on your PATH, or run `yerd install tool go`.",
    ],
    [
      tool("go", { display_name: "Go", external_path: "/opt/go/bin/go" }),
      "Go (version unknown) installed at /opt/go/bin/go, needs 1.27 or newer. Install Yerd's Go, which goes ahead of it on your PATH, or run `yerd install tool go`.",
    ],
  ])("%#", (t, expected) => {
    expect(foundNote(t)).toBe(expected);
  });
});

describe("statusText", () => {
  it.each([
    ["3/5 [===============>-----------]  60%", "3/5 · 60%"],
    ["0/5 [>---------------------------]   0%", "0/5 · 0%"],
    ["  - Downloading illuminate/support (v13.43.0)", "Downloading illuminate/support (v13.43.0)"],
    ["Installing Laravel Installer…", "Installing Laravel Installer…"],
    ["   ", null],
    ["[====]", null],
  ])("%j becomes %j", (line, expected) => {
    expect(statusText(line)).toBe(expected);
  });
});

/** Mirrors `Tool::ALL` in `bin/yerdd/src/tools/mod.rs`; keep the two in step. */
const KNOWN_TOOL_IDS = [
  "composer",
  "node",
  "bun",
  "pnpm",
  "laravel",
  "wp-cli",
  "cloudflared",
  "ngrok",
  "zrok",
  "rustup",
  "go",
  "laravel-cli",
  "adminer",
];

describe("categoryOf", () => {
  const expected: Record<string, string> = {
    composer: "php",
    laravel: "php",
    "laravel-cli": "php",
    "wp-cli": "php",
    pnpm: "javascript",
    bun: "javascript",
    rustup: "languages",
    go: "languages",
    cloudflared: "tunnels",
    ngrok: "tunnels",
    zrok: "tunnels",
    adminer: "general",
  };

  it.each(KNOWN_TOOL_IDS.filter((id) => id !== NODE_TOOL))("maps %s to its section", (id) => {
    expect(categoryOf(id)).toBe(expected[id]);
  });

  it("puts an unknown id in General Tooling", () => {
    expect(categoryOf("something-new")).toBe("general");
  });

  it("has exactly the five sections in order, each labelled", () => {
    expect([...TOOL_CATEGORIES]).toEqual(["php", "javascript", "languages", "tunnels", "general"]);
    for (const c of TOOL_CATEGORIES) expect(categoryLabel(c)).not.toMatch(/^$|^tooling\./);
  });
});

describe("toolSections", () => {
  const tools = [
    tool("adminer", { installed: true }),
    tool("zrok"),
    tool(NODE_TOOL, { installed: true }),
    tool("future-tool", { display_name: "Future" }),
    tool("bun", { installed: true }),
    tool("wp-cli"),
    tool("composer", { installed: true }),
    tool("rustup", { installed: true, display_name: "rustup" }),
  ];
  const shape = (tab: Parameters<typeof toolSections>[1], query = "") =>
    toolSections(tools, tab, query).map((s) => [s.category, ids(s.tools)]);

  it.each([
    {
      tab: "all" as const,
      query: "",
      want: [
        ["php", ["composer", "wp-cli"]],
        ["javascript", ["bun"]],
        ["languages", ["rustup"]],
        ["tunnels", ["zrok"]],
        ["general", ["adminer", "future-tool"]],
      ],
    },
    {
      tab: "installed" as const,
      query: "",
      want: [
        ["php", ["composer"]],
        ["javascript", ["bun"]],
        ["languages", ["rustup"]],
        ["general", ["adminer"]],
      ],
    },
    {
      tab: "available" as const,
      query: "",
      want: [
        ["php", ["wp-cli"]],
        ["tunnels", ["zrok"]],
        ["general", ["future-tool"]],
      ],
    },
    { tab: "all" as const, query: "  RUST ", want: [["languages", ["rustup"]]] },
    { tab: "all" as const, query: "nothing", want: [] },
  ])("$tab with '$query'", ({ tab, query, want }) => {
    expect(shape(tab, query)).toEqual(want);
  });
});

describe("tabs", () => {
  const tools = [
    tool("composer", { installed: true, update_available: "2.9.0" }),
    tool("rustup", { installed: true, update_available: "1.100.1" }),
    tool("bun", { installed: true }),
    tool("pnpm"),
    tool(NODE_TOOL, { installed: true, update_available: "v24.2.0" }),
  ];

  it.each([
    { tab: "installed" as const, want: ["composer", "rustup", "bun"] },
    { tab: "updates" as const, want: ["composer", "rustup"] },
    { tab: "available" as const, want: ["pnpm"] },
    { tab: "all" as const, want: ["composer", "rustup", "bun", "pnpm"] },
  ])("inTab $tab", ({ tab, want }) => {
    expect(ids(tools.filter((x) => x.id !== NODE_TOOL && inTab(x, tab)))).toEqual(want);
  });

  it("counts every tab without Node", () => {
    expect(tabCounts(tools)).toEqual({ installed: 3, updates: 2, available: 1, all: 4 });
  });

  it.each([
    ["installed", true],
    ["updates", true],
    ["available", true],
    ["all", true],
    ["other", false],
    ["", false],
  ])("isToolTab(%s) is %s", (v, want) => {
    expect(isToolTab(v)).toBe(want);
  });
});

describe("matchesFilter", () => {
  it.each([
    { name: "Composer", query: "", want: true },
    { name: "Composer", query: "comp", want: true },
    { name: "Composer", query: "  COMP  ", want: true },
    { name: "Composer", query: "bun", want: false },
  ])("'$query' against $name is $want", ({ name, query, want }) => {
    expect(matchesFilter(tool("composer", { display_name: name }), query)).toBe(want);
  });

  it("matches rustup by its tile name", () => {
    expect(matchesFilter(tool("rustup", { display_name: "rustup" }), "rust")).toBe(true);
    expect(matchesFilter(tool("rustup", { display_name: "rustup" }), "Rust ")).toBe(true);
  });
});

describe("tile names and monograms", () => {
  it.each([
    { id: "rustup", display: "rustup", name: "Rust", mark: "Rs" },
    { id: "laravel", display: "Laravel installer", name: "Laravel installer", mark: "La" },
    { id: "laravel-cli", display: "Laravel CLI", name: "Laravel CLI", mark: "LC" },
    { id: "future-tool", display: "Xylophone", name: "Xylophone", mark: "Xy" },
  ])("$id", ({ id, display, name, mark }) => {
    const x = tool(id, { display_name: display });
    expect(tileName(x)).toBe(name);
    expect(monogram(x)).toBe(mark);
  });
});

describe("updateReason", () => {
  it.each([
    { name: "needs Composer", t: tool("laravel", { installed: true }), blocked: true, want: "Yerd's own Composer is required" },
    { name: "known update", t: tool("composer", { installed: true, update_available: "2.9.0" }), blocked: false, want: "Update to 2.9.0" },
    { name: "rustup", t: tool("rustup", { installed: true }), blocked: false, want: "Up to date" },
    { name: "rustup pinned", t: tool("rustup", { installed: true, default_toolchain: "1.85.0-aarch64-apple-darwin" }), blocked: false, want: "Your default Rust toolchain is pinned or a nightly" },
    { name: "rustup with update", t: tool("rustup", { installed: true, update_available: "1.101.0" }), blocked: false, want: "Update to 1.101.0" },
    { name: "up to date", t: tool("bun", { installed: true }), blocked: false, want: "Up to date" },
  ])("$name", ({ t, blocked, want }) => {
    expect(updateReason(t, blocked)).toContain(want);
  });
});
