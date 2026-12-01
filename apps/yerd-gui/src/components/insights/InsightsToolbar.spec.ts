import { mount } from "@vue/test-utils";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { nextTick } from "vue";

import InsightsToolbar from "./InsightsToolbar.vue";
import type { InsightsBusy } from "@/composables/useInsights";
import type { SiteEntry } from "@/ipc/types";

const SITES: SiteEntry[] = [
  { name: "acme", document_root: "/srv/acme", php: "8.5", secure: true, kind: "linked", framework: "laravel" },
];

const MANY: SiteEntry[] = [
  { name: "blog", document_root: "/srv/blog", php: "8.5", secure: true, kind: "linked" },
  { name: "zeta", document_root: "/srv/zeta", php: "8.5", secure: true, kind: "linked", favourite: true },
  { name: "acme", document_root: "/srv/acme", php: "8.5", secure: true, kind: "linked" },
  { name: "budget", document_root: "/srv/budget", php: "8.5", secure: true, kind: "linked", favourite: true },
];

function render(
  recordingSites: string[],
  sites: SiteEntry[] = SITES,
  site: string | null = "acme",
  pausedSites: string[] = [],
  busy: InsightsBusy = null,
) {
  return mount(InsightsToolbar, {
    attachTo: document.body,
    props: { sites, site, tld: "test", recordingSites, pausedSites, busy },
  });
}

function tabNames(w: ReturnType<typeof render>): (string | undefined)[] {
  return w.findAll("[data-site-tab]").map((t) => t.attributes("data-site-tab"));
}

async function openPicker(w: ReturnType<typeof render>): Promise<void> {
  await w.get('[data-testid="site-picker"]').trigger("click");
  await nextTick();
  await nextTick();
}

function visibleSites(): (string | undefined)[] {
  return [...document.body.querySelectorAll<HTMLElement>("[data-site]")]
    .filter((el) => el.style.display !== "none")
    .map((el) => el.dataset.site);
}

function bodyEl<E extends HTMLElement>(selector: string): E {
  const el = document.body.querySelector<E>(selector);
  if (!el) throw new Error(`missing ${selector}`);
  return el;
}

beforeAll(() => {
  Element.prototype.scrollIntoView ??= () => {};
});

afterEach(() => {
  document.body.innerHTML = "";
});

describe("InsightsToolbar", () => {
  it("lists favourites first, then the other sites, each by name", async () => {
    const w = render([], MANY);
    await openPicker(w);
    expect(visibleSites()).toEqual(["budget", "zeta", "acme", "blog"]);
    const labels = [...document.body.querySelectorAll("[data-group]")].map((g) => g.getAttribute("data-group"));
    expect(labels).toEqual(["favourites", "others"]);
    w.unmount();
  });

  it("shows a tab per recording or paused site, favourites first, and none for an untracked open site", () => {
    const w = render(["blog"], MANY, "zeta", ["zeta"]);
    expect(tabNames(w)).toEqual(["zeta", "blog"]);
    expect(w.get('[data-site-tab="zeta"]').attributes("aria-selected")).toBe("true");
    expect(w.get('[data-site-tab="zeta"]').attributes("title")).toContain("paused");
    expect(w.get('[data-site-tab="blog"]').attributes("aria-selected")).toBe("false");
    expect(tabNames(render(["blog"], MANY, "acme"))).toEqual(["blog"]);
  });

  it("switches site from a tab and ignores the open one", async () => {
    const w = render(["blog", "zeta"], MANY, "zeta");
    await w.get('[data-site-tab="zeta"]').trigger("click");
    await w.get('[data-site-tab="blog"]').trigger("click");
    expect(w.emitted("update:site")).toEqual([["blog"]]);
  });

  it.each([
    ["zeta", "acme"],
    ["blog", "acme"],
    ["acme", "blog"],
  ])("closing %s's tab stops it and names %s to open next", async (name, next) => {
    const w = render(["zeta", "budget", "acme", "blog"], MANY, "acme");
    await w.get(`[data-close-tab="${name}"]`).trigger("click");
    expect(w.emitted("remove")?.[0]).toEqual([name, next]);
  });

  it("offers the close button on every tab, and names no next tab for the last", async () => {
    expect(render(["blog"], MANY, "zeta", ["zeta"]).findAll("[data-close-tab]")).toHaveLength(2);
    const w = render(["blog"], MANY, "acme");
    await w.get('[data-close-tab="blog"]').trigger("click");
    expect(w.emitted("remove")?.[0]).toEqual(["blog", null]);
  });

  it("greys out sites that already have a tab", async () => {
    const w = render(["zeta"], MANY, "acme", ["blog"]);
    await openPicker(w);
    expect(bodyEl('[data-site="zeta"]').hasAttribute("data-disabled")).toBe(true);
    expect(bodyEl('[data-site="blog"]').hasAttribute("data-disabled")).toBe(true);
    expect(bodyEl('[data-site="acme"]').hasAttribute("data-disabled")).toBe(false);
    expect(document.body.querySelector('[data-site] svg.lucide-check')).toBeNull();
    bodyEl('[data-site="zeta"]').click();
    await nextTick();
    expect(w.emitted("add")).toBeUndefined();
    w.unmount();
  });

  it("disables adding and closing while any action runs", () => {
    const w = render(["acme"], SITES, "acme", [], "dismiss:00000000000000aa");
    expect(w.get('[data-testid="site-picker"]').attributes("disabled")).toBeDefined();
    expect(w.get('[data-close-tab="acme"]').attributes("disabled")).toBeDefined();
  });

  it("labels the add tab when no site is open", () => {
    const w = render([], MANY, null);
    expect(tabNames(w)).toEqual([]);
    expect(w.get('[data-testid="site-picker"]').text()).toBe("Add a site");
    expect(render(["acme"]).get('[data-testid="site-picker"]').text()).toBe("");
  });

  it("filters the sites by the search term and adds one", async () => {
    const w = render([], MANY);
    await openPicker(w);
    const input = bodyEl<HTMLInputElement>('input[aria-label="Search sites"]');
    input.value = "bu";
    input.dispatchEvent(new Event("input"));
    await nextTick();
    await nextTick();
    expect(visibleSites()).toEqual(["budget"]);
    bodyEl('[data-site="budget"]').click();
    await nextTick();
    expect(w.emitted("add")?.[0]).toEqual(["budget"]);
    w.unmount();
  });

  it.each([
    ["the default domain", undefined, "acme.test · Laravel · PHP 8.5"],
    ["the primary domain when set", "shop.acme.test", "shop.acme.test · Laravel · PHP 8.5"],
  ])("names %s, framework and PHP version on hover", (_name, primary, expected) => {
    const sites = SITES.map((s) => ({ ...s, primary_domain: primary }));
    expect(render(["acme"], sites).get('[data-site-tab="acme"]').attributes("title")).toBe(expected);
  });
});
