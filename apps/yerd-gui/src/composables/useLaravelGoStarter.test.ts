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

import { goMeetsMinimum, laravelCliAtLeast050, useLaravelGoStarter } from "./useLaravelGoStarter";
import { useToolPrereqs } from "./useToolPrereqs";
import type { LaravelRustDatabase, ToolStatus } from "@/ipc/types";

function go(overrides: Partial<ToolStatus> = {}): ToolStatus {
  return {
    id: "go",
    display_name: "Go",
    installed: true,
    version: "1.27.4",
    binaries: ["go", "gofmt"],
    external: false,
    ...overrides,
  };
}

function cli(version: string | null): ToolStatus {
  return {
    id: "laravel-cli",
    display_name: "Laravel CLI",
    installed: version !== null,
    version,
    binaries: [],
    external: false,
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
      useLaravelGoStarter(basics, {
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

function row(starter: { prereqRows: { id: string }[] }, id: string) {
  return starter.prereqRows.find((r) => r.id === id) as
    | { sub: string; ok: boolean; okLabel?: string; actionLabel?: string; busyLabel?: string; install: () => Promise<boolean> }
    | undefined;
}

beforeEach(() => {
  vi.clearAllMocks();
});

afterEach(() => {
  scopes.splice(0).forEach((s) => s.stop());
});

describe("goMeetsMinimum", () => {
  it.each([
    ["1.27.0", true],
    ["1.27.4", true],
    ["1.28", true],
    ["1.26.1", false],
    ["1.27rc1", false],
    ["garbage", false],
    [null, false],
  ])("%s -> %s", (version, want) => {
    expect(goMeetsMinimum(version)).toBe(want);
  });
});

describe("laravelCliAtLeast050", () => {
  it.each([
    ["0.4.2", false],
    ["0.5.0", true],
    ["0.10.0", true],
    ["1.0.0", true],
    ["garbage", false],
    [null, false],
  ])("%s -> %s", (version, want) => {
    expect(laravelCliAtLeast050(version)).toBe(want);
  });
});

describe("useLaravelGoStarter Go row", () => {
  it("offers Install Go when Go is missing", async () => {
    const { starter } = await setup([]);
    expect(starter.ready).toBe(false);
    const goRow = row(starter, "go");
    expect(goRow?.sub).toBe("Go 1.27+");
    expect(goRow?.actionLabel).toBe("Install Go");
    expect(goRow?.busyLabel).toBeUndefined();
  });

  it("offers Install Go for an external Go that is too old", async () => {
    const { starter } = await setup([
      go({
        installed: false,
        version: null,
        external: false,
        external_path: "/usr/local/go/bin/go",
        external_version: "1.26.1",
      }),
    ]);
    expect(starter.ready).toBe(false);
    const goRow = row(starter, "go");
    expect(goRow?.sub).toBe("Go 1.26.1 installed, needs 1.27 or newer");
    expect(goRow?.actionLabel).toBe("Install Go");
  });

  it("offers Update Go for Yerd's Go when it is too old", async () => {
    const { starter } = await setup([go({ version: "1.26.1" })]);
    expect(starter.ready).toBe(false);
    const goRow = row(starter, "go");
    expect(goRow?.sub).toBe("Go 1.26.1 installed, needs 1.27 or newer");
    expect(goRow?.actionLabel).toBe("Update Go");
    expect(goRow?.busyLabel).toBe("Updating");
  });

  it("is ready with a usable Go, managed or external", async () => {
    expect((await setup([go()])).starter.ready).toBe(true);
    expect(row((await setup([go()])).starter, "go")?.sub).toBe("Go 1.27+");
    const external = await setup([
      go({ installed: false, version: null, external: true, external_path: "/usr/local/go/bin/go" }),
    ]);
    expect(external.starter.ready).toBe(true);
  });

  it("installs Go when not ready and does nothing when ready", async () => {
    installToolStreamed.mockResolvedValue("job-1");
    pollJobToEnd.mockResolvedValue({ state: "succeeded" });
    const missing = await setup([]);
    listTools.mockResolvedValue([go()]);
    await missing.starter.installAll();
    expect(installToolStreamed).toHaveBeenCalledWith("go");
    expect(missing.starter.ready).toBe(true);

    vi.clearAllMocks();
    const ready = await setup([go()]);
    await ready.starter.installAll();
    expect(installToolStreamed).not.toHaveBeenCalled();
  });
});

describe("useLaravelGoStarter Laravel CLI row", () => {
  it("is fine when missing: the job downloads it on first use", async () => {
    const { starter } = await setup([go()]);
    const cliRow = row(starter, "laravel-cli");
    expect(cliRow?.ok).toBe(true);
    expect(cliRow?.sub).toBe("Laravel CLI 0.5+ · downloaded on first use");
    expect(cliRow?.okLabel).toBe("Ready");
    expect(starter.note).toContain("downloads the Laravel CLI on first use");
    expect(starter.ready).toBe(true);
  });

  it("is fine at 0.5.0", async () => {
    const { starter } = await setup([go(), cli("0.5.0")]);
    const cliRow = row(starter, "laravel-cli");
    expect(cliRow?.ok).toBe(true);
    expect(cliRow?.sub).toBe("Laravel CLI 0.5.0");
    expect(cliRow?.okLabel).toBeUndefined();
    expect(starter.note).not.toContain("Laravel CLI");
  });

  it("asks for an update at 0.4.2 and installAll updates it", async () => {
    const { starter } = await setup([go(), cli("0.4.2")]);
    expect(starter.ready).toBe(false);
    const cliRow = row(starter, "laravel-cli");
    expect(cliRow?.ok).toBe(false);
    expect(cliRow?.sub).toBe("Laravel CLI 0.4.2 installed, needs 0.5.0 or newer");
    expect(cliRow?.actionLabel).toBe("Update Laravel CLI");
    expect(cliRow?.busyLabel).toBe("Updating");
    installToolStreamed.mockResolvedValue("job-1");
    pollJobToEnd.mockResolvedValue({ state: "succeeded" });
    listTools.mockResolvedValue([go(), cli("0.5.0")]);
    await starter.installAll();
    expect(installToolStreamed).toHaveBeenCalledWith("laravel-cli");
    expect(installToolStreamed).not.toHaveBeenCalledWith("go");
    expect(starter.ready).toBe(true);
  });
});

describe("useLaravelGoStarter options", () => {
  it("defaults to SQLite and builds a spec per database", async () => {
    const { starter } = await setup([go()]);
    expect(starter.form.database).toBe("sqlite");
    for (const database of ["sqlite", "postgres", "mysql"] as LaravelRustDatabase[]) {
      starter.form.database = database;
      expect(starter.buildSpec()).toEqual({
        name: "blog",
        parent_dir: "/srv",
        php: "8.4",
        secure: true,
        framework: { framework: "laravel_go", options: { database } },
      });
    }
    starter.reset();
    expect(starter.form.database).toBe("sqlite");
  });

  it("runs go mod tidy for every database but PostgreSQL", async () => {
    const { starter } = await setup([go()]);
    expect(starter.commands).toEqual(["laravel new blog --go", "go mod tidy", "laravel migrate"]);
    starter.form.database = "mysql";
    expect(starter.commands).toContain("go mod tidy");
    starter.form.database = "postgres";
    expect(starter.commands).toEqual(["laravel new blog --go", "laravel migrate"]);
  });

  it("hides PHP, summarises the database and lists its phases", async () => {
    const { starter } = await setup([go()]);
    expect(starter.usesPhp).toBe(false);
    expect(starter.phases).not.toContain("Provisioning database");
    starter.form.database = "postgres";
    expect(starter.phases).toContain("Provisioning database");
    expect(starter.doneSummary).toBe("Laravel Go · PostgreSQL");
    expect(starter.prereqSummary).toBe("Creating a Laravel Go site needs Go 1.27 or newer.");
  });

  it("requires a name starting with a letter", async () => {
    expect((await setup([go()], "3d")).starter.optionsValid).toBe(false);
    expect((await setup([go()], "my_app")).starter.optionsValid).toBe(false);
    expect((await setup([go()], "Blog-2")).starter.optionsValid).toBe(true);
  });
});
