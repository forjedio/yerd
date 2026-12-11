#!/usr/bin/env node
// Downloads the open SonarQube issues and the security hotspots awaiting
// review for one project, and writes them to
// scripts/sonar/output/ as issues.json (full data) and issues.md (grouped by
// file, with the rule descriptions).
//
// Usage:
//   node scripts/sonar/fetch-issues.mjs [--branch <name>] [--pull-request <id>] [--out <dir>]
//
// Settings come from scripts/sonar/.env (see .env.example). Variables already
// set in the environment take precedence. Needs Node 20.12 or newer.

import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const PAGE_SIZE = 500;
const SEARCH_LIMIT = 10000;
const SEVERITY_RANK = {
  BLOCKER: 0,
  CRITICAL: 1,
  HIGH: 1,
  MAJOR: 2,
  MEDIUM: 2,
  MINOR: 3,
  LOW: 3,
  INFO: 4,
};

function fail(message) {
  console.error(`error: ${message}`);
  process.exit(1);
}

function parseArgs(argv) {
  const args = {};
  for (let i = 0; i < argv.length; i++) {
    const [flag, inline] = argv[i].split(/=(.*)/s, 2);
    const take = () => (inline === undefined ? argv[++i] : inline);
    switch (flag) {
      case "--branch":
        args.branch = take();
        break;
      case "--pull-request":
        args.pullRequest = take();
        break;
      case "--out":
        args.out = take();
        break;
      case "-h":
      case "--help":
        console.log(
          "Usage: node scripts/sonar/fetch-issues.mjs [--branch <name>] [--pull-request <id>] [--out <dir>]",
        );
        process.exit(0);
      default:
        fail(`unknown argument: ${argv[i]}`);
    }
  }
  return args;
}

function loadConfig(args) {
  const envFile = join(HERE, ".env");
  if (existsSync(envFile)) {
    if (typeof process.loadEnvFile !== "function") {
      fail("Node 20.12 or newer is needed to read .env");
    }
    process.loadEnvFile(envFile);
  }
  const host = (process.env.SONAR_HOST_URL ?? "").trim().replace(/\/+$/, "");
  const token = (process.env.SONAR_TOKEN ?? "").trim();
  const project = (process.env.SONAR_PROJECT_KEY ?? "").trim();
  const missing = [
    ["SONAR_HOST_URL", host],
    ["SONAR_TOKEN", token],
    ["SONAR_PROJECT_KEY", project],
  ]
    .filter(([, value]) => !value)
    .map(([name]) => name);
  if (missing.length > 0) {
    fail(`missing ${missing.join(", ")}: copy scripts/sonar/.env.example to scripts/sonar/.env and fill it in`);
  }
  const branch = args.branch ?? process.env.SONAR_BRANCH?.trim() ?? "";
  const pullRequest = args.pullRequest ?? process.env.SONAR_PULL_REQUEST?.trim() ?? "";
  if (branch && pullRequest) {
    fail("set a branch or a pull request, not both");
  }
  return {
    host,
    token,
    project,
    branch,
    pullRequest,
    out: resolve(args.out ?? join(HERE, "output")),
  };
}

async function sonarGet(config, path, params, { allowForbidden = false } = {}) {
  const url = new URL(`${config.host}${path}`);
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") {
      url.searchParams.set(key, String(value));
    }
  }
  const auth = Buffer.from(`${config.token}:`).toString("base64");
  let response;
  try {
    response = await fetch(url, {
      headers: { Authorization: `Basic ${auth}`, Accept: "application/json" },
    });
  } catch (error) {
    fail(`could not reach ${config.host}: ${error.cause?.message ?? error.message}`);
  }
  if (response.status === 401) {
    fail("SonarQube rejected the token (401): check SONAR_TOKEN");
  }
  if (response.status === 403 && !allowForbidden) {
    fail("the token lacks Browse permission on the project (403)");
  }
  const body = await response.text();
  if (!response.ok) {
    return { ok: false, status: response.status, body };
  }
  try {
    return { ok: true, data: JSON.parse(body) };
  } catch {
    fail(`${url.pathname} returned non-JSON; is SONAR_HOST_URL the server root?`);
  }
}

/**
 * SonarQube 10.2+ names the project filter `components`; SonarQube Cloud and
 * older servers use `componentKeys`. Try the newer name first.
 */
async function searchPage(config, page, filterName) {
  return sonarGet(config, "/api/issues/search", {
    [filterName]: config.project,
    branch: config.branch,
    pullRequest: config.pullRequest,
    resolved: "false",
    additionalFields: "rules",
    s: "FILE_LINE",
    ps: PAGE_SIZE,
    p: page,
  });
}

async function fetchIssues(config) {
  const issues = [];
  const components = new Map();
  const rules = new Map();
  let filterName = "components";
  let total = 0;
  for (let page = 1; page * PAGE_SIZE <= SEARCH_LIMIT; page++) {
    let result = await searchPage(config, page, filterName);
    if (!result.ok && result.status === 400 && page === 1 && filterName === "components") {
      filterName = "componentKeys";
      result = await searchPage(config, page, filterName);
    }
    if (!result.ok) {
      fail(`issue search failed (${result.status}): ${result.body.slice(0, 500)}`);
    }
    const data = result.data;
    total = data.paging?.total ?? data.total ?? 0;
    issues.push(...(data.issues ?? []));
    for (const component of data.components ?? []) {
      components.set(component.key, component);
    }
    for (const rule of data.rules ?? []) {
      rules.set(rule.key, rule);
    }
    console.log(`  page ${page}: ${issues.length}/${total}`);
    if (issues.length >= total || (data.issues ?? []).length === 0) {
      break;
    }
  }
  if (total > issues.length) {
    console.warn(
      `warn: SonarQube returns at most ${SEARCH_LIMIT} issues per search; ${total - issues.length} were left out`,
    );
  }
  return { issues, components, rules, total };
}

/**
 * Hotspots awaiting review. A server without the hotspots API only gets a
 * warning, so the issues still download.
 */
async function fetchHotspots(config, components) {
  const hotspots = [];
  let total = 0;
  for (let page = 1; page * PAGE_SIZE <= SEARCH_LIMIT; page++) {
    const result = await sonarGet(config, "/api/hotspots/search", {
      projectKey: config.project,
      branch: config.branch,
      pullRequest: config.pullRequest,
      status: "TO_REVIEW",
      ps: PAGE_SIZE,
      p: page,
    }, { allowForbidden: true });
    if (!result.ok) {
      const hint = result.status === 403 ? " (reading hotspots needs a User token with Browse permission, not an analysis token)" : "";
      console.warn(`warn: hotspot search failed (${result.status})${hint}, skipping hotspots: ${result.body.slice(0, 300)}`);
      return { hotspots: [], total: 0, error: `${result.status}${hint}` };
    }
    const data = result.data;
    total = data.paging?.total ?? 0;
    hotspots.push(...(data.hotspots ?? []));
    for (const component of data.components ?? []) {
      components.set(component.key, component);
    }
    console.log(`  page ${page}: ${hotspots.length}/${total}`);
    if (hotspots.length >= total || (data.hotspots ?? []).length === 0) {
      break;
    }
  }
  if (total > hotspots.length) {
    console.warn(
      `warn: SonarQube returns at most ${SEARCH_LIMIT} hotspots per search; ${total - hotspots.length} were left out`,
    );
  }
  return { hotspots, total, error: null };
}

function htmlToText(html) {
  return html
    .replaceAll(/<pre[^>]*>([\s\S]*?)<\/pre>/gi, (_, code) => "\n```\n" + code.trim() + "\n```\n")
    .replaceAll(/<code[^>]*>([\s\S]*?)<\/code>/gi, "`$1`")
    .replaceAll(/<h[1-6][^>]*>/gi, "\n#### ")
    .replaceAll(/<li[^>]*>/gi, "\n- ")
    .replaceAll(/<(br|\/p|\/h[1-6]|\/ul|\/ol|\/div)[^>]*>/gi, "\n")
    .replaceAll(/<[^>]+>/g, "")
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&quot;", '"')
    .replaceAll(/&#39;|&apos;/g, "'")
    .replaceAll("&nbsp;", " ")
    .replaceAll(/&#(\d+);/g, (_, code) => String.fromCodePoint(Number(code)))
    .replaceAll(/&#x([0-9a-f]+);/gi, (_, code) => String.fromCodePoint(Number.parseInt(code, 16)))
    .replaceAll("&amp;", "&")
    .replaceAll(/\n{3,}/g, "\n\n")
    .trim();
}

const SECTION_ORDER = ["introduction", "root_cause", "assess_the_problem", "how_to_fix", "resources"];

function sectionRank(key) {
  const index = SECTION_ORDER.indexOf(key);
  return index === -1 ? SECTION_ORDER.length : index;
}

async function fetchRuleDetails(config, ruleKeys, known) {
  const details = new Map();
  for (const key of ruleKeys) {
    const result = await sonarGet(config, "/api/rules/show", { key });
    const rule = result.ok ? result.data.rule : known.get(key) ?? { key };
    const sections = (rule.descriptionSections ?? [])
      .map((section) => ({
        key: section.key,
        text: htmlToText(section.content ?? ""),
      }))
      .sort((a, b) => sectionRank(a.key) - sectionRank(b.key));
    if (sections.length === 0 && (rule.htmlDesc || rule.mdDesc)) {
      sections.push({ key: "default", text: htmlToText(rule.htmlDesc ?? rule.mdDesc) });
    }
    details.set(key, {
      key,
      name: rule.name ?? known.get(key)?.name ?? key,
      language: rule.langName ?? rule.lang ?? known.get(key)?.langName ?? null,
      type: rule.type ?? null,
      severity: rule.severity ?? null,
      description: sections,
    });
  }
  return details;
}

function filePath(issue, components, project) {
  const component = components.get(issue.component);
  if (component?.path) {
    return component.path;
  }
  const prefix = `${project}:`;
  return issue.component?.startsWith(prefix) ? issue.component.slice(prefix.length) : issue.component;
}

function severityOf(issue) {
  const impacts = issue.impacts ?? [];
  const ranks = [issue.severity, ...impacts.map((impact) => impact.severity)]
    .filter((value) => value in SEVERITY_RANK)
    .map((value) => SEVERITY_RANK[value]);
  return ranks.length > 0 ? Math.min(...ranks) : SEVERITY_RANK.INFO;
}

function normalise(issue, components, project) {
  const range = issue.textRange;
  return {
    key: issue.key,
    rule: issue.rule,
    file: filePath(issue, components, project),
    line: issue.line ?? range?.startLine ?? null,
    endLine: range?.endLine ?? null,
    message: issue.message,
    severity: issue.severity ?? null,
    type: issue.type ?? null,
    impacts: issue.impacts ?? [],
    cleanCodeAttribute: issue.cleanCodeAttribute ?? null,
    status: issue.issueStatus ?? issue.status ?? null,
    effort: issue.effort ?? issue.debt ?? null,
    tags: issue.tags ?? [],
    created: issue.creationDate ?? null,
    updated: issue.updateDate ?? null,
    flows: (issue.flows ?? []).map((flow) =>
      (flow.locations ?? []).map((location) => ({
        file: filePath(location, components, project),
        line: location.textRange?.startLine ?? null,
        message: location.msg ?? null,
      })),
    ),
    rank: severityOf(issue),
  };
}

const PROBABILITY_RANK = { HIGH: 0, MEDIUM: 1, LOW: 2 };

function normaliseHotspot(hotspot, components, project) {
  const range = hotspot.textRange;
  return {
    key: hotspot.key,
    rule: hotspot.ruleKey ?? hotspot.rule?.key ?? null,
    file: filePath(hotspot, components, project),
    line: hotspot.line ?? range?.startLine ?? null,
    endLine: range?.endLine ?? null,
    message: hotspot.message,
    probability: hotspot.vulnerabilityProbability ?? null,
    securityCategory: hotspot.securityCategory ?? null,
    status: hotspot.status ?? null,
    created: hotspot.creationDate ?? null,
    updated: hotspot.updateDate ?? null,
    flows: (hotspot.flows ?? []).map((flow) =>
      (flow.locations ?? []).map((location) => ({
        file: filePath(location, components, project),
        line: location.textRange?.startLine ?? null,
        message: location.msg ?? null,
      })),
    ),
    rank: PROBABILITY_RANK[hotspot.vulnerabilityProbability] ?? 3,
  };
}

function label(issue) {
  const impacts = issue.impacts.map((impact) => `${impact.softwareQuality}:${impact.severity}`);
  const parts = [issue.severity, issue.type, ...impacts].filter(Boolean);
  return parts.length > 0 ? parts.join(" ") : "UNSPECIFIED";
}

function countBy(issues, pick) {
  const counts = {};
  for (const issue of issues) {
    for (const value of [pick(issue)].flat()) {
      if (value) {
        counts[value] = (counts[value] ?? 0) + 1;
      }
    }
  }
  return counts;
}

function location(item) {
  if (!item.line) {
    return "file";
  }
  return item.endLine && item.endLine !== item.line ? `L${item.line}-${item.endLine}` : `L${item.line}`;
}

function flowLine(step) {
  let line = "  - see `" + step.file + "`";
  if (step.line) {
    line += ":" + step.line;
  }
  if (step.message) {
    line += ": " + step.message;
  }
  return line;
}

function renderItem(lines, item, rules, describe) {
  const name = rules[item.rule]?.name;
  const ruleName = name && name !== item.rule ? " (" + name + ")" : "";
  const { tag, extra } = describe(item);
  lines.push(
    `- **${location(item)}** [${tag}] ${item.message}`,
    "  - rule `" + item.rule + "`" + ruleName + ", key `" + item.key + "`" + extra,
  );
  for (const step of item.flows.flat()) {
    lines.push(flowLine(step));
  }
}

function groupByFile(items) {
  const byFile = new Map();
  for (const item of items) {
    byFile.set(item.file, [...(byFile.get(item.file) ?? []), item]);
  }
  return [...byFile].sort(([a], [b]) => a.localeCompare(b));
}

function renderByFile(lines, items, rules, describe) {
  if (items.length === 0) {
    lines.push("", "None.");
    return;
  }
  for (const [file, fileItems] of groupByFile(items)) {
    lines.push("", "### `" + file + "` (" + fileItems.length + ")", "");
    for (const item of fileItems) {
      renderItem(lines, item, rules, describe);
    }
  }
}

function countTable(heading, counts) {
  if (Object.keys(counts).length === 0) {
    return [`${heading}: none.`, ""];
  }
  return [`| ${heading} | Count |`, "|---|---|", ...Object.entries(counts).map(([name, count]) => `| ${name} | ${count} |`), ""];
}

function scopeLabel(meta) {
  if (meta.branch) {
    return "branch " + meta.branch;
  }
  if (meta.pullRequest) {
    return "pull request " + meta.pullRequest;
  }
  return "main branch";
}

function countLabel(count, total) {
  return total > count ? count + " of " + total + " (search limit reached)" : String(count);
}

function hotspotsLabel(meta, hotspots) {
  if (meta.hotspotsError) {
    return "not downloaded (HTTP " + meta.hotspotsError + ")";
  }
  return countLabel(hotspots.length, meta.hotspotsTotal);
}

function renderHotspots(lines, meta, hotspots, rules) {
  if (meta.hotspotsError) {
    lines.push("", "Not downloaded, so hotspots may exist that are not listed here.");
    return;
  }
  renderByFile(lines, hotspots, rules, (hotspot) => ({
    tag: [hotspot.probability, hotspot.securityCategory].filter(Boolean).join(" ") || "HOTSPOT",
    extra: "",
  }));
}

function renderRules(lines, rules) {
  for (const rule of Object.values(rules).sort((a, b) => a.key.localeCompare(b.key))) {
    lines.push("", "### `" + rule.key + "`: " + rule.name, "");
    if (rule.language) {
      lines.push(`Language: ${rule.language}`, "");
    }
    for (const section of rule.description.filter((entry) => entry.text)) {
      lines.push(section.key === "default" ? section.text : `**${section.key}**\n\n${section.text}`, "");
    }
  }
}

function renderMarkdown(report) {
  const { meta, summary, issues, hotspots, rules } = report;
  const lines = [
    `# SonarQube issues: ${meta.project}`,
    "",
    `- Fetched: ${meta.fetchedAt}`,
    `- Server: ${meta.host}`,
    `- Scope: ${scopeLabel(meta)}`,
    `- Open issues: ${countLabel(issues.length, meta.total)}`,
    `- Security hotspots to review: ${hotspotsLabel(meta, hotspots)}`,
    "",
    "File paths are relative to the repository root. Line numbers come from the",
    "last SonarQube analysis and may have drifted if the file changed since. Each",
    "item's `key` identifies it in issues.json and in the SonarQube UI.",
    "",
    "Security hotspots are not confirmed bugs: each marks security-sensitive code",
    "to review. Read the rule's description, then either fix the code or note why",
    "it is safe.",
    "",
    "## Summary",
    "",
    ...countTable("Issue severity", summary.bySeverity),
    ...countTable("Issue type", summary.byType),
    ...(meta.hotspotsError ? [] : countTable("Hotspot probability", summary.hotspotsByProbability)),
    "## Security hotspots by file",
  ];
  renderHotspots(lines, meta, hotspots, rules);
  lines.push("", "## Issues by file");
  renderByFile(lines, issues, rules, (issue) => ({
    tag: label(issue),
    extra: issue.effort ? `, effort ${issue.effort}` : "",
  }));
  lines.push("", "## Rules");
  renderRules(lines, rules);
  return `${lines.join("\n").trimEnd()}\n`;
}

const byRankFileLine = (a, b) => a.rank - b.rank || a.file.localeCompare(b.file) || (a.line ?? 0) - (b.line ?? 0);
const withoutRank = ({ rank, ...item }) => item;

async function main() {
  const config = loadConfig(parseArgs(process.argv.slice(2)));
  console.log(`Fetching open issues for ${config.project} from ${config.host}`);
  const { issues, components, rules, total } = await fetchIssues(config);
  console.log("Fetching security hotspots to review");
  const { hotspots, total: hotspotsTotal, error: hotspotsError } = await fetchHotspots(config, components);
  const normalised = issues.map((issue) => normalise(issue, components, config.project)).sort(byRankFileLine);
  const normalisedHotspots = hotspots
    .map((hotspot) => normaliseHotspot(hotspot, components, config.project))
    .sort(byRankFileLine);
  const ruleKeys = [...new Set([...normalised, ...normalisedHotspots].map((item) => item.rule).filter(Boolean))].sort((a, b) =>
    a.localeCompare(b),
  );
  console.log(`Fetching ${ruleKeys.length} rule descriptions`);
  const ruleDetails = await fetchRuleDetails(config, ruleKeys, rules);
  const report = {
    meta: {
      project: config.project,
      host: config.host,
      branch: config.branch || null,
      pullRequest: config.pullRequest || null,
      fetchedAt: new Date().toISOString(),
      total,
      hotspotsTotal,
      hotspotsError,
    },
    summary: {
      bySeverity: countBy(normalised, (issue) => issue.severity),
      byType: countBy(normalised, (issue) => issue.type),
      byImpact: countBy(normalised, (issue) =>
        issue.impacts.map((impact) => `${impact.softwareQuality}:${impact.severity}`),
      ),
      byRule: countBy(normalised, (issue) => issue.rule),
      hotspotsByProbability: countBy(normalisedHotspots, (hotspot) => hotspot.probability),
      hotspotsByCategory: countBy(normalisedHotspots, (hotspot) => hotspot.securityCategory),
    },
    issues: normalised.map(withoutRank),
    hotspots: normalisedHotspots.map(withoutRank),
    rules: Object.fromEntries(ruleDetails),
  };
  await mkdir(config.out, { recursive: true });
  await writeFile(join(config.out, "issues.json"), `${JSON.stringify(report, null, 2)}\n`);
  await writeFile(join(config.out, "issues.md"), renderMarkdown(report));
  console.log(
    `Wrote ${normalised.length} issues and ${normalisedHotspots.length} hotspots to ${config.out}/issues.{json,md}`,
  );
}

await main();
