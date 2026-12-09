import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { SiteEntry } from "@/ipc/types";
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

  it.each(["list", "table"] as const)("shows no PHP badge for a Laravel Go site (%s)", (layout) => {
    const w = mountList(layout);
    expect(w.get('[data-site="gopher"]').find('[data-testid="row-php"]').exists()).toBe(false);
  });
});
