import type { Page } from "@playwright/test";
import type { Params } from "./i18n";

/** What a custom step knows about the shot it runs in. */
export interface StepContext {
  lang: string;
  theme: string;
  L: (key: string, params?: Params) => string;
  Lre: (key: string) => RegExp;
}

type CustomStep = (page: Page, ctx: StepContext, args: Record<string, unknown>) => Promise<void>;

/**
 * Procedural steps a shot calls by name with `{ custom: "<name>", args }`, for
 * flows the declarative steps cannot express.
 */
export const customSteps = {
  /** The first-run welcome journey advanced to screen `step` (1-5). */
  async welcomeJourney(page, ctx, args) {
    const step = Number(args.step ?? 1);
    if (step < 2) return;
    await page.locator("button", { hasText: ctx.L("welcome.daemon.install") }).click();
    await page.waitForTimeout(1200);
    const forward = [ctx.L("common.continue"), ctx.L("welcome.skipForNow"), ctx.L("welcome.skipForNow"), ctx.L("common.continue")];
    for (let i = 0; i < step - 1; i += 1) {
      await page.locator("button", { hasText: forward[i] }).last().click();
      await page.waitForTimeout(700);
    }
  },

  /** Select `site` in the Sites list, expanding its collapsed group first when it is hidden. */
  async revealSite(page, ctx, args) {
    const site = `[data-site="${String(args.site)}"]`;
    if (!(await page.locator(site).count())) {
      await page.locator("button", { hasText: ctx.Lre("sites.list.moreIn") }).first().click();
      await page.waitForTimeout(400);
    }
    await page.click(site);
    await page.waitForTimeout(1200);
  },
} satisfies Record<string, CustomStep>;

/** The name of a registered custom step. */
export type CustomStepName = keyof typeof customSteps;
