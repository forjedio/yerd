import { mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({ openWpAdmin: vi.fn() }));

vi.mock("@/ipc/client", () => ({ openInBrowser: vi.fn() }));
vi.mock("@/lib/wpAdmin", () => ({ openWpAdmin: mocks.openWpAdmin }));

import PhpVersionMenu from "@/components/sites/PhpVersionMenu.vue";
import type { SiteEntry, StatusReport } from "@/ipc/types";
import OverviewSiteRow from "./OverviewSiteRow.vue";

const REPORT = {
  tld: "test",
  default_php: "8.4",
  resolver_installed: true,
  http: { bound: 80 },
  https: { bound: 443 },
  php: [{ version: "8.3" }, { version: "8.4" }],
} as unknown as StatusReport;

function site(extra: Partial<SiteEntry> = {}): SiteEntry {
  return {
    name: "blog",
    document_root: "/srv/blog",
    php: "8.3",
    secure: true,
    kind: "linked",
    ...extra,
  } as SiteEntry;
}

function mountRow(s: SiteEntry) {
  return mount(OverviewSiteRow, {
    props: { site: s, report: REPORT, home: null, shared: false, busy: false },
  });
}

describe("OverviewSiteRow", () => {
  it("opens WP Admin from the WordPress badge", async () => {
    const s = site({ is_wordpress: true });
    const w = mountRow(s);
    const badge = w.get('[data-testid="wordpress-badge"]');
    expect(badge.element.tagName).toBe("BUTTON");
    await badge.trigger("click");
    expect(mocks.openWpAdmin).toHaveBeenCalledWith(s, REPORT);
  });

  it("ignores the second click of a double-click on the WordPress badge", async () => {
    mocks.openWpAdmin.mockClear();
    const w = mountRow(site({ is_wordpress: true }));
    const badge = w.get('[data-testid="wordpress-badge"]');
    badge.element.dispatchEvent(new MouseEvent("click", { detail: 1 }));
    badge.element.dispatchEvent(new MouseEvent("click", { detail: 2 }));
    expect(mocks.openWpAdmin).toHaveBeenCalledTimes(1);
  });

  it("offers the installed PHP versions and re-emits a pick as change-php", () => {
    const w = mountRow(site());
    const menu = w.getComponent(PhpVersionMenu);
    expect(menu.props("versions")).toEqual(["8.3", "8.4"]);
    menu.vm.$emit("select", "8.4");
    expect(w.emitted("change-php")).toEqual([["8.4"]]);
  });

  it("keeps a plain PHP pill for app sites", () => {
    const w = mountRow(site({ framework: "laravel_rust" }));
    expect(w.findComponent(PhpVersionMenu).exists()).toBe(false);
    expect(w.get('[data-testid="favourite-php"]').element.tagName).toBe("SPAN");
  });
});
