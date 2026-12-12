import { describe, expect, it } from "vitest";

import {
  commandList,
  componentLabel,
  foundButUnusable,
  foundNote,
  installLabel,
  installedNote,
  isSelfManaged,
  needsComposer,
  NODE_TOOL,
  onPathNote,
  splitTools,
  statusText,
  toolDescription,
  updatedVersion,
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

describe("splitTools", () => {
  it.each([
    {
      name: "node installed is dropped",
      tools: [tool(NODE_TOOL, { installed: true }), tool("composer", { installed: true })],
      installed: ["composer"],
      available: [],
    },
    {
      name: "node not installed is dropped",
      tools: [tool(NODE_TOOL), tool("bun")],
      installed: [],
      available: ["bun"],
    },
    {
      name: "daemon order is kept",
      tools: [
        tool("composer", { installed: true }),
        tool("bun"),
        tool("pnpm", { installed: true }),
        tool("laravel"),
        tool("wp-cli", { external: true }),
      ],
      installed: ["composer", "pnpm"],
      available: ["bun", "laravel", "wp-cli"],
    },
    { name: "empty", tools: [], installed: [], available: [] },
  ])("$name", ({ tools, installed, available }) => {
    const split = splitTools(tools);
    expect(ids(split.installed)).toEqual(installed);
    expect(ids(split.available)).toEqual(available);
  });
});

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
