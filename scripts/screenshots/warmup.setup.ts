import { test } from "@playwright/test";
import { preparePage } from "./page-setup";
import { shots } from "./shots";

/**
 * Loads every manifest route once, each as a fresh document, so Vite's on-demand
 * transforms, the route's lazy chunks and dependency optimisation (and any reload
 * it triggers) finish before parallel captures start.
 */
test("warm up the Vite dev server", async ({ page }) => {
  const routes = new Set(shots.map((shot) => shot.route));
  test.setTimeout(60_000 + routes.size * 10_000);
  await preparePage(page, { theme: "dark", lang: "en", gui: true });
  for (const route of routes) {
    await page.goto("about:blank");
    await page.goto(`/#${route}`, { waitUntil: "networkidle" });
    await page.waitForTimeout(2500);
  }
});
