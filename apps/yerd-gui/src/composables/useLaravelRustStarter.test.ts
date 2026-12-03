import { flushPromises } from "@vue/test-utils";
import { effectScope, reactive } from "vue";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const listTools = vi.hoisted(() => vi.fn());
const availablePhp = vi.hoisted(() => vi.fn());
const installPhpWithProgress = vi.hoisted(() => vi.fn());
const installToolStreamed = vi.hoisted(() => vi.fn());
const pollJobToEnd = vi.hoisted(() => vi.fn());

vi.mock("@/ipc/client", () => ({
  IpcError: class IpcError extends Error {},
  availablePhp,
  installPhpWithProgress,
  installToolStreamed,
  listTools,
  pollJobToEnd,
}));

vi.mock("@/composables/useDaemon", () => ({
  useDaemon: () => ({ refresh: vi.fn() }),
}));

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: vi.fn(), error: vi.fn() }),
}));

import { rustAtLeast199, useLaravelRustStarter } from "./useLaravelRustStarter";
import { useToolPrereqs } from "./useToolPrereqs";
import type { LaravelRustDatabase, ToolStatus } from "@/ipc/types";

function rustup(rustc: string | null): ToolStatus {
  return {
    id: "rustup",
    display_name: "rustup",
    installed: false,
    external: true,
    version: "1.28.2",
    binaries: [],
    components: [
      { name: "cargo", version: rustc },
      { name: "rustc", version: rustc },
    ],
  };
}

const scopes: ReturnType<typeof effectScope>[] = [];

async function setup(tools: ToolStatus[], name = "blog") {
  listTools.mockResolvedValue(tools);
  const basics = reactive({ name, location: "/srv", php: "8.4", secure: true });
  const scope = effectScope();
  scopes.push(scope);
  const result = scope.run(() => {
    const prereqs = reactive(useToolPrereqs(() => true));
    const starter = reactive(
      useLaravelRustStarter(basics, {
        phpVersions: () => ["8.4"],
        defaultPhp: () => "8.4",
        prereqs,
        report: () => null,
      }),
    );
    return { prereqs, starter };
  });
  if (!result) throw new Error("setup failed");
  await result.prereqs.refresh();
  result.starter.reset();
  await flushPromises();
  return { basics, ...result };
}

beforeEach(() => {
  vi.clearAllMocks();
});

afterEach(() => {
  scopes.splice(0).forEach((s) => s.stop());
});

describe("rustAtLeast199", () => {
  it.each([
    ["1.98.9", false],
    ["1.99.0", true],
    ["1.100.1", true],
    ["1.99.0-nightly", true],
    ["2.0.0", true],
    ["garbage", false],
    [null, false],
  ])("%s -> %s", (version, want) => {
    expect(rustAtLeast199(version)).toBe(want);
  });
});

describe("useLaravelRustStarter spec", () => {
  it("defaults to SQLite and builds a spec per database", async () => {
    const { starter } = await setup([rustup("1.100.1")]);
    expect(starter.form.database).toBe("sqlite");
    for (const database of ["sqlite", "postgres", "mysql"] as LaravelRustDatabase[]) {
      starter.form.database = database;
      expect(starter.buildSpec()).toEqual({
        name: "blog",
        parent_dir: "/srv",
        php: "8.4",
        secure: true,
        framework: { framework: "laravel_rust", options: { database } },
      });
    }
    starter.reset();
    expect(starter.form.database).toBe("sqlite");
  });

  it("hides PHP and summarises the database", async () => {
    const { starter } = await setup([rustup("1.100.1")]);
    expect(starter.usesPhp).toBe(false);
    starter.form.database = "postgres";
    expect(starter.doneSummary).toBe("Laravel Rust · PostgreSQL");
    expect(starter.command).toBe("laravel new blog --rust");
  });

  it("lists Provisioning database only for a service database", async () => {
    const { starter } = await setup([rustup("1.100.1")]);
    expect(starter.phases).not.toContain("Provisioning database");
    starter.form.database = "postgres";
    expect(starter.phases).toContain("Provisioning database");
  });

  it("previews the lowercased name the daemon creates", async () => {
    expect((await setup([rustup("1.100.1")], "Blog")).starter.command).toBe(
      "laravel new blog --rust",
    );
  });

  it("requires a name starting with a letter, without underscores", async () => {
    expect((await setup([rustup("1.100.1")], "3d-shop")).starter.optionsValid).toBe(false);
    expect((await setup([rustup("1.100.1")], "my_app")).starter.optionsValid).toBe(false);
  });

  it("rejects names Yerd can't use as a site name", async () => {
    expect((await setup([rustup("1.100.1")], "blog-")).starter.optionsValid).toBe(false);
    expect((await setup([rustup("1.100.1")], `a${"b".repeat(63)}`)).starter.optionsValid).toBe(false);
    expect((await setup([rustup("1.100.1")], `a${"b".repeat(62)}`)).starter.optionsValid).toBe(true);
    expect((await setup([rustup("1.100.1")], "Blog-2")).starter.optionsValid).toBe(true);
  });

  it("notes the Node install only when Node is missing", async () => {
    const without = await setup([rustup("1.100.1")]);
    expect(without.starter.note).toBe("Installs Node, downloads the Laravel CLI on first use");
    const node: ToolStatus = {
      id: "node",
      display_name: "Node",
      installed: true,
      version: "22",
      binaries: [],
    };
    const withNode = await setup([rustup("1.100.1"), node]);
    expect(withNode.starter.note).toBe("Downloads the Laravel CLI on first use");
  });
});

describe("useLaravelRustStarter prerequisites", () => {
  it("is not ready without rustup and installs it", async () => {
    const { starter } = await setup([]);
    expect(starter.ready).toBe(false);
    expect(starter.prereqRows[0]?.blockedReason).toBeUndefined();
    expect(starter.prereqRows[0]?.actionLabel).toBeUndefined();
    installToolStreamed.mockResolvedValue("job-1");
    pollJobToEnd.mockResolvedValue({ state: "succeeded" });
    await starter.installAll();
    expect(installToolStreamed).toHaveBeenCalledWith("rustup");
  });

  it("offers Update Rust for Rust 1.95 and becomes ready after the update", async () => {
    const { starter } = await setup([rustup("1.95.0")]);
    expect(starter.ready).toBe(false);
    const row = starter.prereqRows[0];
    expect(row?.sub).toBe("Rust 1.95.0 installed, needs 1.99 or newer");
    expect(row?.actionLabel).toBe("Update Rust");
    expect(row?.busyLabel).toBe("Updating");
    expect(row?.blockedReason).toBeUndefined();
    installToolStreamed.mockResolvedValue("job-1");
    pollJobToEnd.mockResolvedValue({ state: "succeeded" });
    listTools.mockResolvedValue([rustup("1.100.1")]);
    await starter.installAll();
    expect(installToolStreamed).toHaveBeenCalledWith("rustup");
    expect(starter.ready).toBe(true);
    expect(starter.prereqRows[0]?.sub).toBe("rustup, Rust 1.99+");
  });

  it("points at rustup default when Rust is still old after updating stable", async () => {
    const { starter } = await setup([rustup("1.95.0")]);
    installToolStreamed.mockResolvedValue("job-1");
    pollJobToEnd.mockResolvedValue({ state: "succeeded" });
    await starter.prereqRows[0]?.install();
    expect(starter.ready).toBe(false);
    expect(starter.prereqRows[0]?.sub).toBe(
      "Rust 1.95.0 is still your default after updating stable: run `rustup default stable`",
    );
    starter.reset();
    expect(starter.prereqRows[0]?.sub).toBe("Rust 1.95.0 installed, needs 1.99 or newer");
  });

  it("explains a rustup without a default toolchain", async () => {
    const { starter } = await setup([rustup(null)]);
    expect(starter.ready).toBe(false);
    expect(starter.prereqRows[0]?.sub).toBe(
      "rustup has no default toolchain: run `rustup default stable`",
    );
  });

  it("is ready with Rust 1.100.1", async () => {
    const { starter } = await setup([rustup("1.100.1")]);
    expect(starter.ready).toBe(true);
    expect(starter.prereqRows[0]?.ok).toBe(true);
  });
});
