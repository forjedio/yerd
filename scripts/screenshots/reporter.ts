import type { FullResult, Reporter, TestCase, TestError, TestResult } from "@playwright/test/reporter";
import { existsSync, mkdirSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { LANGS, THEMES, imagePath } from "./matrix";
import { shots } from "./shots";

const REPORT_DIR = fileURLToPath(new URL("./output/report/", import.meta.url));

interface ShotRecord {
  id: string;
  lang: string;
  theme: string;
  status: TestResult["status"];
  image?: string;
  warnings: string[];
  error?: string;
}

const escape = (value: string): string =>
  value.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");

const key = (id: string, lang: string, theme: string): string => `${id}|${lang}|${theme}`;

/** The first line of each distinct error, the specific ones before Playwright's generic test timeout. */
function describeErrors(errors: TestError[]): string | undefined {
  const lines = errors.map((e) => (e.message ?? e.value ?? "").replaceAll(/\x1b\[[0-9;]*m/g, "").split("\n")[0].trim()).filter(Boolean);
  const unique = [...new Set(lines)];
  const generic = (line: string) => line.startsWith("Test timeout");
  const ordered = [...unique.filter((line) => !generic(line)), ...unique.filter(generic)];
  return ordered.length ? ordered.join(" | ") : undefined;
}

const STYLE = `
body { font: 13px system-ui, sans-serif; margin: 0; background: #f4f4f5; color: #18181b; }
nav { position: sticky; top: 0; z-index: 1; display: flex; gap: 16px; align-items: center; padding: 10px 16px; background: #fff; border-bottom: 1px solid #ddd; }
nav a { font-weight: 600; color: #2563eb; text-decoration: none; }
nav span { margin-left: auto; color: #555; }
section { padding: 8px 16px 24px; scroll-margin-top: 48px; }
h2 { margin: 16px 0 8px; }
.grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
figure { margin: 0; padding: 8px; border-radius: 8px; background: #fff; border: 1px solid #ddd; }
figure.dark { background: #18181b; color: #e4e4e7; border-color: #333; }
figure img { display: block; width: 100%; border-radius: 4px; }
figcaption { margin-top: 6px; font-weight: 600; }
.badge { display: inline-block; margin-left: 6px; padding: 0 6px; border-radius: 4px; font-size: 11px; font-weight: 500; }
.written { background: #16a34a; color: #fff; }
.failed { background: #dc2626; color: #fff; }
.idle { background: #a1a1aa; color: #fff; }
.error { margin: 4px 0 0; color: #dc2626; font-family: ui-monospace, monospace; font-size: 11px; word-break: break-word; }
.missing { padding: 40px 0; text-align: center; color: #888; }
ul { margin: 4px 0 0; padding-left: 16px; color: #d97706; font-size: 11px; }
`;

/**
 * Writes a contact sheet of every manifest shot from the images on disk, marked
 * with what this run did to each, and prints a summary of failures and warnings.
 */
export default class ContactSheetReporter implements Reporter {
  private readonly records = new Map<string, ShotRecord>();
  private warmupError?: string;
  private readonly loadErrors: string[] = [];

  onError(error: TestError): void {
    this.loadErrors.push(describeErrors([error]) ?? "unknown error");
  }

  onTestEnd(test: TestCase, result: TestResult): void {
    const { lang, theme } = test.parent.project()?.metadata ?? {};
    if (typeof lang !== "string" || typeof theme !== "string") {
      if (result.status !== "passed" && result.status !== "skipped") {
        this.warmupError = describeErrors(result.errors) ?? result.status;
      }
      return;
    }
    const annotations = [...test.annotations, ...(result.annotations ?? [])];
    const unique = (type: string) => [...new Set(annotations.filter((a) => a.type === type).map((a) => a.description ?? ""))];
    this.records.set(key(test.title, lang, theme), {
      id: test.title,
      lang,
      theme,
      status: result.status,
      image: unique("image")[0],
      warnings: unique("warning"),
      error: describeErrors(result.errors),
    });
  }

  onEnd(_result: FullResult): void {
    if (process.argv.includes("--list")) return;
    const ran = [...this.records.values()].filter((r) => r.status !== "skipped");
    const index = join(REPORT_DIR, "index.html");
    mkdirSync(REPORT_DIR, { recursive: true });
    writeFileSync(index, this.sheet(ran.length));

    const written = ran.filter((r) => r.status === "passed" && r.image);
    const failed = ran.filter((r) => r.status !== "passed");
    console.log("");
    for (const error of this.loadErrors) console.log(`Run error: ${error}`);
    if (this.warmupError) console.log(`Warm-up failed: ${this.warmupError}`);
    if (!ran.length) console.log("No shots ran.");
    console.log(`Screenshots: ${written.length} written, ${failed.length} failed`);
    for (const r of failed) console.log(`  FAILED ${r.lang}-${r.theme} ${r.id}: ${r.error ?? r.status}`);
    const warned = ran
      .filter((r) => r.warnings.length)
      .sort((a, b) => a.id.localeCompare(b.id) || `${a.lang}-${a.theme}`.localeCompare(`${b.lang}-${b.theme}`));
    if (warned.length) console.log("Warnings:");
    for (const r of warned) for (const w of r.warnings) console.log(`  ${r.lang}-${r.theme} ${r.id}: ${w}`);
    console.log(`Contact sheet: ${relative(process.cwd(), index)}`);
  }

  printsToStdio(): boolean {
    return false;
  }

  private cell(id: string, lang: string, theme: string): string {
    const record = this.records.get(key(id, lang, theme));
    const file = imagePath(lang, id, theme);
    let badge = `<span class="badge idle">not run this time</span>`;
    if (record?.status === "passed") badge = `<span class="badge written">written</span>`;
    else if (record && record.status !== "skipped") badge = `<span class="badge failed">failed</span>`;
    let image = `<div class="missing">no image on disk</div>`;
    if (existsSync(file)) {
      const src = `${relative(REPORT_DIR, file)}?v=${Math.round(statSync(file).mtimeMs)}`;
      image = `<a href="${escape(src)}"><img loading="lazy" src="${escape(src)}" alt=""></a>`;
    }
    const error = record && record.status !== "passed" && record.status !== "skipped" ? `<p class="error">${escape(record.error ?? record.status)}</p>` : "";
    const items = (record?.warnings ?? []).map((w) => `<li>${escape(w)}</li>`).join("");
    const warnings = items ? `<ul>${items}</ul>` : "";
    return `<figure class="${theme}">${image}<figcaption>${escape(id)} · ${theme}${badge}</figcaption>${error}${warnings}</figure>`;
  }

  private status(ranCount: number): string {
    if (this.loadErrors.length) return `Run error: ${escape(this.loadErrors.join(" | "))}`;
    if (this.warmupError) return `Warm-up failed: ${escape(this.warmupError)}`;
    if (ranCount) return `${ranCount} capture(s) ran this time`;
    return "No captures ran this time";
  }

  private sheet(ranCount: number): string {
    const nav = LANGS.map((lang) => `<a href="#${lang}">${lang}</a>`).join("");
    const status = this.status(ranCount);
    const sections = LANGS.map((lang) => {
      const cells = shots.flatMap((shot) => THEMES.map((theme) => this.cell(shot.id, lang, theme))).join("\n");
      return `<section id="${lang}"><h2>${lang}</h2><div class="grid">\n${cells}\n</div></section>`;
    }).join("\n");
    return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Yerd docs screenshots</title>
<style>${STYLE}</style>
<nav>${nav}<span>${status}</span></nav>
${sections}
</html>
`;
  }
}
