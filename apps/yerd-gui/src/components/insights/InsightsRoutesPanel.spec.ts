import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import InsightsRoutesPanel from "./InsightsRoutesPanel.vue";
import { overviewFixture, requestsFixture } from "./fixtures";

function render(tab: "routes" | "requests" | "queries") {
  const o = overviewFixture();
  return mount(InsightsRoutesPanel, {
    props: { routes: o.routes, queries: o.queries, slowest: requestsFixture(), tab, "onUpdate:tab": () => undefined },
  });
}

describe("InsightsRoutesPanel", () => {
  it("lists routes by default", () => {
    const w = render("routes");
    expect(w.findAll('[data-testid="route-row"]')).toHaveLength(4);
  });

  it("switches sub-tabs through the model", async () => {
    const w = render("routes");
    await w.get('[data-tab="requests"]').trigger("click");
    expect(w.emitted("update:tab")?.[0]).toEqual(["requests"]);
  });

  it("opens a slow request", async () => {
    const w = render("requests");
    await w.findAll('[data-testid="slow-row"]')[2]?.trigger("click");
    expect(w.emitted("open")?.[0]?.[0]).toMatchObject({ path: "/orders/1042" });
  });

  it("lists query fingerprints", () => {
    const w = render("queries");
    expect(w.findAll('[data-testid="query-row"]')).toHaveLength(3);
  });

  it("sorts the slowest requests by time, descending, until a header is clicked", async () => {
    const w = render("requests");
    const paths = () => w.findAll('[data-testid="slow-row"]').map((r) => r.get(".truncate").text());
    expect(paths().slice(0, 2)).toEqual(["/", "/checkout"]);
    expect(w.get('[data-sort="time"]').attributes("aria-label")).toBe("Time, sorted descending");
    expect(w.get('[data-sort="queries"]').attributes("aria-label")).toBe("Sort by queries");
    await w.get('[data-sort="queries"]').trigger("click");
    expect(paths().slice(0, 2)).toEqual(["/orders/1042", "/orders/1038"]);
    await w.get('[data-sort="queries"]').trigger("click");
    expect(paths()[0]).toBe("/");
    expect(w.get('[data-sort="queries"]').attributes("aria-label")).toBe("Queries, sorted ascending");
  });

  it.each([
    ["runs", 'select * from "order_items" where "order_id" = ?'],
    ["mean", 'select count(*) from "orders" where "status" = ? and "created_at" > ?'],
  ])("sorts queries by %s", async (key, first) => {
    const w = render("queries");
    await w.get(`[data-sort="${key}"]`).trigger("click");
    expect(w.findAll('[data-testid="query-row"]')[0]?.text()).toContain(first);
  });

  it("sorts routes by route ascending by default and flips on the Route header", async () => {
    const w = render("routes");
    const labels = () => w.findAll('[data-testid="route-row"]').map((r) => r.get(".truncate").text());
    expect(labels()).toEqual(["/cart", "/checkout", "/dashboard", "/orders/{order}"]);
    expect(w.text()).toContain("Sorted by route");
    expect(w.get('[data-sort="route"]').attributes("aria-label")).toBe("Route, sorted ascending");
    await w.get('[data-sort="route"]').trigger("click");
    expect(labels()[0]).toBe("/orders/{order}");
    await w.get('[data-sort="requests"]').trigger("click");
    expect(labels()[0]).toBe("/dashboard");
    expect(w.text()).toContain("Sorted by requests");
    await w.get('[data-sort="method"]').trigger("click");
    expect(labels()[3]).toBe("/checkout");
    await w.get('[data-sort="route"]').trigger("click");
    expect(labels()[0]).toBe("/cart");
  });

  it("sorts routes by time share, most first, and notes when the list is capped", async () => {
    const o = overviewFixture();
    const w = render("routes");
    await w.get('[data-sort="share"]').trigger("click");
    expect(w.findAll('[data-testid="route-row"]')[0]?.get(".truncate").text()).toBe("/orders/{order}");
    expect(w.text()).toContain("Sorted by time share");
    expect(w.text()).not.toContain("Top 50");
    const capped = Array.from({ length: 50 }, (_, i) => ({ ...o.routes[0]!, label: `/r${i}` }));
    await w.setProps({ routes: capped });
    expect(w.text()).toContain("Top 50 by total time · Sorted by time share");
  });

  it("shows route issues beside the route and p95 under p50", () => {
    const w = render("routes");
    const row = w.findAll('[data-testid="route-row"]')[3];
    expect(row?.findAll('[data-testid="route-issue"]').map((c) => c.text())).toEqual(["N+1"]);
    expect(row?.text()).toContain("p95 318 ms");
  });
});
