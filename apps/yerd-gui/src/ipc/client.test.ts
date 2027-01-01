import { beforeEach, describe, expect, it, vi } from "vitest";

// Mock the Tauri invoke surface before importing the client.
const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));
const homeDirMock = vi.fn();
vi.mock("@tauri-apps/api/path", () => ({
  homeDir: (...args: unknown[]) => homeDirMock(...args),
}));

import {
  addDomain,
  addRouteRule,
  addSiteProcess,
  bucketStats,
  createBucket,
  createDbSnapshot,
  deleteDbSnapshot,
  importDatabase,
  listDbSnapshots,
  restoreDbSnapshot,
  setDbSnapshotKeep,
  listWorktrees,
  setWorktreeLocation,
  worktreeAdd,
  worktreeRemove,
  worktreeSetDatabase,
  worktreeSetup,
  worktreeWait,
  dropBucket,
  listBuckets,
  s3Credentials,
  applyProjectConfig,
  applyMigration,
  migrationCandidates,
  migrationPlan,
  migrationPreview,
  getSiteProcessDefaults,
  laravelRustStatus,
  setLaravelRustServer,
  laravelGoStatus,
  setLaravelGoServer,
  listSiteProcesses,
  removeSiteProcess,
  setSiteProcessDefaults,
  setSiteProcessSettings,
  phpLogs,
  runTinker,
  siteProcessLogs,
  startSiteProcesses,
  stopSiteProcesses,
  restartSiteProcess,
  updateSiteProcess,
  exportProjectConfig,
  projectConfigDraft,
  suggestSiteName,
  availableNode,
  clearMails,
  clearNodeVersion,
  contributors,
  deleteMails,
  getMail,
  homeDirectory,
  clearInsights,
  dismissInsightsIssue,
  getInsightsRequest,
  insightsOverview,
  insightsStatus,
  IpcError,
  listInsightsRequests,
  setInsightsEnabled,
  setInsightsThresholds,
  installNodeStreamed,
  installNodeWithProgress,
  listMails,
  listNode,
  listPhp,
  listResponseHeaders,
  listRoutes,
  listSites,
  nodeSite,
  nodeSites,
  releaseNotes,
  removeDomain,
  removeResponseHeader,
  removeRouteRule,
  resetDomains,
  setFrontController,
  setMailEnabled,
  setMailPort,
  setNodeVersion,
  setPhpDirectives,
  setPhpPoolSettings,
  setPhpVersionSettings,
  setPrimaryDomain,
  setResponseHeader,
  setSiteFavourite,
  setSymlinkProtection,
  setMcpEnabled,
  openAdminer,
  setWebToolDomain,
  setLanEnabled,
  listLanSites,
  openSiteOnLan,
  closeSiteOnLan,
  mintRemoteSetupCode,
  qrSvg,
  setXdebug,
  getNetworkSettings,
  setNetworkSettings,
  testNetwork,
  status,
  uninstallNode,
  unlink,
  updatePhp,
} from "./client";
import type { Site, StatusReport } from "./types";

beforeEach(() => invokeMock.mockReset());

const sampleSite: Site = {
  name: "blog",
  document_root: "/srv/blog",
  php: "8.5",
  secure: true,
  kind: "linked",
};

describe("client → command mapping", () => {
  it("listSites unwraps the sites array", async () => {
    invokeMock.mockResolvedValue({ type: "sites", sites: [sampleSite] });
    await expect(listSites()).resolves.toEqual([sampleSite]);
    expect(invokeMock).toHaveBeenCalledWith("list_sites", undefined);
  });

  it("status returns the inner report", async () => {
    const report = { daemon_pid: 7, tld: "test" } as unknown as StatusReport;
    invokeMock.mockResolvedValue({ type: "status", report });
    await expect(status()).resolves.toBe(report);
  });

  it("listPhp passes through installed/default/updates", async () => {
    invokeMock.mockResolvedValue({
      type: "php_versions",
      installed: ["8.4", "8.5"],
      default: "8.5",
      updates: [{ version: "8.5", installed: "8.5.6", latest: "8.5.7" }],
    });
    const r = await listPhp();
    expect(r.installed).toEqual(["8.4", "8.5"]);
    expect(r.updates?.[0].latest).toBe("8.5.7");
  });

  it("updatePhp(null) sends a null version (update-all)", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await updatePhp(null);
    expect(invokeMock).toHaveBeenCalledWith("update_php", { version: null });
  });

  it("listMails unwraps the mails array", async () => {
    invokeMock.mockResolvedValue({
      type: "mails",
      mails: [
        {
          id: "000001",
          from: "a@b.c",
          to: ["d@e.f"],
          subject: "Hi",
          date_epoch: 1700000000,
          site: "blog",
        },
      ],
    });
    const r = await listMails();
    expect(r).toHaveLength(1);
    expect(r[0].subject).toBe("Hi");
    expect(r[0].site).toBe("blog");
    expect(invokeMock).toHaveBeenCalledWith("list_mails", undefined);
  });

  it("getMail returns the inner detail", async () => {
    const mail = {
      id: "000001",
      from: "a@b.c",
      to: ["d@e.f"],
      subject: "Hi",
      date_epoch: 0,
      headers: [],
      html_body: "<p>Hi</p>",
      text_body: null,
    };
    invokeMock.mockResolvedValue({ type: "mail", mail });
    await expect(getMail("000001")).resolves.toEqual(mail);
    expect(invokeMock).toHaveBeenCalledWith("get_mail", { id: "000001" });
  });

  it("setMailPort sends the port; clearMails takes no args", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setMailPort(2525);
    expect(invokeMock).toHaveBeenCalledWith("set_mail_port", { port: 2525 });
    invokeMock.mockResolvedValue({ type: "ok" });
    await clearMails();
    expect(invokeMock).toHaveBeenCalledWith("clear_mails", undefined);
  });

  it("deleteMails sends the id list; setMailEnabled sends the flag", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await deleteMails(["000001", "000002"]);
    expect(invokeMock).toHaveBeenCalledWith("delete_mails", {
      ids: ["000001", "000002"],
    });
    invokeMock.mockResolvedValue({ type: "ok" });
    await setMailEnabled(true);
    expect(invokeMock).toHaveBeenCalledWith("set_mail_enabled", { enabled: true });
  });

  it("setSymlinkProtection sends the flag", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setSymlinkProtection(false);
    expect(invokeMock).toHaveBeenCalledWith("set_symlink_protection", { enabled: false });
  });

  it("setMcpEnabled sends the flag", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setMcpEnabled(true);
    expect(invokeMock).toHaveBeenCalledWith("set_mcp_enabled", { enabled: true });
  });

  it("openAdminer sends the service and database and returns the URL", async () => {
    invokeMock.mockResolvedValue({ type: "adminer_url", url: "http://adminer.test/?yerd_login_token=t" });
    await expect(openAdminer("mysql", "app")).resolves.toBe("http://adminer.test/?yerd_login_token=t");
    expect(invokeMock).toHaveBeenCalledWith("open_adminer", { service: "mysql", database: "app" });
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(openAdminer("postgres", null)).rejects.toBeInstanceOf(IpcError);
    expect(invokeMock).toHaveBeenLastCalledWith("open_adminer", { service: "postgres", database: null });
  });

  it("setWebToolDomain sends the tool and domain", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setWebToolDomain("adminer", "db.test");
    expect(invokeMock).toHaveBeenCalledWith("set_web_tool_domain", { tool: "adminer", domain: "db.test" });
  });

  it("LAN calls map to their commands and unwrap the replies", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setLanEnabled(true);
    expect(invokeMock).toHaveBeenCalledWith("set_lan_enabled", { enabled: true });

    const site = { site: "shop", port: 7400, url: "http://10.0.0.2:7400", listening: true };
    invokeMock.mockResolvedValue({ type: "lan_sites", active: true, running: true, sites: [site] });
    await expect(listLanSites()).resolves.toEqual({ active: true, running: true, sites: [site] });
    expect(invokeMock).toHaveBeenCalledWith("list_lan_sites", undefined);

    invokeMock.mockResolvedValue({ type: "lan_site", site });
    await expect(openSiteOnLan("shop")).resolves.toEqual(site);
    expect(invokeMock).toHaveBeenCalledWith("set_site_lan", { site: "shop", open: true });

    invokeMock.mockResolvedValue({ type: "ok" });
    await closeSiteOnLan("shop");
    expect(invokeMock).toHaveBeenCalledWith("set_site_lan", { site: "shop", open: false });

    invokeMock.mockResolvedValue({
      type: "remote_setup",
      code: "c",
      url: "http://10.0.0.2:1057/remote-setup?code=c",
      script_sha256: "ab",
      expires_in_secs: 600,
    });
    await expect(mintRemoteSetupCode()).resolves.toEqual({
      code: "c",
      url: "http://10.0.0.2:1057/remote-setup?code=c",
      script_sha256: "ab",
      expires_in_secs: 600,
    });

    invokeMock.mockResolvedValue("<svg/>");
    await expect(qrSvg("http://x")).resolves.toBe("<svg/>");
    expect(invokeMock).toHaveBeenCalledWith("qr_svg", { text: "http://x" });
  });

  it("openSiteOnLan rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(openSiteOnLan("shop")).rejects.toThrow(/unexpected/);
  });

  it("network settings calls send camelCase args and unwrap the reply", async () => {
    const settings = { mode: "manual", http_proxy: "http://u:***@p:1", no_proxy: [] };
    invokeMock.mockResolvedValue({ type: "network_settings", settings });
    expect(await getNetworkSettings()).toEqual(settings);
    expect(invokeMock).toHaveBeenCalledWith("get_network_settings", undefined);
    await setNetworkSettings("manual", "http://u:***@p:1", "", [".corp.com"]);
    expect(invokeMock).toHaveBeenCalledWith("set_network_settings", {
      mode: "manual",
      httpProxy: "http://u:***@p:1",
      httpsProxy: "",
      noProxy: [".corp.com"],
    });
    const result = { ok: true, url: "https://files.yerd.app/latest.json", status: 200, source: "none" };
    invokeMock.mockResolvedValue({ type: "network_test", result });
    expect(await testNetwork()).toEqual(result);
    expect(invokeMock).toHaveBeenCalledWith("test_network", undefined);
  });

  it("setFrontController sends the site name and flag", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setFrontController("blog", true);
    expect(invokeMock).toHaveBeenCalledWith("set_front_controller", {
      name: "blog",
      enabled: true,
    });
  });

  it("addRouteRule sends the site, prefix and target", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await addRouteRule("portal", "/api", "api/index.php");
    expect(invokeMock).toHaveBeenCalledWith("add_route_rule", {
      site: "portal",
      prefix: "/api",
      target: "api/index.php",
    });
  });

  it("removeRouteRule sends the site and prefix", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await removeRouteRule("portal", "/api");
    expect(invokeMock).toHaveBeenCalledWith("remove_route_rule", {
      site: "portal",
      prefix: "/api",
    });
  });

  it("listRoutes returns the rules, and an empty list for an unexpected reply", async () => {
    invokeMock.mockResolvedValue({
      type: "routes",
      rules: [{ site: "portal", prefix: "/api", target: "api/index.php" }],
    });
    expect(await listRoutes()).toEqual([
      { site: "portal", prefix: "/api", target: "api/index.php" },
    ]);

    invokeMock.mockResolvedValue({ type: "ok" });
    expect(await listRoutes()).toEqual([]);
  });

  it("addRouteRule propagates a daemon rejection as an IpcError", async () => {
    invokeMock.mockResolvedValue({
      type: "error",
      code: "invalid_path",
      message: "target must be a relative path",
    });
    await expect(addRouteRule("portal", "/api", "../escape.php")).rejects.toBeInstanceOf(IpcError);
  });

  it("setResponseHeader sends the site, name and value", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setResponseHeader("api", "Access-Control-Allow-Origin", "https://app.test");
    expect(invokeMock).toHaveBeenCalledWith("set_response_header", {
      site: "api",
      name: "Access-Control-Allow-Origin",
      value: "https://app.test",
    });
  });

  it("removeResponseHeader sends the site and name", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await removeResponseHeader("api", "Access-Control-Allow-Origin");
    expect(invokeMock).toHaveBeenCalledWith("remove_response_header", {
      site: "api",
      name: "Access-Control-Allow-Origin",
    });
  });

  it("listResponseHeaders returns the headers, and an empty list for an unexpected reply", async () => {
    invokeMock.mockResolvedValue({
      type: "response_headers",
      headers: [{ site: "api", name: "X-Frame-Options", value: "DENY" }],
    });
    expect(await listResponseHeaders()).toEqual([
      { site: "api", name: "X-Frame-Options", value: "DENY" },
    ]);

    invokeMock.mockResolvedValue({ type: "ok" });
    expect(await listResponseHeaders()).toEqual([]);
  });

  it("setResponseHeader propagates a daemon rejection as an IpcError", async () => {
    invokeMock.mockResolvedValue({
      type: "error",
      code: "invalid_path",
      message: "invalid response header",
    });
    await expect(setResponseHeader("api", "Host", "x")).rejects.toBeInstanceOf(IpcError);
  });

  it("setFrontController rejects on a non-ok response", async () => {
    invokeMock.mockResolvedValue({ type: "error", code: "internal", message: "boom" });
    await expect(setFrontController("blog", false)).rejects.toThrow("boom");
  });

  it("setSiteFavourite sends site + favourite and rejects on error", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setSiteFavourite("blog", true);
    expect(invokeMock).toHaveBeenCalledWith("set_site_favourite", {
      site: "blog",
      favourite: true,
    });
    invokeMock.mockResolvedValue({ type: "error", code: "internal", message: "boom" });
    await expect(setSiteFavourite("blog", false)).rejects.toBeInstanceOf(IpcError);
  });

  it("addDomain / removeDomain / setPrimaryDomain send name + domain", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await addDomain("blog", "corp.test");
    expect(invokeMock).toHaveBeenCalledWith("add_domain", {
      name: "blog",
      domain: "corp.test",
    });
    invokeMock.mockResolvedValue({ type: "ok" });
    await removeDomain("blog", "*.blog.test");
    expect(invokeMock).toHaveBeenCalledWith("remove_domain", {
      name: "blog",
      domain: "*.blog.test",
    });
    invokeMock.mockResolvedValue({ type: "ok" });
    await setPrimaryDomain("blog", "corp.test");
    expect(invokeMock).toHaveBeenCalledWith("set_primary_domain", {
      name: "blog",
      domain: "corp.test",
    });
  });

  it("setPhpVersionSettings sends the version and settings map", async () => {
    invokeMock.mockResolvedValue({
      type: "php_versions",
      installed: ["8.3"],
      default: "8.3",
      version_settings: { "8.3": { memory_limit: "1G" } },
    });
    const r = await setPhpVersionSettings("8.3", { memory_limit: "1G" });
    expect(invokeMock).toHaveBeenCalledWith("set_php_version_settings", {
      version: "8.3",
      settings: { memory_limit: "1G" },
    });
    expect(r.version_settings?.["8.3"]?.memory_limit).toBe("1G");
  });

  it("setPhpDirectives sends the version and directives map", async () => {
    invokeMock.mockResolvedValue({
      type: "php_versions",
      installed: ["8.3"],
      default: "8.3",
      directives: { "8.3": { "xdebug.mode": "debug" } },
    });
    const r = await setPhpDirectives("8.3", { "xdebug.mode": "debug" });
    expect(invokeMock).toHaveBeenCalledWith("set_php_directives", {
      version: "8.3",
      directives: { "xdebug.mode": "debug" },
    });
    expect(r.directives?.["8.3"]?.["xdebug.mode"]).toBe("debug");
  });

  it("setPhpPoolSettings sends the version and settings map", async () => {
    invokeMock.mockResolvedValue({
      type: "php_versions",
      installed: ["8.4"],
      default: "8.4",
      pool: { "8.4": { max_children: "32" } },
    });
    const r = await setPhpPoolSettings("8.4", { max_children: "32" });
    expect(invokeMock).toHaveBeenCalledWith("set_php_pool_settings", {
      version: "8.4",
      settings: { max_children: "32" },
    });
    expect(r.pool?.["8.4"]?.["max_children"]).toBe("32");
  });

  it("setXdebug sends the version, toggle, modes and start", async () => {
    invokeMock.mockResolvedValue({
      type: "php_versions",
      installed: ["8.4"],
      default: "8.4",
      xdebug: { "8.4": { enabled: true, modes: ["debug", "profile"], start: "trigger" } },
      xdebug_versions: ["8.4"],
    });
    const r = await setXdebug("8.4", true, ["debug", "profile"], "trigger");
    expect(invokeMock).toHaveBeenCalledWith("set_xdebug", {
      version: "8.4",
      enabled: true,
      modes: ["debug", "profile"],
      start: "trigger",
    });
    expect(r.xdebug?.["8.4"]?.start).toBe("trigger");
    expect(r.xdebug_versions).toEqual(["8.4"]);
  });

  it("setXdebug sends null for omitted modes and start", async () => {
    invokeMock.mockResolvedValue({ type: "php_versions", installed: ["8.4"], default: "8.4" });
    await setXdebug("8.4", false);
    expect(invokeMock).toHaveBeenCalledWith("set_xdebug", {
      version: "8.4",
      enabled: false,
      modes: null,
      start: null,
    });
  });

  it("setXdebug sends a null enabled to keep the current state", async () => {
    invokeMock.mockResolvedValue({ type: "php_versions", installed: ["8.4"], default: "8.4" });
    await setXdebug("8.4", null, undefined, "trigger");
    expect(invokeMock).toHaveBeenCalledWith("set_xdebug", {
      version: "8.4",
      enabled: null,
      modes: null,
      start: "trigger",
    });
  });

  it("resetDomains sends just the name", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await resetDomains("blog");
    expect(invokeMock).toHaveBeenCalledWith("reset_domains", { name: "blog" });
  });
});

describe("project file commands", () => {
  const config = {
    file: "/code/acme/.yerd.toml",
    exists: true,
    site: "acme",
    name: "acme",
    contents: 'name = "acme"\n',
  };

  const noProcesses = { processes: [], processes_digest: null, processes_trusted: false };

  it("projectConfigDraft sends the path and unwraps the reply", async () => {
    invokeMock.mockResolvedValue({ type: "project_config", ...config });
    await expect(projectConfigDraft("/code/acme")).resolves.toEqual({ ...config, ...noProcesses });
    expect(invokeMock).toHaveBeenCalledWith("project_config_draft", { path: "/code/acme" });
  });

  it("projectConfigDraft copies the file's processes and trust", async () => {
    const processes = [
      {
        name: "vite",
        command: "npm run dev",
        kind: "daemon",
        mode: "on_request",
        readiness: { tcp: 5173 },
        stop_signal: "term",
      },
    ];
    invokeMock.mockResolvedValue({
      type: "project_config",
      ...config,
      processes,
      processes_digest: "sha256:abc",
      processes_trusted: true,
    });
    await expect(projectConfigDraft("/code/acme")).resolves.toEqual({
      ...config,
      processes,
      processes_digest: "sha256:abc",
      processes_trusted: true,
    });
  });

  it("applyProjectConfig passes the confirmed digest", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j9" });
    await applyProjectConfig("/code/acme", "sha256:abc");
    expect(invokeMock).toHaveBeenCalledWith("apply_project_config", {
      path: "/code/acme",
      trustProcesses: "sha256:abc",
    });
  });

  it("suggestSiteName sends the folder name and returns the reply", async () => {
    invokeMock.mockResolvedValue("laravel");
    await expect(suggestSiteName("laravel.com")).resolves.toBe("laravel");
    expect(invokeMock).toHaveBeenCalledWith("suggest_site_name", { folder: "laravel.com" });
  });

  it("applyProjectConfig returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j9" });
    await expect(applyProjectConfig("/code/acme")).resolves.toBe("j9");
    expect(invokeMock.mock.calls[0]).toEqual(["apply_project_config", { path: "/code/acme" }]);
  });

  it("applyProjectConfig passes imported contents", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j9" });
    await applyProjectConfig("/code/acme", undefined, 'php = "8.3"\n');
    expect(invokeMock).toHaveBeenCalledWith("apply_project_config", {
      path: "/code/acme",
      contents: 'php = "8.3"\n',
    });
  });

  it("migrationPreview sends the path and tool and fills the process keys", async () => {
    invokeMock.mockResolvedValue({
      type: "migration_preview",
      file: "/code/acme/.yerd.toml",
      project_file_exists: false,
      site: null,
      detected: ["herd", "lerd"],
      tool: "lerd",
      contents: 'php = "8.2"\n',
      unmapped: [],
    });
    await expect(migrationPreview("/code/acme", "lerd")).resolves.toMatchObject({
      tool: "lerd",
      contents: 'php = "8.2"\n',
      processes: [],
      processes_digest: null,
      processes_trusted: false,
    });
    expect(invokeMock).toHaveBeenCalledWith("migration_preview", {
      path: "/code/acme",
      tool: "lerd",
    });
    await migrationPreview("/code/acme");
    expect(invokeMock).toHaveBeenLastCalledWith("migration_preview", { path: "/code/acme" });
  });

  it("migrationCandidates sends the root only when given", async () => {
    invokeMock.mockResolvedValue({
      type: "migration_candidates",
      candidates: [{ site: "acme", path: "/code/acme", tools: ["herd"] }],
      bulk_available: ["herd"],
    });
    await expect(migrationCandidates()).resolves.toEqual({
      candidates: [{ site: "acme", path: "/code/acme", tools: ["herd"] }],
      bulk_available: ["herd"],
    });
    expect(invokeMock).toHaveBeenLastCalledWith("migration_candidates", {});
    await migrationCandidates("/code");
    expect(invokeMock).toHaveBeenLastCalledWith("migration_candidates", { root: "/code" });
  });

  it("migrationPlan unwraps the plan", async () => {
    const plan = { tool: "flock", source_found: true, parked: [], sites: [], proxies: [] };
    invokeMock.mockResolvedValue({ type: "migration_plan", plan });
    await expect(migrationPlan("flock")).resolves.toEqual(plan);
    expect(invokeMock).toHaveBeenCalledWith("migration_plan", { tool: "flock" });
  });

  it("applyMigration sends the trust map and returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j3" });
    await expect(applyMigration("lerd", { "/code/acme": "sha256:aa" })).resolves.toBe("j3");
    expect(invokeMock).toHaveBeenCalledWith("apply_migration", {
      tool: "lerd",
      trustProcesses: { "/code/acme": "sha256:aa" },
    });
  });

  it("exportProjectConfig sends the site name", async () => {
    invokeMock.mockResolvedValue({ type: "project_config", ...config });
    await expect(exportProjectConfig("acme")).resolves.toEqual({ ...config, ...noProcesses });
    expect(invokeMock).toHaveBeenCalledWith("export_project_config", { site: "acme" });
  });

  it("keeps the project_file_invalid code on a daemon error", async () => {
    invokeMock.mockResolvedValue({ type: "error", code: "project_file_invalid", message: "bad php" });
    await expect(projectConfigDraft("/code/acme")).rejects.toMatchObject({
      code: "project_file_invalid",
    });
  });

  it("rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(applyProjectConfig("/code/acme")).rejects.toBeInstanceOf(IpcError);
  });
});

describe("site process commands", () => {
  const spec = {
    name: "vite",
    command: "npm run dev",
    kind: "daemon" as const,
    mode: "on_request" as const,
    readiness: { tcp: 5173 },
    stop_signal: "term" as const,
  };
  const defaults = {
    idle_minutes: 15,
    hold_secs: 30,
    failure_cooldown_secs: 10,
    run_timeout_secs: 600,
    alive_secs: 3,
    stop_grace_secs: 10,
    wake_on_shared: true,
    log_max_mb: 10,
  };

  it("listSiteProcesses unwraps the sites", async () => {
    const entry = {
      site: "acme",
      idle_timeout_minutes: 15,
      wake_on_shared: true,
      phase: "cold",
      processes: [],
    };
    invokeMock.mockResolvedValue({ type: "site_processes", sites: [entry] });
    await expect(listSiteProcesses()).resolves.toEqual([entry]);
    expect(invokeMock).toHaveBeenCalledWith("list_site_processes", undefined);
  });

  it("start and stop send the site and an optional name", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await startSiteProcesses("acme");
    await startSiteProcesses("acme", "vite");
    await stopSiteProcesses("acme");
    await stopSiteProcesses("acme", "vite");
    expect(invokeMock.mock.calls).toEqual([
      ["start_site_processes", { site: "acme", name: null }],
      ["start_site_processes", { site: "acme", name: "vite" }],
      ["stop_site_processes", { site: "acme", name: null }],
      ["stop_site_processes", { site: "acme", name: "vite" }],
    ]);
  });

  it("restart sends the site and process name", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await restartSiteProcess("acme", "horizon");
    expect(invokeMock).toHaveBeenCalledWith("restart_site_process", { site: "acme", name: "horizon" });
  });

  it("start surfaces process_start_failed", async () => {
    invokeMock.mockResolvedValue({ type: "error", code: "process_start_failed", message: "vite exited" });
    await expect(startSiteProcesses("acme")).rejects.toMatchObject({ code: "process_start_failed" });
  });

  it("phpLogs unwraps the lines", async () => {
    invokeMock.mockResolvedValue({ type: "php_logs", lines: ["NOTICE: ready"] });
    await expect(phpLogs("8.4", 500)).resolves.toEqual(["NOTICE: ready"]);
    expect(invokeMock).toHaveBeenCalledWith("php_logs", { version: "8.4", lines: 500 });
  });

  it("runTinker sends the site and code and returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "job-7" });
    await expect(runTinker("acme", "User::count()")).resolves.toBe("job-7");
    expect(invokeMock).toHaveBeenCalledWith("run_tinker", { site: "acme", code: "User::count()" });
  });

  it("runTinker rejects a reply that is not a job", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(runTinker("acme", "1")).rejects.toThrow("run_tinker");
  });

  it("siteProcessLogs unwraps the lines", async () => {
    invokeMock.mockResolvedValue({ type: "site_process_logs", lines: ["a", "b"] });
    await expect(siteProcessLogs("acme", "vite", 200)).resolves.toEqual(["a", "b"]);
    expect(invokeMock).toHaveBeenCalledWith("site_process_logs", { site: "acme", name: "vite", lines: 200 });
  });

  it("add, update and remove send the definition", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await addSiteProcess("acme", spec);
    await updateSiteProcess("acme", "vite", { ...spec, name: "web" });
    await removeSiteProcess("acme", "web");
    expect(invokeMock.mock.calls).toEqual([
      ["add_site_process", { site: "acme", process: spec }],
      ["update_site_process", { site: "acme", name: "vite", process: { ...spec, name: "web" } }],
      ["remove_site_process", { site: "acme", name: "web" }],
    ]);
  });

  it("setSiteProcessSettings sends values and reset flags", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setSiteProcessSettings("acme", { idleTimeoutMinutes: 5 });
    await setSiteProcessSettings("acme", { resetWakeOnShared: true });
    expect(invokeMock.mock.calls).toEqual([
      [
        "set_site_process_settings",
        {
          site: "acme",
          idleTimeoutMinutes: 5,
          wakeOnShared: null,
          resetIdleTimeout: false,
          resetWakeOnShared: false,
        },
      ],
      [
        "set_site_process_settings",
        {
          site: "acme",
          idleTimeoutMinutes: null,
          wakeOnShared: null,
          resetIdleTimeout: false,
          resetWakeOnShared: true,
        },
      ],
    ]);
  });

  it("getSiteProcessDefaults unwraps defaults and built-ins", async () => {
    invokeMock.mockResolvedValue({ type: "site_process_defaults", defaults, built_in: defaults });
    await expect(getSiteProcessDefaults()).resolves.toEqual({ defaults, built_in: defaults });
    expect(invokeMock).toHaveBeenCalledWith("get_site_process_defaults", undefined);
  });

  it("setSiteProcessDefaults sends the patch and the reset list", async () => {
    invokeMock.mockResolvedValue({ type: "site_process_defaults", defaults, built_in: defaults });
    await setSiteProcessDefaults({ idle_minutes: 20, wake_on_shared: false, log_max_mb: 25 }, ["hold_secs"]);
    expect(invokeMock).toHaveBeenCalledWith("set_site_process_defaults", {
      idleMinutes: 20,
      holdSecs: null,
      failureCooldownSecs: null,
      runTimeoutSecs: null,
      aliveSecs: null,
      stopGraceSecs: null,
      wakeOnShared: false,
      logMaxMb: 25,
      reset: ["hold_secs"],
    });
  });

  it("setSiteProcessDefaults rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(setSiteProcessDefaults({})).rejects.toBeInstanceOf(IpcError);
  });
});

describe("laravel rust", () => {
  it("setLaravelRustServer sends the site and the flag", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setLaravelRustServer("app", true);
    expect(invokeMock).toHaveBeenCalledWith("set_laravel_rust_server", { site: "app", enabled: true });
  });

  it("laravelRustStatus unwraps the status", async () => {
    const status = {
      site: "app",
      port: 8100,
      managed: false,
      manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    };
    invokeMock.mockResolvedValue({ type: "laravel_rust_status", status });
    await expect(laravelRustStatus("app")).resolves.toEqual(status);
    expect(invokeMock).toHaveBeenCalledWith("laravel_rust_status", { site: "app" });
  });

  it("laravelRustStatus rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(laravelRustStatus("app")).rejects.toBeInstanceOf(IpcError);
  });
});

describe("laravel go", () => {
  it("setLaravelGoServer sends the site and the flag", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setLaravelGoServer("shop", false);
    expect(invokeMock).toHaveBeenCalledWith("set_laravel_go_server", { site: "shop", enabled: false });
  });

  it("laravelGoStatus unwraps the status", async () => {
    const status = {
      site: "shop",
      port: 8101,
      managed: true,
      manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
      go_problem: "Go isn't installed.",
    };
    invokeMock.mockResolvedValue({ type: "laravel_go_status", status });
    await expect(laravelGoStatus("shop")).resolves.toEqual(status);
    expect(invokeMock).toHaveBeenCalledWith("laravel_go_status", { site: "shop" });
  });

  it("laravelGoStatus rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({ type: "laravel_rust_status", status: {} });
    await expect(laravelGoStatus("shop")).rejects.toBeInstanceOf(IpcError);
  });
});

describe("error handling", () => {
  it("converts a daemon Response::Error into an IpcError with its code", async () => {
    invokeMock.mockResolvedValue({
      type: "error",
      code: "not_found",
      message: "no such site",
    });
    await expect(unlink("ghost")).rejects.toMatchObject({
      code: "not_found",
      message: "no such site",
    });
  });

});

describe("insights commands", () => {
  const thresholds = {
    n_plus_one_min: 5,
    duplicate_min: 2,
    slow_query_ms: 100,
    large_read_rows: 1000,
    max_queries: 50,
  };

  it("insightsStatus returns the status variant", async () => {
    const r = { type: "insights_status", sites: ["blog"], thresholds, capture_enabled: true, open_issues: 2 };
    invokeMock.mockResolvedValue(r);
    await expect(insightsStatus()).resolves.toEqual(r);
    expect(invokeMock).toHaveBeenCalledWith("insights_status", undefined);
  });

  it("insightsOverview unwraps the overview", async () => {
    const overview = { range: "1h", kpis: { requests: 3 } };
    invokeMock.mockResolvedValue({ type: "insights_overview", overview });
    await expect(insightsOverview("blog", "1h")).resolves.toBe(overview);
    expect(invokeMock).toHaveBeenCalledWith("insights_overview", { site: "blog", range: "1h" });
  });

  it("listInsightsRequests sends a null query when blank", async () => {
    invokeMock.mockResolvedValue({ type: "insights_requests", requests: [] });
    await expect(listInsightsRequests("blog", "5m", "slowest", 10, "  ")).resolves.toEqual([]);
    expect(invokeMock).toHaveBeenCalledWith("list_insights_requests", {
      site: "blog",
      range: "5m",
      query: null,
      sort: "slowest",
      limit: 10,
    });
  });

  it("listInsightsRequests trims a query", async () => {
    invokeMock.mockResolvedValue({ type: "insights_requests", requests: [] });
    await listInsightsRequests("blog", "24h", "recent", 100, " orders ");
    expect(invokeMock).toHaveBeenCalledWith(
      "list_insights_requests",
      expect.objectContaining({ query: "orders", range: "24h", sort: "recent" }),
    );
  });

  it("getInsightsRequest passes the id and start time", async () => {
    const request = { summary: { id: "ab" }, events: [], issues: [] };
    invokeMock.mockResolvedValue({ type: "insights_request", request });
    await expect(getInsightsRequest("blog", "ab", 17)).resolves.toBe(request);
    expect(invokeMock).toHaveBeenCalledWith("get_insights_request", { site: "blog", requestId: "ab", tsMs: 17 });
  });

  it("getInsightsRequest rejects an unexpected variant", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(getInsightsRequest("blog", "ab", 1)).rejects.toBeInstanceOf(IpcError);
  });

  it("mutations map onto their commands", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setInsightsEnabled("blog", true);
    await setInsightsThresholds(thresholds);
    await dismissInsightsIssue("blog", "00000000000000ff", true);
    await clearInsights("blog");
    expect(invokeMock.mock.calls).toEqual([
      ["set_insights_enabled", { site: "blog", enabled: true }],
      ["set_insights_thresholds", { thresholds }],
      ["dismiss_insights_issue", { site: "blog", key: "00000000000000ff", dismissed: true }],
      ["clear_insights", { site: "blog" }],
    ]);
  });
});

describe("node commands", () => {
  const release = {
    version: "22.12.0",
    lts: true,
    codename: "Jod",
    default: true,
    uninstall_blocked: false,
  };

  it("listNode unwraps the installed releases", async () => {
    invokeMock.mockResolvedValue({ type: "node_versions", installed: [release] });
    await expect(listNode()).resolves.toEqual([release]);
    expect(invokeMock).toHaveBeenCalledWith("list_node", undefined);
  });

  it("installNodeWithProgress keeps polling through a failed status read", async () => {
    vi.useFakeTimers();
    try {
      invokeMock
        .mockResolvedValueOnce({ type: "job_started", job_id: "j1" })
        .mockRejectedValueOnce({ code: "unreachable", message: "daemon unreachable" })
        .mockResolvedValueOnce({
          type: "job_progress",
          state: "succeeded",
          phase: "",
          log: ["Installed Node 22.12.0"],
          next_cursor: 1,
          error: null,
        });
      const lines: string[] = [];
      const done = installNodeWithProgress("22", false, (l) => lines.push(...l));
      await vi.runAllTimersAsync();
      await expect(done).resolves.toBeUndefined();
      expect(lines).toEqual(["Installed Node 22.12.0"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("listNode lists the newest release first", async () => {
    const older = ["9.11.2", "24.22.3", "26.13.1", "24.3.0"].map((version) => ({
      ...release,
      version,
    }));
    invokeMock.mockResolvedValue({ type: "node_versions", installed: older });
    const listed = await listNode();
    expect(listed.map((r) => r.version)).toEqual(["26.13.1", "24.22.3", "24.3.0", "9.11.2"]);
  });

  it("availableNode unwraps the major lines", async () => {
    const line = { major: 22, latest: "22.12.0", update_available: false };
    invokeMock.mockResolvedValue({ type: "available_node", majors: [line] });
    await expect(availableNode()).resolves.toEqual([line]);
    expect(invokeMock).toHaveBeenCalledWith("available_node", undefined);
  });

  it("installNodeStreamed sends version and update and returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j9" });
    await expect(installNodeStreamed("22", true)).resolves.toBe("j9");
    expect(invokeMock).toHaveBeenCalledWith("install_node_streamed", {
      version: "22",
      update: true,
    });
  });

  it("installNodeWithProgress polls to the end and throws on failure", async () => {
    invokeMock.mockImplementation((cmd: string) => {
      if (cmd === "install_node_streamed") {
        return Promise.resolve({ type: "job_started", job_id: "j1" });
      }
      return Promise.resolve({
        type: "job_progress",
        state: "failed",
        phase: "",
        log: ["Downloading"],
        next_cursor: 1,
        error: "checksum mismatch",
      });
    });
    const lines: string[] = [];
    await expect(
      installNodeWithProgress("24", false, (l) => lines.push(...l)),
    ).rejects.toMatchObject({ message: "checksum mismatch" });
    expect(lines).toEqual(["Downloading"]);
    expect(invokeMock).toHaveBeenCalledWith("job_status", { jobId: "j1", cursor: 0 });
  });

  it("uninstallNode sends the version and returns the refreshed list", async () => {
    invokeMock.mockResolvedValue({ type: "node_versions", installed: [] });
    await expect(uninstallNode("20.18.0")).resolves.toEqual([]);
    expect(invokeMock).toHaveBeenCalledWith("uninstall_node", { version: "20.18.0" });
  });

  it("setNodeVersion sends a null site for the global default", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setNodeVersion("22.12.0", null);
    expect(invokeMock).toHaveBeenCalledWith("set_node_version", {
      version: "22.12.0",
      site: null,
    });
    await setNodeVersion("20.18.0", "blog");
    expect(invokeMock).toHaveBeenLastCalledWith("set_node_version", {
      version: "20.18.0",
      site: "blog",
    });
  });

  it("clearNodeVersion sends the site", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await clearNodeVersion("blog");
    expect(invokeMock).toHaveBeenCalledWith("clear_node_version", { site: "blog" });
  });

  it("nodeSite passes the reply through with optional fields absent", async () => {
    invokeMock.mockResolvedValue({ type: "node_site", effective: "22.12.0", source: "default" });
    const r = await nodeSite("blog");
    expect(invokeMock).toHaveBeenCalledWith("node_site", { site: "blog" });
    expect(r.effective).toBe("22.12.0");
    expect(r.source).toBe("default");
    expect(r.preference).toBeUndefined();
  });

  it("nodeSites returns every entry and rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({
      type: "node_sites",
      sites: [
        { site: "blog", effective: "22.12.0", source: "nvmrc" },
        { site: "shop", error: "Node 18 is not installed", missing: "18" },
      ],
    });
    const sites = await nodeSites();
    expect(invokeMock).toHaveBeenCalledWith("node_sites", undefined);
    expect(sites.map((s) => s.site)).toEqual(["blog", "shop"]);
    expect(sites[1].missing).toBe("18");
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(nodeSites()).rejects.toBeInstanceOf(IpcError);
  });

  it("releaseNotes passes current and earlier through and rejects an unexpected reply", async () => {
    const entry = {
      version: "2.0.4",
      tag: "v2.0.4",
      published_at: "2026-07-25T15:49:58Z",
      prerelease: false,
      summary: "Support xdebug",
      features: [{ title: "Support xdebug", author: "dev", url: "https://x.test/1" }],
      fixes: [],
      others: [],
    };
    invokeMock.mockResolvedValue({ type: "release_notes", earlier: [entry] });
    const r = await releaseNotes();
    expect(invokeMock).toHaveBeenCalledWith("release_notes", undefined);
    expect(r.current).toBeUndefined();
    expect(r.earlier[0].features[0].author).toBe("dev");
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(releaseNotes()).rejects.toBeInstanceOf(IpcError);
  });

  it("contributors returns the list and total and rejects an unexpected reply", async () => {
    invokeMock.mockResolvedValue({
      type: "contributors",
      contributors: [{ login: "totov", avatar_url: "https://a.test/1", commits: 12 }],
      total: 1,
    });
    const r = await contributors();
    expect(invokeMock).toHaveBeenCalledWith("contributors", undefined);
    expect(r.total).toBe(1);
    expect(r.contributors[0].login).toBe("totov");
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(contributors()).rejects.toBeInstanceOf(IpcError);
  });

  it("listNode rejects an unexpected response type", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(listNode()).rejects.toBeInstanceOf(IpcError);
  });
});

describe("S3 bucket commands", () => {
  it("listBuckets unwraps bucket names", async () => {
    invokeMock.mockResolvedValue({ type: "buckets", buckets: [{ name: "avatars" }, { name: "backups" }] });
    await expect(listBuckets()).resolves.toEqual(["avatars", "backups"]);
    expect(invokeMock).toHaveBeenCalledWith("list_buckets", undefined);
  });

  it("createBucket sends the name", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await createBucket("media");
    expect(invokeMock).toHaveBeenCalledWith("create_bucket", { name: "media" });
  });

  it("dropBucket returns the removed object count", async () => {
    invokeMock.mockResolvedValue({ type: "bucket_dropped", objects_removed: 241 });
    await expect(dropBucket("media")).resolves.toBe(241);
    expect(invokeMock).toHaveBeenCalledWith("drop_bucket", { name: "media" });
  });

  it("bucketStats returns objects and bytes", async () => {
    invokeMock.mockResolvedValue({ type: "bucket_stats", objects: 12, bytes: 2048 });
    await expect(bucketStats("media")).resolves.toEqual({ objects: 12, bytes: 2048 });
    expect(invokeMock).toHaveBeenCalledWith("bucket_stats", { name: "media" });
  });

  it("s3Credentials omits the secret when it is not returned", async () => {
    invokeMock.mockResolvedValue({
      type: "s3_credentials",
      endpoint: "http://127.0.0.1:7070",
      access_key: "yerd_x",
    });
    await expect(s3Credentials(false)).resolves.toEqual({
      endpoint: "http://127.0.0.1:7070",
      access_key: "yerd_x",
    });
    expect(invokeMock).toHaveBeenCalledWith("s3_credentials", { showSecret: false });
  });

  it("s3Credentials passes the secret through when requested", async () => {
    invokeMock.mockResolvedValue({
      type: "s3_credentials",
      endpoint: "http://127.0.0.1:7070",
      access_key: "yerd_x",
      secret_key: "s3cr3t",
    });
    const r = await s3Credentials(true);
    expect(r.secret_key).toBe("s3cr3t");
    expect(invokeMock).toHaveBeenCalledWith("s3_credentials", { showSecret: true });
  });

  it("dropBucket rejects an unexpected response type", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(dropBucket("media")).rejects.toBeInstanceOf(IpcError);
  });
});

describe("database snapshot commands", () => {
  it("createDbSnapshot sends the optional name and returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j1" });
    await expect(createDbSnapshot("mysql", "app", "before")).resolves.toBe("j1");
    expect(invokeMock).toHaveBeenCalledWith("create_db_snapshot", {
      service: "mysql",
      name: "app",
      snapshotName: "before",
    });
  });

  it("createDbSnapshot sends null for an unnamed snapshot", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j2" });
    await expect(createDbSnapshot("mysql", "app")).resolves.toBe("j2");
    expect(invokeMock).toHaveBeenCalledWith("create_db_snapshot", {
      service: "mysql",
      name: "app",
      snapshotName: null,
    });
  });

  it("createDbSnapshot rejects a reply that is not a job", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await expect(createDbSnapshot("mysql", "app")).rejects.toBeInstanceOf(IpcError);
  });

  it("listDbSnapshots returns the snapshots and keep-count", async () => {
    const snapshots = [{ id: "20261209T143005000Z", created_at: 1_796_826_605, size_bytes: 1024 }];
    invokeMock.mockResolvedValue({ type: "db_snapshots", snapshots, keep: 10 });
    await expect(listDbSnapshots("postgres", "app")).resolves.toEqual({ snapshots, keep: 10 });
    expect(invokeMock).toHaveBeenCalledWith("list_db_snapshots", { service: "postgres", name: "app" });
  });

  it("restoreDbSnapshot sends the id and returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j3" });
    await expect(restoreDbSnapshot("mysql", "app", "20261209T143005000Z")).resolves.toBe("j3");
    expect(invokeMock).toHaveBeenCalledWith("restore_db_snapshot", {
      service: "mysql",
      name: "app",
      id: "20261209T143005000Z",
    });
  });

  it("deleteDbSnapshot sends the id", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await deleteDbSnapshot("mysql", "app", "20261209T143005000Z-before");
    expect(invokeMock).toHaveBeenCalledWith("delete_db_snapshot", {
      service: "mysql",
      name: "app",
      id: "20261209T143005000Z-before",
    });
  });

  it("importDatabase sends the path and returns the job id", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j4" });
    await expect(importDatabase("mariadb", "shop", "/tmp/shop.sql.gz")).resolves.toBe("j4");
    expect(invokeMock).toHaveBeenCalledWith("import_database", {
      service: "mariadb",
      name: "shop",
      path: "/tmp/shop.sql.gz",
    });
  });

  it("setDbSnapshotKeep sends the count", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setDbSnapshotKeep(5);
    expect(invokeMock).toHaveBeenCalledWith("set_db_snapshot_keep", { keep: 5 });
  });
});

describe("git worktrees", () => {
  beforeEach(() => invokeMock.mockReset());

  const PATH = "/code/shop/shop-feature-x";

  it("listWorktrees asks for one site, or for all", async () => {
    invokeMock.mockResolvedValue({ type: "worktrees", worktrees: [], location: "inside" });
    expect((await listWorktrees("shop")).location).toBe("inside");
    expect(invokeMock).toHaveBeenCalledWith("list_worktrees", { site: "shop" });
    await listWorktrees();
    expect(invokeMock).toHaveBeenLastCalledWith("list_worktrees", { site: null });
  });

  it("worktreeAdd sends the spec and returns the job", async () => {
    invokeMock.mockResolvedValue({
      type: "worktree_provision",
      provisioned: false,
      ready: false,
      state: "adding",
      job_id: "j1",
    });
    const spec = { site: "shop", branch: "feature/x", wait: false };
    expect((await worktreeAdd(spec)).job_id).toBe("j1");
    expect(invokeMock).toHaveBeenCalledWith("worktree_add", { spec });
  });

  it("worktreeWait sends the folder and the timeout", async () => {
    invokeMock.mockResolvedValue({
      type: "worktree_provision",
      provisioned: true,
      ready: true,
      state: "ready",
    });
    expect((await worktreeWait(PATH, 60)).ready).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith("worktree_wait", { path: PATH, timeoutSeconds: 60 });
  });

  it("worktreeSetup sends null for every option left out", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j2" });
    await expect(worktreeSetup(PATH)).resolves.toBe("j2");
    expect(invokeMock).toHaveBeenCalledWith("worktree_setup", {
      path: PATH,
      build: null,
      db: null,
      migrate: null,
    });
    await worktreeSetup(PATH, { build: "skip", db: "empty", migrate: false });
    expect(invokeMock).toHaveBeenLastCalledWith("worktree_setup", {
      path: PATH,
      build: "skip",
      db: "empty",
      migrate: false,
    });
  });

  it("worktreeSetDatabase sends the mode", async () => {
    invokeMock.mockResolvedValue({ type: "job_started", job_id: "j3" });
    await expect(worktreeSetDatabase(PATH, "clone-main")).resolves.toBe("j3");
    expect(invokeMock).toHaveBeenCalledWith("worktree_set_database", {
      path: PATH,
      db: "clone-main",
      migrate: null,
    });
  });

  it("worktreeRemove sends both choices and keeps the daemon's refusal code", async () => {
    invokeMock.mockResolvedValue({ type: "worktree_removed", database: { outcome: "none" } });
    expect((await worktreeRemove(PATH, true, false)).database).toEqual({ outcome: "none" });
    expect(invokeMock).toHaveBeenCalledWith("worktree_remove", {
      path: PATH,
      force: true,
      dropDatabase: false,
    });
    invokeMock.mockRejectedValueOnce({ code: "worktree_dirty", message: "1 uncommitted change" });
    await expect(worktreeRemove(PATH, false, false)).rejects.toMatchObject({ code: "worktree_dirty" });
  });

  it("setWorktreeLocation sends the location", async () => {
    invokeMock.mockResolvedValue({ type: "ok" });
    await setWorktreeLocation("sibling");
    expect(invokeMock).toHaveBeenCalledWith("set_worktree_location", { location: "sibling" });
  });
});

describe("IpcError categorisation", () => {
  it("detects an unreachable daemon from the message", () => {
    expect(
      new IpcError("daemon unreachable: /run/user/1000/yerd/yerd.sock").unreachable,
    ).toBe(true);
    expect(new IpcError("daemon is not running").unreachable).toBe(true);
  });

  it("a typed daemon error is not 'unreachable'", () => {
    const e = new IpcError("no such site", "not_found");
    expect(e.code).toBe("not_found");
    expect(e.unreachable).toBe(false);
  });

  it("the explicit unreachable code sets the flag", () => {
    expect(new IpcError("x", "unreachable").unreachable).toBe(true);
  });
});

describe("homeDirectory", () => {
  it("returns the host's home directory", async () => {
    homeDirMock.mockResolvedValue("/Users/a");
    await expect(homeDirectory()).resolves.toBe("/Users/a");
  });

  it("resolves null when the path API fails", async () => {
    homeDirMock.mockRejectedValue(new Error("no path api"));
    await expect(homeDirectory()).resolves.toBeNull();
  });
});
