import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  worktreeRemove: vi.fn(),
  success: vi.fn(),
  info: vi.fn(),
}));

vi.mock("@/ipc/client", () => ({
  IpcError: class IpcError extends Error {},
  worktreeRemove: mocks.worktreeRemove,
}));

vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: mocks.success, info: mocks.info, error: vi.fn() }),
}));

import type { SiteEntry, SiteWorktree } from "@/ipc/types";

import RemoveWorktreeDialog from "./RemoveWorktreeDialog.vue";

const DATABASE = { service: "mysql", name: "shop_feature_x" };

function worktree(info: Partial<SiteWorktree> = {}): SiteEntry {
  return {
    name: "shop-feature-x",
    document_root: "/Users/a/shop/shop-feature-x",
    php: "8.4",
    secure: true,
    kind: "linked",
    primary_domain: "feature-x.shop.test",
    worktree: { parent: "shop", branch: "feature/x", state: "ready", created_by_yerd: true, ...info },
  };
}

async function mountDialog(site: SiteEntry) {
  const w = mount(RemoveWorktreeDialog, {
    props: { open: false, site, tld: "test", home: "/Users/a" },
    global: { stubs: { teleport: true, DialogPortal: { template: "<div><slot /></div>" } } },
  });
  await w.setProps({ open: true });
  return w;
}

beforeEach(() => {
  Object.values(mocks).forEach((m) => m.mockReset());
  mocks.worktreeRemove.mockResolvedValue({ database: { outcome: "none" } });
});

describe("RemoveWorktreeDialog", () => {
  it("keeps changes and the database by default, and warns about SQLite", async () => {
    mocks.worktreeRemove.mockResolvedValue({ database: { outcome: "kept", database: DATABASE } });
    const w = await mountDialog(worktree({ database: DATABASE }));
    expect(w.get('[data-testid="worktree-sqlite-note"]').text()).toContain("SQLite");
    await w.get('[data-testid="worktree-remove"]').trigger("click");
    await flushPromises();
    expect(mocks.worktreeRemove).toHaveBeenCalledWith("/Users/a/shop/shop-feature-x", false, false);
    expect(mocks.success).toHaveBeenCalledWith(
      "Removed feature-x.shop.test",
      "The database shop_feature_x was kept.",
    );
    expect(w.emitted("removed")).toHaveLength(1);
    expect(w.emitted("update:open")).toEqual([[false]]);
  });

  it("sends both choices when they are on", async () => {
    const w = await mountDialog(worktree({ database: DATABASE }));
    await w.get('[data-testid="worktree-discard"]').trigger("click");
    await w.get('[data-testid="worktree-drop"]').trigger("click");
    await w.get('[data-testid="worktree-remove"]').trigger("click");
    await flushPromises();
    expect(mocks.worktreeRemove).toHaveBeenCalledWith("/Users/a/shop/shop-feature-x", true, true);
  });

  it("does not offer to drop a database when the worktree has none of its own", async () => {
    const w = await mountDialog(worktree());
    expect(w.find('[data-testid="worktree-drop"]').exists()).toBe(false);
  });

  it("stays open with the refusal, so changes can be discarded", async () => {
    mocks.worktreeRemove.mockRejectedValueOnce(new Error("2 uncommitted changes"));
    const w = await mountDialog(worktree());
    await w.get('[data-testid="worktree-remove"]').trigger("click");
    await flushPromises();
    expect(w.get('[data-testid="worktree-remove-error"]').text()).toBe("2 uncommitted changes");
    expect(w.emitted("removed")).toBeUndefined();
    await w.get('[data-testid="worktree-discard"]').trigger("click");
    await w.get('[data-testid="worktree-remove"]').trigger("click");
    await flushPromises();
    expect(mocks.worktreeRemove).toHaveBeenLastCalledWith("/Users/a/shop/shop-feature-x", true, false);
  });

  it("starts with both choices off every time it opens", async () => {
    const w = await mountDialog(worktree({ database: DATABASE }));
    await w.get('[data-testid="worktree-drop"]').trigger("click");
    await w.setProps({ open: false });
    await w.setProps({ open: true });
    expect(w.get('[data-testid="worktree-drop"]').attributes("aria-checked")).toBe("false");
  });

  it("shows the daemon's warnings", async () => {
    mocks.worktreeRemove.mockResolvedValue({
      database: { outcome: "kept", database: DATABASE },
      warnings: ["the drop failed"],
    });
    const w = await mountDialog(worktree({ database: DATABASE }));
    await w.get('[data-testid="worktree-remove"]').trigger("click");
    await flushPromises();
    expect(mocks.info.mock.calls[0]?.[1]).toContain("the drop failed");
  });
});
