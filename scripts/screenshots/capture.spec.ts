import { test, type Locator, type Page, type TestInfo } from "@playwright/test";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, relative } from "node:path";
import sharp from "sharp";
import { customSteps, type StepContext } from "./custom-steps";
import { L, Lre, ROOT, loadFtl, type Params } from "./i18n";
import { imagePath } from "./matrix";
import { preparePage } from "./page-setup";
import { DEFAULT_DSF, DEFAULT_VIEWPORT, NOW, shots, type Shot, type Step, type Target, type Text } from "./shots";

const ids = new Set<string>();
for (const shot of shots) {
  if (ids.has(shot.id)) throw new Error(`duplicate shot id ${shot.id}`);
  ids.add(shot.id);
}

const only = process.env.SHOT ? process.env.SHOT.split(",").map((id) => id.trim()).filter(Boolean) : null;
const unknown = only?.filter((id) => !ids.has(id)) ?? [];
if (unknown.length) throw new Error(`unknown shot id(s) in SHOT: ${unknown.join(", ")}`);

function text(lang: string, value: Text): string {
  if (typeof value === "string") return L(lang, value);
  if ("raw" in value) return value.raw;
  return L(lang, value.key, value.params);
}

/** Replaces `{t:key}` and `{t:key|name=value,...}` tokens with the quoted-safe catalog string. */
function selector(lang: string, css: string): string {
  return css.replaceAll(/\{t:([\w.]+)(?:\|([^}]*))?\}/g, (_all, key: string, rawParams?: string) => {
    const params: Params = {};
    for (const pair of rawParams ? rawParams.split(",") : []) {
      const [name, ...rest] = pair.split("=");
      params[name.trim()] = rest.join("=").trim();
    }
    return L(lang, key, params).replaceAll('"', String.raw`\"`);
  });
}

function locate(page: Page, lang: string, target: Target): Locator {
  if (typeof target === "string") return page.locator(selector(lang, target));
  let locator = page.locator(selector(lang, target.css), target.text === undefined ? {} : { hasText: text(lang, target.text) });
  if (target.visible) locator = locator.filter({ visible: true });
  if (target.nth === undefined) return locator;
  return target.nth === -1 ? locator.last() : locator.nth(target.nth);
}

type StepOf<K extends string> = Extract<Step, Record<K, unknown>>;

async function selectStep(select: Locator, step: StepOf<"select">): Promise<void> {
  let value = step.value;
  if (step.labelContains !== undefined) {
    const options = await select.locator("option").evaluateAll((os) => os.map((o) => [(o as HTMLOptionElement).value, o.textContent ?? ""]));
    value = options.find(([, label]) => label.includes(step.labelContains ?? ""))?.[0];
    if (value === undefined) throw new Error(`no option containing "${step.labelContains}"`);
  }
  if (value === undefined) throw new Error("select step needs value or labelContains");
  await select.selectOption(value);
}

async function checkStep(box: Locator): Promise<void> {
  if ((await box.getAttribute("aria-checked")) !== "true") await box.click();
}

async function scrollStep(target: Locator, step: StepOf<"scroll">): Promise<void> {
  await target.evaluate(
    (el, { block, closest }) => (closest ? el.closest(closest) : el)?.scrollIntoView({ block }),
    { block: step.block ?? "start", closest: step.closest ?? null },
  );
}

async function customStep(page: Page, ctx: StepContext, step: StepOf<"custom">): Promise<void> {
  const custom = customSteps[step.custom];
  if (!custom) throw new Error(`unknown custom step ${String(step.custom)}`);
  return custom(page, ctx, step.args ?? {});
}

async function runStep(page: Page, ctx: StepContext, step: Step): Promise<void> {
  const at = (target: Target) => locate(page, ctx.lang, target);
  if ("click" in step) return at(step.click).click();
  if ("hover" in step) return at(step.hover).hover();
  if ("fill" in step) return at(step.fill).fill(step.value);
  if ("press" in step) return step.on === undefined ? page.keyboard.press(step.press) : at(step.on).press(step.press);
  if ("focus" in step) return at(step.focus).focus();
  if ("select" in step) return selectStep(at(step.select), step);
  if ("check" in step) return checkStep(at(step.check));
  if ("scroll" in step) return scrollStep(at(step.scroll), step);
  if ("waitFor" in step) return at(step.waitFor).waitFor();
  if ("wait" in step) return page.waitForTimeout(step.wait);
  if ("clock" in step) return page.clock.setFixedTime(NOW + step.clock);
  if ("custom" in step) return customStep(page, ctx, step);
  throw new Error(`unknown step ${JSON.stringify(step)}`);
}

/** Records unmocked IPC calls and same-origin console and page errors as warnings. */
function watch(page: Page, origin: string): string[] {
  const warnings: string[] = [];
  const add = (warning: string) => {
    if (!warnings.includes(warning)) warnings.push(warning);
  };
  page.on("console", (msg) => {
    const body = msg.text();
    if (msg.type() === "debug" && body.startsWith("unmocked:")) {
      add(`unmocked IPC: ${body.slice("unmocked:".length).trim()}`);
    } else if (msg.type() === "error") {
      const url = msg.location().url;
      if (!url || url.startsWith(origin)) add(`console error: ${body}`);
    }
  });
  page.on("pageerror", (error) => add(`page error: ${error.message}`));
  return warnings;
}

async function capture(page: Page, shot: Shot, testInfo: TestInfo): Promise<void> {
  const { lang, theme } = testInfo.project.metadata as { lang: string; theme: string };
  const ctx: StepContext = {
    lang,
    theme,
    L: (key, params) => L(lang, key, params),
    Lre: (key) => Lre(lang, key),
  };
  const warnings = watch(page, new URL(String(testInfo.project.use.baseURL)).origin);
  try {
    const mock =
      typeof shot.mock === "function" ? shot.mock({ lang, L: ctx.L, ftl: (file) => loadFtl(lang, file) }) : (shot.mock ?? {});
    await preparePage(page, { theme, lang, ...mock });
    await page.clock.setFixedTime(NOW);
    await page.goto(`/#${shot.route}`, { waitUntil: "networkidle" });
    await page.waitForTimeout(2500);
    for (const step of shot.steps ?? []) await runStep(page, ctx, step);
    if (!shot.keepMouse) await page.mouse.move(0, 0);
    await page.waitForTimeout(200);
    const options = { animations: "disabled", caret: "hide" } as const;
    const png = shot.crop === "dialog" ? await page.locator('[role="dialog"]').last().screenshot(options) : await page.screenshot(options);
    const file = imagePath(lang, shot.id, theme);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, await sharp(png).webp({ quality: 90, effort: 6 }).toBuffer());
    testInfo.annotations.push({ type: "image", description: relative(ROOT, file) });
  } finally {
    for (const warning of warnings) testInfo.annotations.push({ type: "warning", description: warning });
  }
}

for (const shot of shots) {
  if (only && !only.includes(shot.id)) continue;
  test.describe(shot.id, () => {
    test.use({ viewport: shot.viewport ?? DEFAULT_VIEWPORT, deviceScaleFactor: shot.dsf ?? DEFAULT_DSF });
    test(shot.id, async ({ page }, testInfo) => {
      await capture(page, shot, testInfo);
    });
  });
}
