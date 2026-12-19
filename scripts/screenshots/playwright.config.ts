import { defineConfig, type PlaywrightTestProject } from "@playwright/test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { ROOT } from "./i18n";
import { LANGS, THEMES, type Lang } from "./matrix";

const GUI = join(ROOT, "apps/yerd-gui");
const BASE_URL = "http://localhost:1430/";
const MAC_USER_AGENT =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Safari/537.36";
const LOCALE: Record<Lang, string> = { en: "en-US", fr: "fr-FR", es: "es-ES", de: "de-DE", nl: "nl-NL", zh: "zh-CN" };

if (!existsSync(join(GUI, "node_modules"))) {
  console.error("Run `npm ci` in apps/yerd-gui first: the screenshots use its Vite dev server.");
  process.exit(1);
}

const captures: PlaywrightTestProject[] = LANGS.flatMap((lang) =>
  THEMES.map((theme) => ({
    name: `${lang}-${theme}`,
    testMatch: /capture\.spec\.ts/,
    dependencies: ["warmup"],
    metadata: { lang, theme },
    use: { colorScheme: theme, locale: LOCALE[lang] },
  })),
);

export default defineConfig({
  fullyParallel: true,
  workers: 4,
  retries: 0,
  timeout: 90_000,
  outputDir: "output/test-results",
  reporter: [["list"], ["./reporter.ts"]],
  webServer: {
    command: "npx --no-install vite --port 1430 --strictPort",
    cwd: GUI,
    url: BASE_URL,
    reuseExistingServer: false,
    timeout: 120_000,
    stdout: "ignore",
  },
  use: {
    baseURL: BASE_URL,
    timezoneId: "Europe/London",
    actionTimeout: 15_000,
    userAgent: MAC_USER_AGENT,
    launchOptions: process.env.CHROME ? { executablePath: process.env.CHROME } : {},
  },
  projects: [{ name: "warmup", testMatch: /warmup\.setup\.ts/ }, ...captures],
});
