import { flushPromises, mount } from "@vue/test-utils";
import { ref } from "vue";
import { beforeEach, describe, expect, it, vi } from "vitest";

const migrationPlan = vi.fn();
vi.mock("@/ipc/client", () => ({
  migrationPlan: (...args: unknown[]) => migrationPlan(...args),
}));

const mac = ref(true);
vi.mock("@/composables/usePlatform", () => ({
  usePlatform: () => ({ isMac: mac }),
}));

import type { MigrationPlan, MigrationPlanSite } from "@/ipc/types";

import BulkImportDialog from "./BulkImportDialog.vue";

function planSite(overrides: Partial<MigrationPlanSite> = {}): MigrationPlanSite {
  return {
    name: "acme",
    path: "/code/acme",
    action: "link",
    project_file_exists: false,
    contents: 'php = "8.3"\n',
    ...overrides,
  };
}

function plan(overrides: Partial<MigrationPlan> = {}): MigrationPlan {
  return {
    tool: "lerd",
    source_found: true,
    parked: [{ path: "/code", already_parked: false }],
    sites: [
      planSite(),
      planSite({ name: "taken", path: "/code/taken", action: "skip", conflict: "taken is already a site", contents: undefined }),
      planSite({
        name: "worker",
        path: "/code/worker",
        processes: [
          {
            name: "queue",
            kind: "daemon",
            command: "php artisan queue:work",
            mode: "always",
            stop_signal: "term",
            stop_grace_secs: 10,
          },
        ] as MigrationPlanSite["processes"],
        processes_digest: "abc123",
      }),
    ],
    proxies: [{ name: "api", url: "http://127.0.0.1:3000", secure: true }],
    ...overrides,
  };
}

function mountDialog(initialTool: "herd" | "lerd" | "flock" | null = "lerd") {
  return mount(BulkImportDialog, {
    props: { open: true, home: null, initialTool },
    global: { stubs: { teleport: true, DialogPortal: { template: "<div><slot /></div>" } } },
  });
}

beforeEach(() => {
  mac.value = true;
  migrationPlan.mockReset().mockResolvedValue(plan());
});

describe("BulkImportDialog", () => {
  it("renders the plan's folders, sites and proxies", async () => {
    const w = mountDialog();
    await flushPromises();
    expect(migrationPlan).toHaveBeenCalledWith("lerd");
    expect(w.get('[data-testid="bulk-parked"]').text()).toContain("/code");
    expect(w.findAll('[data-testid="bulk-site"]')).toHaveLength(3);
    expect(w.get('[data-testid="bulk-proxies"]').text()).toContain("http://127.0.0.1:3000");
  });

  it("marks a conflict row and offers no details for it", async () => {
    const w = mountDialog();
    await flushPromises();
    const taken = w.get('[data-site="taken"]');
    expect(taken.attributes("data-conflict")).toBe("true");
    expect(taken.text()).toContain("taken is already a site");
    expect(taken.find('[data-testid="bulk-site-toggle"]').exists()).toBe(false);
  });

  it("sends no trust map unless the processes are allowed", async () => {
    const w = mountDialog();
    await flushPromises();
    await w.get('[data-testid="bulk-import"]').trigger("click");
    expect(w.emitted("import")?.[0]).toEqual(["lerd", {}]);
  });

  it("sends each site's digest once the processes are allowed", async () => {
    const w = mountDialog();
    await flushPromises();
    expect(w.get('[data-testid="bulk-processes"]').text()).toContain("php artisan queue:work");
    await w.get('[data-testid="bulk-allow-processes"]').trigger("click");
    await w.get('[data-testid="bulk-import"]').trigger("click");
    expect(w.emitted("import")?.[0]).toEqual(["lerd", { "/code/worker": "abc123" }]);
  });

  it("offers Herd, Valet, Lerd and Flock on macOS", async () => {
    const w = mountDialog(null);
    await flushPromises();
    const labels = w.findAll('[role="radio"]').map((r) => r.text());
    expect(labels).toEqual(["Herd", "Valet", "Lerd", "Flock"]);
  });

  it("hides Herd and Valet off macOS", async () => {
    mac.value = false;
    const w = mountDialog(null);
    await flushPromises();
    const labels = w.findAll('[role="radio"]').map((r) => r.text());
    expect(labels).toEqual(["Lerd", "Flock"]);
    expect(migrationPlan).toHaveBeenCalledWith("lerd");
  });

  it("says a link site's existing .yerd.toml will be applied", async () => {
    migrationPlan.mockResolvedValue(
      plan({
        sites: [
          planSite({ project_file_exists: true, contents: undefined }),
          planSite({
            name: "known",
            path: "/code/known",
            action: "already_site",
            project_file_exists: true,
            contents: undefined,
          }),
        ],
      }),
    );
    const w = mountDialog();
    await flushPromises();
    expect(w.get('[data-site="acme"]').text()).toContain("has .yerd.toml, it will be applied");
    expect(w.get('[data-site="known"]').text()).toContain("has .yerd.toml, left unchanged");
  });

  it("says a registry that could not be read was found, with why", async () => {
    migrationPlan.mockResolvedValue(
      plan({
        source_found: false,
        parked: [],
        sites: [],
        proxies: [],
        unmapped: [{ setting: "sites.yaml", value: "", reason: "could not be read: bad yaml" }],
      }),
    );
    const w = mountDialog();
    await flushPromises();
    expect(w.find('[data-testid="bulk-not-found"]').exists()).toBe(false);
    const unreadable = w.get('[data-testid="bulk-unreadable"]');
    expect(unreadable.text()).toContain("found on this machine but couldn't be read");
    expect(unreadable.text()).toContain("could not be read: bad yaml");
    expect(w.get('[data-testid="bulk-import"]').attributes("disabled")).toBeDefined();
  });

  it("disables Import when the tool is not set up here", async () => {
    migrationPlan.mockResolvedValue(plan({ source_found: false, parked: [], sites: [], proxies: [] }));
    const w = mountDialog();
    await flushPromises();
    expect(w.find('[data-testid="bulk-not-found"]').exists()).toBe(true);
    expect(w.get('[data-testid="bulk-import"]').attributes("disabled")).toBeDefined();
  });
});
