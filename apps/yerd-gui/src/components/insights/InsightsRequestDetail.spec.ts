import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const openPath = vi.fn((_path: string) => Promise.resolve());
vi.mock("@tauri-apps/plugin-opener", () => ({ openPath: (p: string) => openPath(p), revealItemInDir: vi.fn() }));

import InsightsRequestDetail from "./InsightsRequestDetail.vue";
import { detailFixture } from "./fixtures";

const writeText = vi.fn((_text: string) => Promise.resolve());

beforeEach(() => {
  openPath.mockClear();
  writeText.mockClear();
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
});

describe("InsightsRequestDetail", () => {
  it("shows the header, breakdown and issue callout", () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    expect(w.text()).toContain("/orders/1042");
    expect(w.text()).toContain("orders.show · OrderController@show");
    expect(w.get('[data-testid="detail-status"]').text()).toBe("200");
    expect(w.get('[data-testid="detail-time"]').text()).toBe("318 ms");
    expect(w.get('[data-testid="detail-breakdown"]').text()).toContain("Database 201 ms · 52 queries");
    expect(w.get('[data-testid="issue-callout"]').text()).toContain("N+1: the same query ran 48 times");
  });

  it("collapses the N+1 run and expands it on click", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    expect(w.findAll('[data-row="group"]')).toHaveLength(1);
    expect(w.get('[data-row="group"]').text()).toContain("48× grouped");
    expect(w.findAll('[data-row="child"]')).toHaveLength(0);
    expect(w.get('[data-row="done"]').text()).toContain("200 OK · 48.2 KB · text/html");
    await w.get('[data-row="group"]').trigger("click");
    expect(w.findAll('[data-row="child"]')).toHaveLength(48);
  });

  it("gives the N+1 group a keyboard toggle button and leaves event rows inert", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    const toggle = w.get('[data-row="group"] [data-testid="group-toggle"]');
    expect(toggle.element.tagName).toBe("BUTTON");
    expect(toggle.attributes("type")).toBe("button");
    expect(toggle.attributes("aria-expanded")).toBe("false");
    await toggle.trigger("click");
    expect(w.get('[data-testid="group-toggle"]').attributes("aria-expanded")).toBe("true");
    expect(w.findAll('[data-row="child"]')).toHaveLength(48);
    const done = w.get('[data-row="done"]');
    expect(done.element.tagName).toBe("DIV");
    expect(done.attributes("aria-expanded")).toBeUndefined();
  });

  it("filters the timeline by chip", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    expect(w.text()).toContain("Timeline · 54 events");
    await w.get('[data-chip="http"]').trigger("click");
    expect(w.findAll("[data-row]").map((r) => r.attributes("data-row"))).toEqual(["event"]);
  });

  it("opens the issue's file in the editor", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    await w.get('[data-testid="open-in-editor"]').trigger("click");
    await flushPromises();
    expect(openPath).toHaveBeenCalledWith("/Users/me/Code/acme/app/Http/Controllers/OrderController.php");
  });

  it("shows one-letter tags and copies a row's query", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    const tags = w.findAll('[data-testid="row-tag"]').map((t) => t.text());
    expect(tags.slice(0, 3)).toEqual(["C", "Q", "D"]);
    expect(w.get('[data-row="group"] [data-testid="row-tag"]').attributes("aria-label")).toContain("48×");
    await w.findAll('[data-testid="copy-row"]')[1]?.trigger("click");
    await flushPromises();
    expect(writeText).toHaveBeenCalledWith('select * from "orders" where "id" = 1042');
  });

  it("copies an AI prompt for the issue", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    await w.get('[data-testid="copy-ai-prompt"]').trigger("click");
    await flushPromises();
    const prompt = writeText.mock.calls[0]?.[0] ?? "";
    expect(prompt).toContain("Location: app/Http/Controllers/OrderController.php:42");
    expect(prompt).toContain("Request: GET /orders/1042");
  });

  it("copying a group's query doesn't toggle it", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    await w.get('[data-row="group"] [data-testid="copy-row"]').trigger("click");
    await flushPromises();
    expect(w.findAll('[data-row="child"]')).toHaveLength(0);
    expect(writeText).toHaveBeenCalledWith("select * from order_items where order_id = 1000");
  });

  it("shows a single issue expanded without a toggle", () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    expect(w.findAll('[data-testid="issue-box"]')).toHaveLength(1);
    expect(w.find('[data-testid="issue-box-toggle"]').exists()).toBe(false);
    expect(w.findAll('[data-testid="issue-callout"]')).toHaveLength(1);
  });

  it("groups several issues into one collapsed box that expands to each with its own actions", async () => {
    const detail = detailFixture();
    const first = detail.issues[0]!;
    detail.issues = [
      first,
      { kind: "duplicate", key: "0000000000000002", event_indices: [1], count: 2, time_ms: 0.3, file: "/x/Discount.php", line: 104, hint: "" },
      { kind: "duplicate", key: "0000000000000003", event_indices: [61], count: 2, time_ms: 0.1, hint: "" },
    ];
    const w = mount(InsightsRequestDetail, { props: { detail } });
    expect(w.findAll('[data-testid="issue-box"]')).toHaveLength(1);
    const toggle = w.get('[data-testid="issue-box-toggle"]');
    expect(toggle.text()).toContain("3 issues identified");
    expect(toggle.text()).toContain("N+1 · Duplicate ×2");
    expect(toggle.attributes("aria-expanded")).toBe("false");
    expect(w.findAll('[data-testid="issue-callout"]')).toHaveLength(0);
    await toggle.trigger("click");
    expect(w.findAll('[data-testid="issue-callout"]')).toHaveLength(3);
    expect(w.findAll('[data-testid="dismiss-issue"]')).toHaveLength(3);
    expect(w.findAll('[data-testid="open-in-editor"]')).toHaveLength(2);
    await w.findAll('[data-testid="dismiss-issue"]')[2]?.trigger("click");
    expect(w.emitted("dismiss")?.[0]).toEqual(["0000000000000003", true]);
    await w.setProps({ detail: { ...detail, summary: { ...detail.summary, id: "c".repeat(32) } } });
    expect(w.findAll('[data-testid="issue-callout"]')).toHaveLength(0);
  });

  it("dismisses an issue from its callout and restores it from the note", async () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    await w.get('[data-testid="dismiss-issue"]').trigger("click");
    expect(w.emitted("dismiss")?.[0]).toEqual(["0000000000000001", true]);
    const detail = detailFixture();
    await w.setProps({ detail: { ...detail, issues: detail.issues.map((i) => ({ ...i, dismissed: true })) } });
    expect(w.find('[data-testid="issue-callout"]').exists()).toBe(false);
    expect(w.get('[data-testid="dismissed-callout"]').text()).toContain("Dismissed: N+1");
    await w.get('[data-testid="restore-issue"]').trigger("click");
    expect(w.emitted("dismiss")?.[1]).toEqual(["0000000000000001", false]);
  });

  it("groups the timeline under its Laravel phases, in order, on PHP time", async () => {
    const base = detailFixture();
    const detail = {
      ...base,
      summary: { ...base.summary, ext_duration_ms: 300 },
      lifecycle: { booted_us: 24_000, controller_us: 32_000, handled_us: 290_000 },
    };
    const w = mount(InsightsRequestDetail, { props: { detail } });
    const seq = () =>
      w.findAll("[data-row]").map((r) => (r.attributes("data-row") === "phase" ? `phase:${r.attributes("data-phase")}` : r.attributes("data-row")));
    expect(seq()).toEqual([
      "phase:boot",
      "event",
      "event",
      "event",
      "group",
      "phase:middleware",
      "group",
      "phase:controller",
      "group",
      "event",
      "event",
      "event",
      "phase:terminate",
      "done",
    ]);
    expect(w.get('[data-phase="boot"]').text()).toContain("Boot");
    expect(w.get('[data-phase="boot"]').text()).toContain("4 events");
    expect(w.get('[data-phase="middleware"]').text()).toContain("3 events");
    expect(w.findAll('[data-row="group"]').map((g) => g.text())).toEqual([
      expect.stringContaining("1× grouped"),
      expect.stringContaining("3× grouped"),
      expect.stringContaining("44× grouped"),
    ]);
    expect(w.get('[data-phase="middleware"]').text()).toContain("8 ms");
    expect(w.get('[data-phase="controller"]').findAll('[data-marker="phase"]')).toHaveLength(1);
    expect(w.get('[data-row="done"]').text()).toContain("300");
  });

  it("collapses and expands a phase, keeping the response row visible", async () => {
    const base = detailFixture();
    const detail = {
      ...base,
      summary: { ...base.summary, ext_duration_ms: 300 },
      lifecycle: { booted_us: 24_000, controller_us: 32_000, handled_us: 290_000 },
    };
    const w = mount(InsightsRequestDetail, { props: { detail } });
    const controller = () => w.get('[data-phase="controller"] [data-testid="phase-toggle"]');
    expect(controller().attributes("aria-expanded")).toBe("true");
    await controller().trigger("click");
    expect(controller().attributes("aria-expanded")).toBe("false");
    expect(w.findAll('[data-row="event"]')).toHaveLength(3);
    await w.get('[data-phase="terminate"]').trigger("click");
    expect(w.find('[data-row="done"]').exists()).toBe(true);
    expect(w.find('[data-phase="terminate"] [data-testid="phase-toggle"]').exists()).toBe(false);
    await controller().trigger("click");
    expect(w.findAll('[data-row="event"]')).toHaveLength(6);
  });

  it("keeps only phases with matching rows under a chip", async () => {
    const base = detailFixture();
    const detail = { ...base, lifecycle: { booted_us: 24_000, controller_us: 32_000, handled_us: 290_000 } };
    const w = mount(InsightsRequestDetail, { props: { detail } });
    await w.get('[data-chip="http"]').trigger("click");
    expect(w.findAll("[data-row]").map((r) => r.attributes("data-phase") ?? r.attributes("data-row"))).toEqual([
      "controller",
      "event",
    ]);
  });

  it("renders no phase rows without milestones", () => {
    const w = mount(InsightsRequestDetail, { props: { detail: detailFixture() } });
    expect(w.find('[data-row="phase"]').exists()).toBe(false);
  });

  it("shows the phases for a request with milestones but no events", () => {
    const base = detailFixture();
    const detail = {
      ...base,
      summary: { ...base.summary, ext_duration_ms: 40 },
      events: [],
      issues: [],
      lifecycle: { booted_us: 20_000, handled_us: 35_000 },
    };
    const w = mount(InsightsRequestDetail, { props: { detail } });
    expect(w.find('[data-testid="timeline"]').exists()).toBe(true);
    expect(w.findAll("[data-row]").map((r) => r.attributes("data-phase") ?? r.attributes("data-row"))).toEqual([
      "boot",
      "middleware",
      "terminate",
      "done",
    ]);
    expect(w.get('[data-phase="boot"]').text()).toContain("20 ms");
  });
});
