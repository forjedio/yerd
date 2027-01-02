import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { SiteEntry } from "@/ipc/types";
import { buildSections, OVERFLOW_LIMIT, type SiteSection } from "@/lib/sites";
import PhpVersionMenu from "./PhpVersionMenu.vue";
import SitesList from "./SitesList.vue";

function site(name: string, extra: Partial<SiteEntry> = {}): SiteEntry {
  return {
    name,
    document_root: `/Users/dev/Sites/${name}`,
    php: "8.4",
    secure: true,
    kind: "linked",
    ...extra,
  } as SiteEntry;
}

const LETTERS = "abcdefghijkl".split("");

function linkedSections(starred: string[]): SiteSection[] {
  return buildSections({
    sites: LETTERS.map((n) => site(n, { favourite: starred.includes(n) })),
    groups: { order: [], members: {} },
    parked: [],
    filtering: false,
  });
}

function mountOverflow(sections: SiteSection[], selected: string) {
  return mount(SitesList, {
    props: {
      sections,
      layout: "list",
      selected,
      tld: "test",
      defaultPhp: "8.4",
      phpVersions: ["8.4"],
      home: "/Users/dev",
      nodeVersions: {},
      filtering: false,
      busy: () => false,
      groupBusy: null,
      groupOrder: [],
    },
  });
}

function moreLine(w: ReturnType<typeof mountOverflow>) {
  return w.findAll("button").find((b) => b.text().startsWith("+ "));
}

function mountList(layout: "list" | "table") {
  return mount(SitesList, {
    props: {
      sections: [
        {
          key: ":linked",
          kind: "linked",
          label: "Linked",
          sites: [
            site("shop", { framework: "laravel" }),
            site("storefront", { framework: "laravel_rust" }),
            site("gopher", { framework: "laravel_go" }),
          ],
        },
      ],
      layout,
      selected: null,
      tld: "test",
      defaultPhp: "8.4",
      phpVersions: ["8.3", "8.4"],
      home: "/Users/dev",
      nodeVersions: {},
      filtering: false,
      busy: () => false,
      groupBusy: null,
      groupOrder: [],
    },
  });
}

describe("SitesList", () => {
  it.each(["list", "table"] as const)("shows a worktree's branch and state under its parent (%s)", (layout) => {
    const sections = buildSections({
      sites: [
        site("shop"),
        site("shop-x", {
          worktree: { parent: "shop", branch: "feature/x", state: "failed", created_by_yerd: true },
        }),
      ],
      groups: { order: [], members: {} },
      parked: [],
      filtering: false,
    });
    const w = mount(SitesList, { props: { ...mountList(layout).props(), sections } });
    expect(w.findAll("[data-site]").map((r) => r.attributes("data-site"))).toEqual(["shop", "shop-x"]);
    const line = w.get('[data-site="shop-x"] [data-testid="row-worktree"]');
    expect(line.text()).toContain("feature/x");
    expect(line.text()).toContain("Setup failed");
    expect(w.get('[data-site="shop-x"]').html()).toMatch(layout === "list" ? /pl-7/ : /pl-5/);
    expect(w.find('[data-site="shop"] [data-testid="row-worktree"]').exists()).toBe(false);
  });

  it.each(["list", "table"] as const)("shows no PHP badge for a Laravel Rust site (%s)", (layout) => {
    const w = mountList(layout);
    expect(w.get('[data-site="shop"]').find('[data-testid="row-php"]').text()).toBe("8.4");
    expect(w.get('[data-site="storefront"]').find('[data-testid="row-php"]').exists()).toBe(false);
  });

  it.each(["list", "table"] as const)("emits changePhp from a row's PHP pill (%s)", async (layout) => {
    const w = mountList(layout);
    const menu = w.getComponent(PhpVersionMenu);
    expect(menu.props("versions")).toEqual(["8.3", "8.4"]);
    menu.vm.$emit("select", "8.3");
    expect(w.emitted("changePhp")).toEqual([["shop", "8.3"]]);
    expect(w.emitted("select")).toBeUndefined();
  });

  it.each(["list", "table"] as const)("keeps keys on a PHP pill away from the list (%s)", async (layout) => {
    const w = mountList(layout);
    await w.setProps({ selected: "shop" });
    const pill = w.get('[data-site="shop"] [data-testid="row-php"]');
    await pill.trigger("keydown", { key: "Enter" });
    await pill.trigger("keydown", { key: "ArrowDown" });
    expect(w.emitted("open")).toBeUndefined();
    expect(w.emitted("select")).toBeUndefined();
    await w.get('[data-testid="sites-list"]').trigger("keydown", { key: "Enter" });
    expect(w.emitted("open")).toEqual([["shop"]]);
  });

  it.each(["list", "table"] as const)("tags a site another tool has settings for (%s)", async (layout) => {
    const w = mountList(layout);
    expect(w.find('[data-testid="row-import"]').exists()).toBe(false);
    await w.setProps({ importable: { shop: ["herd", "lerd"] } });
    const tag = w.get('[data-site="shop"] [data-testid="row-import"]');
    expect(tag.attributes("title")).toContain("Herd, Lerd");
    expect(w.get('[data-site="gopher"]').find('[data-testid="row-import"]').exists()).toBe(false);
  });

  it.each(["list", "table"] as const)("shows no PHP badge for a Laravel Go site (%s)", (layout) => {
    const w = mountList(layout);
    expect(w.get('[data-site="gopher"]').find('[data-testid="row-php"]').exists()).toBe(false);
  });

  it("expands the overflow when a star toggle pushes the visible selection behind it", async () => {
    expect(LETTERS).toHaveLength(OVERFLOW_LIMIT + 2);
    const w = mountOverflow(linkedSections(["k"]), "k");
    expect(w.find('[data-site="k"]').exists()).toBe(true);
    expect(moreLine(w)?.text()).toContain("+ 2 more");
    await w.setProps({ sections: linkedSections([]) });
    expect(w.find('[data-site="k"]').exists()).toBe(true);
    expect(moreLine(w)).toBeUndefined();
  });

  it("leaves a selection that was already hidden behind the overflow", async () => {
    const w = mountOverflow(linkedSections([]), "k");
    expect(w.find('[data-site="k"]').exists()).toBe(false);
    await w.setProps({ sections: linkedSections(["a"]) });
    expect(w.find('[data-site="k"]').exists()).toBe(false);
    expect(moreLine(w)?.text()).toContain("+ 2 more");
  });
});
