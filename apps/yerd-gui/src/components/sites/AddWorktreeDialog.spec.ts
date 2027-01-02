import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  listWorktrees: vi.fn(),
  listSiteProcesses: vi.fn(),
  worktreeAdd: vi.fn(),
  worktreeSetup: vi.fn(),
  jobStatus: vi.fn(),
  jobCancel: vi.fn(),
  openInBrowser: vi.fn(),
}));

vi.mock("@/ipc/client", () => {
  class IpcError extends Error {
    readonly code: string;
    constructor(message: string, code = "internal") {
      super(message);
      this.code = code;
    }
  }
  return { IpcError, createSite: vi.fn(), ...mocks };
});

import { resetWorktreeJob } from "@/composables/useWorktreeJob";
import { IpcError } from "@/ipc/client";
import type { SiteEntry, StatusReport, WorktreeState } from "@/ipc/types";

import AddWorktreeDialog from "./AddWorktreeDialog.vue";

const SHOP: SiteEntry = {
  name: "shop",
  document_root: "/code/shop",
  php: "8.4",
  secure: true,
  kind: "linked",
  is_laravel: true,
};

function worktreeSite(state: WorktreeState): SiteEntry {
  return {
    ...SHOP,
    name: "shop-feature-x",
    document_root: "/code/shop/shop-feature-x",
    primary_domain: "feature-x.shop.test",
    worktree: { parent: "shop", branch: "feature/x", state, created_by_yerd: true },
  };
}

const REPORT = {
  tld: "test",
  resolver_installed: true,
  http: { requested: 80, bound: 80, fell_back: false },
  https: { requested: 443, bound: 443, fell_back: false },
} as unknown as StatusReport;

const mounted: VueWrapper[] = [];

async function mountDialog(props: Record<string, unknown> = {}) {
  const w = mount(AddWorktreeDialog, {
    props: {
      open: true,
      site: SHOP,
      setup: null,
      sites: [SHOP],
      report: REPORT,
      tld: "test",
      refresh: () => Promise.resolve(),
      ...props,
    },
    global: { stubs: { teleport: true, DialogPortal: { template: "<div><slot /></div>" } } },
  });
  mounted.push(w);
  await flushPromises();
  return w;
}

type Dialog = Awaited<ReturnType<typeof mountDialog>>;

function dbValues(w: Dialog): string[] {
  return w.findAll('[data-testid="worktree-db"] option').map((o) => o.attributes("value") ?? "");
}

async function submit(w: Dialog): Promise<void> {
  await w.get('[data-testid="worktree-add"]').trigger("click");
  await flushPromises();
}

beforeEach(() => {
  resetWorktreeJob();
  Object.values(mocks).forEach((m) => m.mockReset());
  mocks.listWorktrees.mockResolvedValue({
    worktrees: [{ branch: "other" }, { branch: "main" }],
    kept_databases: [
      { parent: "shop", branch: "feature/x", database: { service: "mysql", name: "shop_feature_x" } },
    ],
    location: "inside",
  });
  mocks.listSiteProcesses.mockResolvedValue([
    { site: "shop", processes: [{ spec: { name: "vite" } }] },
    { site: "blog", processes: [{ spec: { name: "queue" } }] },
  ]);
  mocks.worktreeAdd.mockResolvedValue({ provisioned: false, ready: false, state: "adding", job_id: "j1" });
  mocks.worktreeSetup.mockResolvedValue("j2");
  mocks.jobStatus.mockResolvedValue({ log: [], next_cursor: 0, phase: "Done", state: "succeeded", error: null });
});

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
});

describe("AddWorktreeDialog", () => {
  it("needs a branch and sends only what was chosen", async () => {
    const w = await mountDialog();
    expect(w.get('[data-testid="worktree-add"]').attributes("disabled")).toBeDefined();
    await w.get("#worktree-branch").setValue("  topic ");
    await submit(w);
    expect(mocks.worktreeAdd).toHaveBeenCalledWith({
      site: "shop",
      branch: "topic",
      build: "auto",
      wait: false,
    });
  });

  it("sends the base, database mode and build that were chosen", async () => {
    const w = await mountDialog();
    await w.get("#worktree-branch").setValue("topic");
    await w.get("#worktree-base").setValue("develop");
    await w.get('[data-testid="worktree-db"]').setValue("clone-main");
    await w.get('[data-testid="worktree-build"]').setValue("worker:vite");
    await submit(w);
    expect(mocks.worktreeAdd).toHaveBeenCalledWith({
      site: "shop",
      branch: "topic",
      base: "develop",
      db: "clone-main",
      build: "worker:vite",
      wait: false,
    });
  });

  it("offers copies of other worktrees and only the site's own processes", async () => {
    const w = await mountDialog();
    expect(dbValues(w)).toContain("clone-other");
    expect(dbValues(w).filter((v) => v === "clone-main")).toHaveLength(1);
    const builds = w.findAll('[data-testid="worktree-build"] option').map((o) => o.attributes("value"));
    expect(builds).toContain("worker:vite");
    expect(builds).not.toContain("worker:queue");
  });

  it("offers reuse and reset, and no conflicting mode, when a kept database matches", async () => {
    const w = await mountDialog();
    await w.get('[data-testid="worktree-db"]').setValue("empty");
    expect(w.find('[data-testid="worktree-kept"]').exists()).toBe(false);
    await w.get("#worktree-branch").setValue("feature/x");
    await flushPromises();
    expect(w.get('[data-testid="worktree-kept"]').text()).toContain("shop_feature_x");
    expect(dbValues(w)).toEqual(["unset", "share", "reuse", "reset"]);
    await w.get('[data-testid="worktree-db"]').setValue("reuse");
    await submit(w);
    expect(mocks.worktreeAdd.mock.calls[0]?.[0]).toMatchObject({ db: "reuse" });
  });

  it("returns to the form with reuse and reset when the daemon refuses over a kept database", async () => {
    mocks.listWorktrees.mockRejectedValue(new Error("offline"));
    mocks.worktreeAdd.mockRejectedValue(new IpcError("would replace it", "database_kept"));
    const w = await mountDialog();
    await w.get("#worktree-branch").setValue("topic");
    await w.get('[data-testid="worktree-db"]').setValue("empty");
    await submit(w);
    expect(w.get('[data-testid="worktree-error"]').text()).toBe("would replace it");
    expect(dbValues(w)).toEqual(["unset", "share", "reuse", "reset"]);
    expect(w.get<HTMLInputElement>("#worktree-branch").element.value).toBe("topic");
  });

  it("opens the new site once it is ready", async () => {
    const w = await mountDialog({ sites: [SHOP, worktreeSite("ready")] });
    await w.get("#worktree-branch").setValue("feature/x");
    await submit(w);
    expect(w.get('[data-testid="ns-done"]').text()).toContain("feature-x.shop.test");
    const open = w.findAll("button").find((b) => b.text().includes("Open site"));
    await open?.trigger("click");
    expect(mocks.openInBrowser).toHaveBeenCalledWith("https://feature-x.shop.test");
  });

  it("sets up a worktree with no options and shows its progress", async () => {
    mocks.jobStatus.mockResolvedValue({
      log: ["composer failed"],
      next_cursor: 1,
      phase: "Installing dependencies",
      state: "failed",
      error: "exit 1",
    });
    const target = worktreeSite("needs_setup");
    const w = await mountDialog({ site: null, setup: target, sites: [SHOP, target] });
    expect(mocks.worktreeSetup).toHaveBeenCalledWith("/code/shop/shop-feature-x");
    expect(w.find('[data-testid="worktree-form"]').exists()).toBe(false);
    expect(w.find('[data-phase="Creating worktree"]').exists()).toBe(false);
    expect(w.text()).toContain("exit 1");
    expect(w.text()).toContain("Use Set up on it to carry on.");
  });

  it("finds the site it set up after its branch changed", async () => {
    const target = worktreeSite("needs_setup");
    const renamed = worktreeSite("ready");
    if (renamed.worktree) renamed.worktree.branch = "renamed";
    const twin = { ...target, name: "twin", document_root: "/code/twin", primary_domain: "twin.test" };
    const w = await mountDialog({ site: null, setup: target, sites: [SHOP, twin, renamed] });
    expect(w.get('[data-testid="ns-done"]').text()).toContain("feature-x.shop.test");
  });

  it("shows the running job again when it is reopened", async () => {
    mocks.jobStatus.mockResolvedValue({
      log: [],
      next_cursor: 0,
      phase: "Building",
      state: "running",
      error: null,
    });
    const w = await mountDialog();
    await w.get("#worktree-branch").setValue("topic");
    await submit(w);
    await w.setProps({ open: false });
    await w.setProps({ open: true });
    await flushPromises();
    expect(w.find('[data-phase="Building"]').exists()).toBe(true);
    expect(mocks.worktreeAdd).toHaveBeenCalledTimes(1);
  });
});
