import { describe, expect, it } from "vitest";

import { detailFixture, issuesFixture } from "@/components/insights/fixtures";
import type { InsightsIssue, InsightsRequestDetail } from "@/ipc/types";
import { issuePrompt, issuesPrompt, requestIssuePrompt } from "@/lib/insightsPrompts";

function firstIssue(): InsightsIssue {
  const i = issuesFixture()[0];
  if (!i) throw new Error("fixture");
  return i;
}

function detailIssue(d: InsightsRequestDetail) {
  const i = d.issues[0];
  if (!i) throw new Error("fixture");
  return i;
}

describe("requestIssuePrompt", () => {
  it("names the issue, project-relative location, request, query and asks for a judged fix", () => {
    const d = detailFixture();
    const p = requestIssuePrompt(d, detailIssue(d));
    expect(p).toContain("N+1 query, ran 48 times with different bindings (164 ms of a 318 ms request)");
    expect(p).toContain("Location: app/Http/Controllers/OrderController.php:42");
    expect(p).not.toContain("/Users/me");
    expect(p).toContain("Request: GET /orders/1042 (OrderController@show)");
    expect(p).toContain("Query:\n    select * from order_items where order_id = 1000");
    expect(p).toContain("Hint: eager-load with ->with('items')");
    expect(p).toContain("decide whether a fix is worthwhile");
  });

  it.each([
    { label: "bindings captured", bindings: [7, "paid"], want: 'Bindings: [7,"paid"]' },
    { label: "no bindings", bindings: [], want: null },
  ])("$label", ({ bindings, want }) => {
    const d = detailFixture();
    const issue = detailIssue(d);
    const first = d.events.find((e) => e.idx === issue.event_indices[0]);
    if (!first) throw new Error("fixture");
    first.payload.bindings = bindings;
    const p = requestIssuePrompt(d, issue);
    if (want) expect(p).toContain(want);
    else expect(p).not.toContain("Bindings:");
  });

  it("omits the query and location when the issue has neither", () => {
    const d = detailFixture();
    d.issues = [{ kind: "too_many_queries", key: "k", event_indices: [], count: 120, time_ms: 40, hint: "" }];
    const p = requestIssuePrompt(d, detailIssue(d));
    expect(p).toContain("Too many queries, 120 queries in one request");
    expect(p).not.toContain("Location:");
    expect(p).not.toContain("Query:");
    expect(p).not.toContain("Hint:");
  });
});

describe("issuePrompt", () => {
  it("summarises the issue across requests", () => {
    const p = issuePrompt(firstIssue());
    expect(p).toContain("Issue: N+1 query (seen 19776× across 412 requests, up to 48× in one request");
    expect(p).toContain("Location: app/Http/Controllers/OrderController.php:42");
    expect(p).toContain("Route: GET /orders/{order}");
    expect(p).toContain('Query:\n    select * from "order_items" where "order_id" = ?');
  });
});

describe("issuesPrompt", () => {
  it("is empty without issues", () => {
    expect(issuesPrompt([])).toBe("");
  });

  it("lists one bullet per issue with its file and line, then explains each kind once", () => {
    const issues = issuesFixture().filter((i) => !i.dismissed);
    const p = issuesPrompt(issues);
    expect(p.startsWith("Yerd Insights has identified the following potential performance issues")).toBe(true);
    expect(p.match(/^- /gm)?.length).toBe(issues.length + new Set(issues.map((i) => i.kind)).size);
    expect(p).toContain("- N+1 query · app/Http/Controllers/OrderController.php:42 · GET /orders/{order}");
    expect(p).toContain("- N+1 query · resources/views/dashboard/activity.blade.php:17 · GET /dashboard");
    expect(p.match(/^- N\+1 query: /gm)).toHaveLength(1);
    expect(p).toContain("read the file and line given");
  });
});
