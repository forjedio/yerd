import { afterEach, describe, expect, it } from "vitest";

import {
  address,
  backupExtension,
  bucketNameHint,
  bucketNameError,
  bucketsFooter,
  formatBytes,
  isS3,
  isValidBucketName,
  objectsLabel,
  s3PurgeLabel,
  s3Env,
  s3UninstallCopy,
  blocksDowngrade,
  canStart,
  canStop,
  changeVersionNote,
  clickhouseEnv,
  compareServiceVersions,
  addableVersions,
  connectKind,
  currentVersion,
  databasesFooter,
  defaultConnectDb,
  detailsCell,
  envText,
  fileName,
  groupDatabases,
  hasVersion,
  headerStatus,
  isInstalled,
  isProtectedDatabase,
  isValidDbName,
  logLineTone,
  meilisearchEnv,
  mongodbEnv,
  purgeCopy,
  redisEnv,
  reverbEnv,
  reverbPublic,
  serviceGroup,
  serviceSections,
  siteDomain,
  sqlEnv,
  statusLine,
  supportsSqlImport,
  testCopyBase,
  uninstallVersion,
  versionChoices,
  versionLabel,
} from "./services";
import { setLocale } from "@/i18n";
import type { AddableServiceType, ServiceStatus, SiteEntry, StatusReport } from "@/ipc/types";

function svc(overrides: Partial<ServiceStatus> = {}): ServiceStatus {
  return {
    service: "mysql",
    display_name: "MySQL",
    installed_versions: ["9.7.1"],
    selected_version: "9.7.1",
    state: "running",
    pid: 42,
    listen: "127.0.0.1:3308",
    port: 3308,
    enabled: true,
    supports_databases: true,
    ...overrides,
  };
}

const postgres = svc({ service: "postgres", display_name: "PostgreSQL", port: 5432 });
const mariadb = svc({ service: "mariadb", display_name: "MariaDB", installed_versions: [], selected_version: null });
const redis = svc({ service: "redis", display_name: "Redis (Valkey)", supports_databases: false, port: 6379 });
const meili = svc({ service: "meilisearch", display_name: "Meilisearch", supports_databases: false });
const reverb = svc({
  service: "reverb:blog",
  type_id: "reverb",
  display_name: "Reverb",
  installed_versions: [],
  selected_version: null,
  supports_databases: false,
  site: "blog",
  port: 8081,
});
const mongo = svc({
  service: "mongodb",
  type_id: "mongodb",
  display_name: "MongoDB",
  installed_versions: ["8.0.38"],
  selected_version: "8.0.38",
  supports_databases: false,
  port: 27017,
});
const clickhouse = svc({
  service: "clickhouse",
  type_id: "clickhouse",
  display_name: "ClickHouse",
  port: 8123,
  secondary_port: 9000,
});
const unknown = svc({ service: "s3", display_name: "S3", supports_databases: false });
const s3 = svc({
  service: "versitygw",
  type_id: "versitygw",
  display_name: "S3 (versitygw)",
  installed_versions: ["1.7.0"],
  selected_version: "1.7.0",
  supports_databases: false,
  port: 7070,
});

function report(overrides: Partial<StatusReport> = {}): StatusReport {
  return {
    tld: "test",
    http: { bound: 80 },
    https: { bound: 443 },
    port_redirect: false,
    ...overrides,
  } as unknown as StatusReport;
}

function site(overrides: Partial<SiteEntry> = {}): SiteEntry {
  return { name: "blog", document_root: "/srv/blog", php: "8.4", secure: false, kind: "linked", ...overrides };
}

describe("service predicates", () => {
  it.each([
    ["installed engine", svc(), true, false, true],
    ["uninstalled engine", mariadb, false, false, true],
    ["per-site instance", reverb, true, false, true],
    ["stopped engine", svc({ state: "stopped" }), true, true, false],
    ["failed engine", svc({ state: "failed" }), true, true, true],
  ])("%s", (_, s, installed, startable, stoppable) => {
    expect(isInstalled(s)).toBe(installed);
    expect(canStart(s)).toBe(startable);
    expect(canStop(s)).toBe(stoppable);
  });

  it("labels versions and knows which rows carry one", () => {
    expect(versionLabel(svc({ selected_version: null, installed_versions: ["1", "2"] }))).toBe("2");
    expect(versionLabel(mariadb)).toBe("-");
    expect(hasVersion(svc())).toBe(true);
    expect(hasVersion(reverb)).toBe(false);
    expect(hasVersion(mariadb)).toBe(false);
  });
});

describe("serviceSections", () => {
  it("groups installed services in display order and keeps daemon order within a group", () => {
    const sections = serviceSections([reverb, redis, svc(), mariadb, postgres, meili, unknown]);
    expect(sections.map((s) => [s.group, s.label, s.items.map((i) => i.service)])).toEqual([
      ["databases", "Databases", ["mysql", "postgres"]],
      ["cache", "Cache & search", ["redis", "meilisearch", "s3"]],
      ["site", "Per-site", ["reverb:blog"]],
    ]);
  });

  it("lists S3 under Storage between cache and per-site", () => {
    const sections = serviceSections([reverb, s3, redis, svc()]);
    expect(sections.map((s) => [s.group, s.label, s.items.map((i) => i.service)])).toEqual([
      ["databases", "Databases", ["mysql"]],
      ["cache", "Cache & search", ["redis"]],
      ["storage", "Storage", ["versitygw"]],
      ["site", "Per-site", ["reverb:blog"]],
    ]);
  });

  it("recognises S3 by its type id", () => {
    expect(isS3(s3)).toBe(true);
    expect(isS3(svc({ service: "versitygw", type_id: undefined }))).toBe(true);
    expect(isS3(unknown)).toBe(false);
  });

  it.each([
    [mongo, "databases"],
    [svc({ service: "mongodb", type_id: undefined, supports_databases: false }), "databases"],
    [redis, "cache"],
    [svc(), "databases"],
    [clickhouse, "databases"],
    [svc({ service: "elasticsearch", type_id: "elasticsearch", supports_databases: false }), "cache"],
  ])("serviceGroup %#", (s, expected) => {
    expect(serviceGroup(s)).toBe(expected);
  });

  it("lists MongoDB under Databases", () => {
    const sections = serviceSections([redis, mongo, svc()]);
    expect(sections.map((s) => [s.group, s.items.map((i) => i.service)])).toEqual([
      ["databases", ["mongodb", "mysql"]],
      ["cache", ["redis"]],
    ]);
  });

  it("omits empty groups", () => {
    expect(serviceSections([redis]).map((s) => s.group)).toEqual(["cache"]);
    expect(serviceSections([mariadb])).toEqual([]);
  });
});

describe("status copy", () => {
  it.each([
    [svc(), 16, "running · :3308 · 16 databases"],
    [svc(), 1, "running · :3308 · 1 database"],
    [svc(), null, "running · :3308"],
    [svc({ state: "stopped" }), 16, "stopped · :3308"],
    [svc({ state: "failed" }), null, "failed · :3308"],
    [reverb, null, "running · :8081"],
    [s3, 6, "running · :7070 · 6 buckets"],
    [s3, 1, "running · :7070 · 1 bucket"],
    [s3, null, "running · :7070"],
    [svc({ ...s3, state: "stopped" }), 6, "stopped · :7070"],
  ])("statusLine %#", (s, count, expected) => {
    expect(statusLine(s, count)).toBe(expected);
  });

  describe("in French", () => {
    afterEach(() => setLocale("en"));

    it("renders the state word and counts with French plurals", () => {
      setLocale("fr");
      expect(statusLine(svc(), 0)).toBe("actif · :3308 · 0 base de données");
      expect(statusLine(svc(), 2)).toBe("actif · :3308 · 2 bases de données");
      expect(statusLine(svc({ state: "stopped" }), 2)).toBe("arrêté · :3308");
    });
  });

  it.each([
    [svc({ pid: 56020 }), "Running · PID 56020"],
    [svc({ pid: null }), "Running"],
    [svc({ state: "stopped" }), "Stopped"],
    [svc({ state: "failed" }), "Failed"],
  ])("headerStatus %#", (s, expected) => {
    expect(headerStatus(s)).toBe(expected);
  });

  it.each([
    [svc(), 16, "16 databases"],
    [svc(), 1, "1 database"],
    [svc(), null, "—"],
    [svc({ state: "stopped" }), 4, "—"],
    [reverb, null, "WebSockets"],
    [meili, null, "—"],
    [s3, 6, "6 buckets"],
    [s3, null, "—"],
    [svc({ ...s3, state: "stopped" }), 6, "—"],
  ])("detailsCell %#", (s, count, expected) => {
    expect(detailsCell(s, count)).toBe(expected);
  });

  it("builds the site domain and the address", () => {
    expect(siteDomain(reverb, "test")).toBe("blog.test");
    expect(siteDomain(svc(), "test")).toBe("");
    expect(siteDomain(reverb, "test", [site({ primary_domain: "corp.test" })])).toBe("corp.test");
    expect(siteDomain(reverb, "test", [site({ name: "other", primary_domain: "corp.test" })])).toBe("blog.test");
    expect(address(postgres)).toBe("127.0.0.1:5432");
  });
});

describe("test copies", () => {
  it.each([
    ["a_test_1", "a"],
    ["a_test", null],
    ["a_test_x", null],
    ["a_test_test_3", "a_test"],
    ["plain", null],
  ])("testCopyBase(%j) is %j", (name, expected) => {
    expect(testCopyBase(name)).toBe(expected);
  });

  const names = ["app", "app_test_1", "app_test_2", "app_test", "app_test_test_1", "orphan_test_4", "zeta"];

  it("folds copies into an existing base when hiding", () => {
    const { rows, counts } = groupDatabases(names, { hideCopies: true, filter: "" });
    expect(rows).toEqual([
      { name: "app", copies: 2 },
      { name: "app_test", copies: 1 },
      { name: "orphan_test_4", copies: 0 },
      { name: "zeta", copies: 0 },
    ]);
    expect(counts).toEqual({ shown: 4, total: 4, hiddenCopies: 3 });
  });

  it("lists everything when not hiding", () => {
    const { rows, counts } = groupDatabases(names, { hideCopies: false, filter: "" });
    expect(rows.map((r) => r.name)).toEqual(names);
    expect(rows.every((r) => r.copies === 0)).toBe(true);
    expect(counts).toEqual({ shown: 7, total: 7, hiddenCopies: 0 });
  });

  it("filters after grouping", () => {
    const { rows, counts } = groupDatabases(names, { hideCopies: true, filter: " APP " });
    expect(rows.map((r) => r.name)).toEqual(["app", "app_test"]);
    expect(counts).toEqual({ shown: 2, total: 4, hiddenCopies: 3 });
  });

  it.each([
    [{ shown: 12, total: 22, hiddenCopies: 214 }, true, "Showing 12 of 22 · 214 test copies hidden"],
    [{ shown: 1, total: 1, hiddenCopies: 1 }, true, "Showing 1 of 1 · 1 test copy hidden"],
    [{ shown: 3, total: 3, hiddenCopies: 0 }, true, "Showing 3 of 3"],
    [{ shown: 3, total: 3, hiddenCopies: 0 }, false, "Showing 3 of 3"],
  ])("databasesFooter %#", (counts, hide, expected) => {
    expect(databasesFooter(counts, hide)).toBe(expected);
  });

  it("starts Connect on the first database that is not a copy", () => {
    expect(defaultConnectDb(["app_test_1", "app", "b"])).toBe("app");
    expect(defaultConnectDb(["only_test_1"])).toBe("only_test_1");
    expect(defaultConnectDb([])).toBe("");
  });
});

describe(".env snippets", () => {
  it.each([
    ["mysql", 3306, "app", "DB_CONNECTION=mysql\nDB_HOST=127.0.0.1\nDB_PORT=3306\nDB_DATABASE=app\nDB_USERNAME=root\nDB_PASSWORD="],
    ["mariadb", 3307, "", "DB_CONNECTION=mariadb\nDB_HOST=127.0.0.1\nDB_PORT=3307\nDB_DATABASE=your_database\nDB_USERNAME=root\nDB_PASSWORD="],
    ["postgres", 5432, "main", "DB_CONNECTION=pgsql\nDB_HOST=127.0.0.1\nDB_PORT=5432\nDB_DATABASE=main\nDB_USERNAME=postgres\nDB_PASSWORD="],
    ["postgres", 5432, "  ", "DB_CONNECTION=pgsql\nDB_HOST=127.0.0.1\nDB_PORT=5432\nDB_DATABASE=your_database\nDB_USERNAME=postgres\nDB_PASSWORD="],
  ])("sqlEnv(%s)", (type, port, db, expected) => {
    const env = sqlEnv(type, port, db);
    expect(envText(env)).toBe(expected);
    expect(env.filter((l) => l.strong).map((l) => l.text)).toEqual([env[3]!.text]);
  });

  it("matches the Redis block", () => {
    expect(envText(redisEnv(6379))).toBe(
      "REDIS_CLIENT=phpredis\nREDIS_HOST=127.0.0.1\nREDIS_PASSWORD=null\nREDIS_PORT=6379\n\nCACHE_STORE=redis\nSESSION_DRIVER=redis\nQUEUE_CONNECTION=redis",
    );
  });

  it.each([
    ["blog", "SCOUT_DRIVER=meilisearch\nSCOUT_PREFIX=blog_\nMEILISEARCH_HOST=http://127.0.0.1:7700\nMEILISEARCH_KEY="],
    ["", "SCOUT_DRIVER=meilisearch\nSCOUT_PREFIX=your_app_\nMEILISEARCH_HOST=http://127.0.0.1:7700\nMEILISEARCH_KEY="],
  ])("meilisearchEnv(%j)", (prefix, expected) => {
    expect(envText(meilisearchEnv(7700, prefix))).toBe(expected);
  });

  it("matches the MongoDB block with the database as the line to edit", () => {
    const env = mongodbEnv(27018);
    expect(envText(env)).toBe(
      "DB_CONNECTION=mongodb\nMONGODB_URI=mongodb://127.0.0.1:27018\nMONGODB_DATABASE=your_database",
    );
    expect(env.filter((l) => l.strong).map((l) => l.text)).toEqual(["MONGODB_DATABASE=your_database"]);
  });

  it.each([
    ["", "default"],
    ["events", "events"],
  ])("clickhouseEnv(%j)", (database, expected) => {
    const env = clickhouseEnv(8123, database);
    expect(envText(env)).toBe(
      `CLICKHOUSE_HOST=127.0.0.1\nCLICKHOUSE_PORT=8123\nCLICKHOUSE_USERNAME=default\nCLICKHOUSE_PASSWORD=\nCLICKHOUSE_DATABASE=${expected}`,
    );
    expect(env.filter((l) => l.strong).map((l) => l.text)).toEqual([`CLICKHOUSE_DATABASE=${expected}`]);
  });

  function reverbText(host: string, port: number, scheme: string): string {
    return [
      "# Reverb server - Yerd supervises this on localhost",
      "REVERB_APP_ID=my-app-id",
      "REVERB_APP_KEY=my-app-key",
      "REVERB_APP_SECRET=my-app-secret",
      "REVERB_HOST=127.0.0.1",
      "REVERB_PORT=8081",
      "REVERB_SCHEME=http",
      "",
      `# Laravel Echo (browser) - reaches Reverb over ${host} via Yerd's /app proxy`,
      'VITE_REVERB_APP_KEY="${REVERB_APP_KEY}"',
      `VITE_REVERB_HOST=${host}`,
      `VITE_REVERB_PORT=${port}`,
      `VITE_REVERB_SCHEME=${scheme}`,
    ].join("\n");
  }

  it.each([
    ["secure", site({ secure: true }), report(), reverbText("blog.test", 443, "https")],
    ["plain", site(), report(), reverbText("blog.test", 80, "http")],
    ["redirected", site({ secure: true }), report({ https: { bound: 8443 }, port_redirect: true } as Partial<StatusReport>), reverbText("blog.test", 443, "https")],
    ["bound 8443", site({ secure: true }), report({ https: { bound: 8443 } } as Partial<StatusReport>), reverbText("blog.test", 8443, "https")],
    ["primary domain", site({ primary_domain: "www.blog.test" }), report(), reverbText("www.blog.test", 80, "http")],
    ["unknown site", null, null, reverbText("blog.test", 80, "http")],
  ])("reverbEnv %s", (_, s, r, expected) => {
    const env = reverbEnv(8081, reverbPublic(s, "blog", r));
    expect(envText(env)).toBe(expected);
    expect([...env.server, ...env.browser].filter((l) => l.strong).map((l) => l.text.split("=")[0])).toEqual([
      "REVERB_PORT",
      "VITE_REVERB_HOST",
    ]);
  });
});

describe("connectKind", () => {
  it.each([
    [svc(), "sql"],
    [postgres, "sql"],
    [redis, "redis"],
    [meili, "meilisearch"],
    [mongo, "mongodb"],
    [clickhouse, "clickhouse"],
    [s3, "s3"],
    [reverb, "site"],
    [unknown, "none"],
  ])("%# is %s", (s, expected) => {
    expect(connectKind(s)).toBe(expected);
  });
});

describe("ClickHouse database rules", () => {
  it.each([
    [clickhouse, false, ".zip"],
    [svc(), true, ".sql"],
    [postgres, true, ".sql"],
  ])("supportsSqlImport and backupExtension %#", (s, importable, ext) => {
    expect(supportsSqlImport(s)).toBe(importable);
    expect(backupExtension(s)).toBe(ext);
  });

  it.each([
    [clickhouse, "default", true],
    [clickhouse, "app", false],
    [svc(), "default", false],
  ])("isProtectedDatabase %#", (s, name, expected) => {
    expect(isProtectedDatabase(s, name)).toBe(expected);
  });
});

describe("misc helpers", () => {
  it.each([
    ["/tmp/dump.sql", "dump.sql"],
    ["C:\\Users\\me\\dump.sql", "dump.sql"],
    ["dump.sql", "dump.sql"],
  ])("fileName(%j)", (path, expected) => {
    expect(fileName(path)).toBe(expected);
  });

  it.each([
    ['2024-01-01 ERROR:  database "x" does not exist', "error"],
    ["FATAL:  connection to client lost", "error"],
    ["2024-01-01T00:00:00Z 0 [ERROR] [MY-010] bad", "error"],
    ["LOG:  checkpoint starting: time", "plain"],
    ['[09-Dec-2026 10:00:00] WARNING: [pool yerd] child 42 said into stderr: "PHP Fatal error:  Allowed memory size"', "error"],
    ['WARNING: [pool yerd] child 42 said into stderr: "PHP Parse error:  syntax error"', "error"],
    ['WARNING: [pool yerd] child 42 said into stderr: "PHP Warning:  Undefined variable"', "plain"],
  ])("logLineTone(%j)", (line, expected) => {
    expect(logLineTone(line)).toBe(expected);
  });

  it.each([
    [236, "PostgreSQL stops and its binaries are removed. Your 236 databases stay on disk, so reinstalling picks them back up."],
    [1, "PostgreSQL stops and its binaries are removed. Your 1 database stays on disk, so reinstalling picks it back up."],
    [null, "PostgreSQL stops and its binaries are removed. Your stored data stays on disk, so reinstalling picks it back up."],
  ])("purgeCopy(%j)", (count, expected) => {
    expect(purgeCopy("PostgreSQL", count)).toBe(expected);
  });

  it.each([
    [236, "PostgreSQL stops, its binaries are removed and 236 databases are deleted."],
    [1, "PostgreSQL stops, its binaries are removed and 1 database is deleted."],
    [null, "PostgreSQL stops, its binaries are removed and its stored data is deleted."],
  ])("purgeCopy(%j, purge)", (count, expected) => {
    expect(purgeCopy("PostgreSQL", count, true)).toBe(expected);
  });

  it.each([
    ["my_app", true],
    ["_x", true],
    ["1abc", false],
    ["a-b", false],
    ["a".repeat(63), true],
    ["a".repeat(64), false],
    ["", false],
  ])("isValidDbName(%j)", (name, expected) => {
    expect(isValidDbName(name)).toBe(expected);
  });
});

describe("version changes", () => {
  it.each([
    ["9.10.0", "9.9.1", 1],
    ["8.4.0", "9.7.1", -1],
    ["17", "17.0", 0],
    ["18.4", "18.4", 0],
    ["18.7", "18.7-full", -1],
    ["18.7-full", "18.7", 1],
    ["18.7-full", "19.0", -1],
    ["17.12-full", "18.4", -1],
  ])("compareServiceVersions(%j, %j) sign", (a, b, sign) => {
    expect(Math.sign(compareServiceVersions(a, b))).toBe(sign);
  });

  it.each([
    [svc({ installed_versions: ["8.4.0", "9.7.1"], selected_version: "8.4.0" }), "8.4.0"],
    [svc({ installed_versions: ["9.10.0", "9.9.1"], selected_version: null }), "9.10.0"],
    [svc({ installed_versions: [], selected_version: null }), null],
    [svc({ installed_versions: ["18.4", "18.4-full"], selected_version: null }), "18.4"],
    [svc({ installed_versions: ["18.4-full", "18.4"], selected_version: null }), "18.4"],
  ])("currentVersion %#", (s, expected) => {
    expect(currentVersion(s)).toBe(expected);
  });

  it.each([
    ["redis", ["8.4.0", "9.7.1", "9.8.0"], ["9.7.1"], "9.7.1", "9.8.0", ["8.4.0", "9.8.0"], false],
    ["mysql", ["8.4.0", "9.7.1", "9.8.0"], ["9.7.1"], "9.7.1", "9.8.0", ["9.8.0"], true],
    ["mysql", ["8.0.40", "8.4.9", "9.7.1"], ["9.7.1"], "9.7.1", "", [], true],
    ["mysql", ["9.10.0", "9.9.0", "9.8.0"], ["9.8.0"], "9.8.0", "9.10.0", ["9.9.0", "9.10.0"], false],
    ["meilisearch", ["1.0.0"], [], null, "1.0.0", ["1.0.0"], false],
    [
      "postgres",
      ["17.12", "17.12-full", "18.7", "18.7-full", "19.0", "19.0-full"],
      ["18.4"],
      "18.4",
      "19.0",
      ["18.7", "18.7-full", "19.0", "19.0-full"],
      true,
    ],
    [
      "postgres",
      ["17.12", "17.12-full", "18.7", "18.7-full", "19.0", "19.0-full"],
      ["18.4-full"],
      "18.4-full",
      "19.0-full",
      ["18.7", "18.7-full", "19.0", "19.0-full"],
      true,
    ],
    [
      "mongodb",
      ["7.0.48", "8.0.38", "8.2.12"],
      ["8.0.20"],
      "8.0.20",
      "8.2.12",
      ["7.0.48", "8.0.38", "8.2.12"],
      false,
    ],
  ])("versionChoices %#", (typeId, available, installed, current, preselect, values, olderHidden) => {
    const choices = versionChoices(available, installed, current, typeId);
    expect(choices.preselect).toBe(preselect);
    expect(choices.options.map((o) => o.value)).toEqual(values);
    expect(choices.olderHidden).toBe(olderHidden);
  });

  it.each(["mongodb", "redis"])("flags downgrades for %s", (typeId) => {
    const { options } = versionChoices(["8.4.9", "9.8.0"], ["9.7.1"], "9.7.1", typeId);
    expect(options.map((o) => o.downgrade)).toEqual([true, false]);
  });

  it("keeps older MongoDB release lines as flagged downgrades", () => {
    const { options } = versionChoices(["7.0.48", "8.2.12"], ["8.0.38"], "8.0.38", "mongodb");
    expect(options.map((o) => [o.value, o.downgrade])).toEqual([
      ["7.0.48", true],
      ["8.2.12", false],
    ]);
  });

  it("doesn't treat a base build of the same version as a Postgres downgrade", () => {
    expect(changeVersionNote("postgres", "PostgreSQL", "18.4-full", "18.4").blocked).toBe(false);
  });

  function addable(fields: Partial<AddableServiceType>): AddableServiceType {
    return {
      type_id: "postgres",
      display_name: "PostgreSQL",
      multiplicity: "single",
      requires_site: false,
      requires_version: true,
      already_installed: false,
      available_versions: [],
      default_port: 5432,
      suggested_port: 5432,
      ...fields,
    };
  }

  it.each([
    [
      addable({
        available_versions: ["17.10", "17.12-full", "17.12", "18.7-full", "18.7"],
        latest_versions: ["17.12-full", "17.12", "18.7-full", "18.7"],
      }),
      ["17.12", "17.12-full", "18.7", "18.7-full"],
      "18.7",
    ],
    [
      addable({ available_versions: ["17.10", "17.12-full", "17.12"] }),
      ["17.10", "17.12", "17.12-full"],
      "17.12",
    ],
    [addable({ available_versions: [] }), [], ""],
    [undefined, [], ""],
  ])("addableVersions %#", (entry, options, preselect) => {
    expect(addableVersions(entry)).toEqual({ options, preselect });
  });

  it.each([
    ["mysql", "9.7.1", "8.4.9", true, "can't move to an older version"],
    ["mariadb", "11.8.8", "11.4.2", true, "can't move to an older version"],
    ["postgres", "18.4", "17.6", true, "can't move to an older version"],
    ["redis", "9.1.0", "8.0.0", false, "Your stored data is kept"],
    ["mysql", "9.7.1", "9.8.0", false, "Your stored data is kept"],
    ["postgres", "17.2", "17.6", false, "Your stored data is kept"],
    ["postgres", "17.6", "18.4", false, "PostgreSQL 18 starts with an empty cluster"],
    ["meilisearch", "1.10.0", "1.11.0", false, "rebuild indexes"],
    ["mongodb", "8.2.12", "8.0.38", false, "MongoDB 8.0 uses its own data directory"],
    ["mongodb", "8.0.38", "8.2.12", false, "MongoDB 8.2 uses its own data directory"],
    ["mongodb", "8.0.38", "8.0.40", false, "Your stored data is kept"],
    ["mongodb", "8.0", "8.0.40", false, "Your stored data is kept"],
    ["mongodb", "7.0.48", "8.0.38", false, "MongoDB 8.0 uses its own data directory"],
    ["mysql", "9.7.1", "", true, "can't move to an older version"],
    ["redis", "9.1.0", "", true, "Pick one to move to it"],
  ])("changeVersionNote(%j, %j -> %j)", (type, current, target, blocked, text) => {
    const note = changeVersionNote(type, type === "postgres" ? "PostgreSQL" : "Engine", current, target);
    expect(note.blocked).toBe(blocked);
    expect(note.text).toContain(text);
  });

  it("says a Postgres major change keeps the old cluster on disk", () => {
    expect(changeVersionNote("postgres", "PostgreSQL", "17.6", "18.4").text).toContain(
      "your PostgreSQL 17 databases stay on disk and come back if you switch back to a 17.x version",
    );
  });

  it("says an Elasticsearch major change keeps the other major's indices on disk", () => {
    const note = changeVersionNote("elasticsearch", "Elasticsearch", "8.19.27", "9.6.0");
    expect(note.blocked).toBe(false);
    expect(note.text).toContain(
      "Elasticsearch 9 keeps its own data directory, which is empty unless you've run 9.x before: your Elasticsearch 8 indices stay on disk and come back if you switch back to a 8.x version.",
    );
    const back = changeVersionNote("elasticsearch", "Elasticsearch", "9.6.0", "8.19.27");
    expect(back.blocked).toBe(false);
    expect(back.text).toContain("Elasticsearch 8 keeps its own data directory");
    const patch = changeVersionNote("elasticsearch", "Elasticsearch", "9.5.9", "9.6.0");
    expect(patch.blocked).toBe(false);
    expect(patch.text).toBe(changeVersionNote("redis", "Redis", "9.1.0", "9.2.0").text);
  });

  it("says a MongoDB release-line change keeps the old data on disk", () => {
    expect(changeVersionNote("mongodb", "MongoDB", "8.0.38", "8.2.12").text).toContain(
      "MongoDB 8.2 uses its own data directory, which is empty unless you've run 8.2 before: your MongoDB 8.0 data stays on disk and comes back if you switch back to 8.0.",
    );
  });

  it("says a ClickHouse release-line change keeps the old data on disk", () => {
    expect(changeVersionNote("clickhouse", "ClickHouse", "26.3.12.4", "26.8.78.4").text).toContain(
      "ClickHouse 26.8 uses its own data directory, which is empty unless you've run 26.8 before: your ClickHouse 26.3 data stays on disk and comes back if you switch back to 26.3.",
    );
    expect(changeVersionNote("clickhouse", "ClickHouse", "26.8.70.13", "26.8.78.4").text).not.toContain("26.3");
  });

  it.each([
    ["mysql", true],
    ["mariadb", true],
    ["postgres", true],
    ["mongodb", false],
    ["redis", false],
    ["meilisearch", false],
  ])("blocksDowngrade(%j)", (type, expected) => {
    expect(blocksDowngrade(type)).toBe(expected);
  });

  it.each([
    [svc({ installed_versions: ["8.4.0", "9.7.1"], selected_version: "8.4.0" }), "8.4.0"],
    [svc({ installed_versions: ["8.4.0", "9.7.1"], selected_version: "9.9.9" }), "9.7.1"],
    [svc({ installed_versions: ["9.10.0", "9.9.1"], selected_version: null }), "9.10.0"],
    [svc({ installed_versions: [], selected_version: null }), ""],
    [svc({ installed_versions: ["18.4", "18.4-full"], selected_version: null }), "18.4"],
    [svc({ installed_versions: ["18.4-full", "18.4"], selected_version: null }), "18.4"],
  ])("uninstallVersion %#", (s, expected) => {
    expect(uninstallVersion(s)).toBe(expected);
  });
});

describe("S3 helpers", () => {
  it.each([
    ["avatars", null],
    ["a.b-c", null],
    ["abc", null],
    ["a".repeat(63), null],
    ["User_Uploads", "Use lowercase letters, digits, hyphens and dots only."],
    ["my bucket", "Use lowercase letters, digits, hyphens and dots only."],
    ["ab", "Use at least 3 characters."],
    ["a".repeat(64), "Use at most 63 characters."],
    ["-abc", "Start and end with a letter or digit."],
    ["abc.", "Start and end with a letter or digit."],
    ["a..b", "Don't use two dots in a row."],
  ])("bucketNameError(%j)", (name, expected) => {
    expect(bucketNameError(name)).toBe(expected);
    expect(isValidBucketName(name)).toBe(expected === null);
  });

  it("states the naming rules in the hint", () => {
    expect(bucketNameHint()).toBe(
      "3–63 characters: lowercase letters, digits, hyphens and dots. Starts and ends with a letter or digit.",
    );
  });

  it.each([
    [0, "0 B"],
    [999, "999 B"],
    [1000, "1.0 KB"],
    [999_949, "999.9 KB"],
    [999_950, "1.0 MB"],
    [312_400_000, "312.4 MB"],
    [4_000_000_000, "4.0 GB"],
    [2_500_000_000_000, "2.5 TB"],
    [5_000_000_000_000_000, "5000.0 TB"],
  ])("formatBytes(%j)", (bytes, expected) => {
    expect(formatBytes(bytes)).toBe(expected);
  });

  it.each([
    [0, "empty"],
    [1, "1 object"],
    [12, "12 objects"],
    [1284, "1,284 objects"],
  ])("objectsLabel(%j)", (n, expected) => {
    expect(objectsLabel(n)).toBe(expected);
  });

  it("totals the footer", () => {
    expect(bucketsFooter(6, 5535, 4_000_000_000)).toBe("6 buckets · 5,535 objects · 4.0 GB");
    expect(bucketsFooter(1, 1, 10)).toBe("1 bucket · 1 object · 10 B");
  });

  it("builds the masked .env block", () => {
    const env = s3Env("http://127.0.0.1:7070", "yerd_7Kq2XH9PmA", null, "codestash-uploads");
    expect(envText(env)).toBe(
      [
        "FILESYSTEM_DISK=s3",
        "AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA",
        "AWS_SECRET_ACCESS_KEY=••••••••••••••••",
        "AWS_DEFAULT_REGION=us-east-1",
        "AWS_BUCKET=codestash-uploads",
        "AWS_ENDPOINT=http://127.0.0.1:7070",
        "AWS_USE_PATH_STYLE_ENDPOINT=true",
      ].join("\n"),
    );
    expect(env.filter((l) => l.strong).map((l) => l.text)).toEqual(["AWS_BUCKET=codestash-uploads"]);
  });

  it("puts the real secret in and falls back to a bucket placeholder", () => {
    const text = envText(s3Env("http://127.0.0.1:7071", "yerd_x", "s3cr3t", "  "));
    expect(text).toContain("AWS_SECRET_ACCESS_KEY=s3cr3t");
    expect(text).toContain("AWS_BUCKET=your_bucket");
    expect(text).toContain("AWS_ENDPOINT=http://127.0.0.1:7071");
  });

  it.each([
    [6, false, "The gateway stops and its binary is removed. Your 6 buckets stay on disk as plain folders, so reinstalling picks them back up."],
    [1, false, "The gateway stops and its binary is removed. Your 1 bucket stays on disk as a plain folder, so reinstalling picks it back up."],
    [null, false, "The gateway stops and its binary is removed. Your buckets stay on disk as plain folders, so reinstalling picks them back up."],
    [6, true, "The gateway stops, its binary is removed, and your 6 buckets and access keys are deleted. Reinstalling generates new keys."],
    [null, true, "The gateway stops, its binary is removed, and your buckets and access keys are deleted. Reinstalling generates new keys."],
  ])("s3UninstallCopy(%j, %j)", (count, purge, expected) => {
    expect(s3UninstallCopy(count, purge)).toBe(expected);
  });

  it("labels the purge checkbox", () => {
    expect(s3PurgeLabel()).toBe("Also delete the stored buckets");
  });
});
