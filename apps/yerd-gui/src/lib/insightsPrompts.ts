/**
 * Prompts for an AI coding agent, built from Insights issues: one for a single
 * issue (from a request's callout or an issue row) and one listing every open
 * issue. Each names the file and line, the route, the query and the hint, and
 * asks the agent to investigate and fix only when a fix is worthwhile. Pure.
 */
import type { InsightsIssue, InsightsIssueKind, InsightsRequestDetail, InsightsRequestIssue } from "@/ipc/types";
import { callSite, formatMs } from "@/lib/insights";

const KIND_NAME: Record<InsightsIssueKind, string> = {
  n_plus_one: "N+1 query",
  duplicate: "Duplicate query",
  slow_query: "Slow query",
  large_read: "Large read",
  too_many_queries: "Too many queries",
};

const KIND_EXPLAIN: Record<InsightsIssueKind, string> = {
  n_plus_one:
    "The same query runs repeatedly with different bindings, usually a relation loaded inside a loop. Eager loading or a single batched query normally fixes it.",
  duplicate:
    "The identical query (same SQL and bindings) runs more than once in a single request. Reusing the first result or caching it normally fixes it.",
  slow_query:
    "The query is slow. A missing index, an unbounded scan or fetching more columns or rows than needed are the usual causes.",
  large_read: "The query reads many rows without a limit. Pagination, chunking or a narrower query normally fixes it.",
  too_many_queries:
    "A single request runs a very large number of queries. Look for queries inside loops and data that can be loaded once.",
};

const INSTRUCTIONS =
  "Read the code at the location above and the code paths that lead to it, work out why this happens, and decide whether a fix is worthwhile. If it is, make the smallest change that resolves it and explain what you changed. If it is not (for example the behaviour is intentional or the cost is negligible), explain why and leave the code as it is.";

const ALL_INSTRUCTIONS =
  "For each item, read the file and line given and the code paths that lead to it, and decide whether a fix is needed. Fix the ones that are worth fixing with the smallest change that resolves them, leave the rest, and finish with a short summary of what you changed and why you left anything alone.";

function indent(text: string): string {
  return text
    .trim()
    .split("\n")
    .map((l) => `    ${l}`)
    .join("\n");
}

function route(method?: string, label?: string): string {
  return [method, label].filter(Boolean).join(" ");
}

function bindingsText(raw: unknown): string {
  return Array.isArray(raw) && raw.length > 0 ? JSON.stringify(raw) : "";
}

/** The prompt for one issue seen in a request's drill-in. */
export function requestIssuePrompt(detail: InsightsRequestDetail, issue: InsightsRequestIssue): string {
  const s = detail.summary;
  const first = issue.event_indices
    .map((idx) => detail.events.find((e) => e.idx === idx))
    .find((e) => e && typeof e.payload.sql === "string");
  const sql = typeof first?.payload.sql === "string" ? first.payload.sql : "";
  const bindings = bindingsText(first?.payload.bindings);
  const what = ((): string => {
    switch (issue.kind) {
      case "n_plus_one":
        return `ran ${issue.count} times with different bindings`;
      case "duplicate":
        return `ran ${issue.count} times with identical bindings`;
      case "too_many_queries":
        return `${issue.count} queries in one request`;
      default:
        return "";
    }
  })();
  const lines = [
    "Yerd Insights flagged a potential performance issue in this project that needs investigation.",
    "",
    `Issue: ${KIND_NAME[issue.kind]}${what ? `, ${what}` : ""} (${formatMs(issue.time_ms)} of a ${formatMs(s.duration_ms)} request)`,
  ];
  const where = callSite(issue.file, issue.line);
  if (where) lines.push(`Location: ${where}`);
  const handler = s.route_action ? ` (${s.route_action})` : "";
  lines.push(`Request: ${s.method} ${s.path}${handler}`);
  if (sql) {
    lines.push("Query:", indent(sql));
    if (bindings) lines.push(`Bindings: ${bindings}`);
  }
  lines.push(`About this issue: ${KIND_EXPLAIN[issue.kind]}`);
  if (issue.hint) lines.push(`Hint: ${issue.hint}`);
  lines.push("", INSTRUCTIONS);
  return lines.join("\n");
}

function issueFacts(i: InsightsIssue): string {
  const facts = [`seen ${i.occurrences}× across ${i.affected_requests} ${i.affected_requests === 1 ? "request" : "requests"}`];
  if (i.kind !== "slow_query" && i.max_in_request > 1) facts.push(`up to ${i.max_in_request}× in one request`);
  facts.push(`about ${formatMs(i.impact_ms)} in total`);
  return facts.join(", ");
}

/** The prompt for one issue from the issue list. */
export function issuePrompt(i: InsightsIssue): string {
  const lines = [
    "Yerd Insights flagged a potential performance issue in this project that needs investigation.",
    "",
    `Issue: ${KIND_NAME[i.kind]} (${issueFacts(i)})`,
  ];
  const where = callSite(i.file, i.line);
  if (where) lines.push(`Location: ${where}`);
  const r = route(i.route_method, i.route_label);
  if (r) lines.push(`Route: ${r}`);
  if (i.sql) lines.push("Query:", indent(i.sql));
  lines.push(`About this issue: ${KIND_EXPLAIN[i.kind]}`);
  if (i.hint) lines.push(`Hint: ${i.hint}`);
  lines.push("", INSTRUCTIONS);
  return lines.join("\n");
}

function issueBullet(i: InsightsIssue): string {
  const head = [KIND_NAME[i.kind], callSite(i.file, i.line) || "location unknown", route(i.route_method, i.route_label)]
    .filter(Boolean)
    .join(" · ");
  const sub = [`${issueFacts(i)}.`];
  if (i.sql) sub.push(`Query: \`${i.sql.replace(/\s+/g, " ").trim()}\``);
  if (i.hint) sub.push(`Hint: ${i.hint}`);
  return [`- ${head}`, ...sub.map((l) => `  ${l}`)].join("\n");
}

/** The prompt listing several issues, or "" when there are none. */
export function issuesPrompt(issues: readonly InsightsIssue[]): string {
  if (issues.length === 0) return "";
  const kinds = [...new Set(issues.map((i) => i.kind))];
  return [
    "Yerd Insights has identified the following potential performance issues in this project that need investigation:",
    "",
    ...issues.map(issueBullet),
    "",
    "What each kind means:",
    ...kinds.map((k) => `- ${KIND_NAME[k]}: ${KIND_EXPLAIN[k]}`),
    "",
    ALL_INSTRUCTIONS,
  ].join("\n");
}
