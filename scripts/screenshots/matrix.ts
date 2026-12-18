import { join } from "node:path";
import { ROOT } from "./i18n";

/** Docs languages, in the order the contact sheet shows them. */
export const LANGS = ["en", "fr", "es", "de", "nl", "zh"] as const;

/** Colour themes, dark first. */
export const THEMES = ["dark", "light"] as const;

/** A docs language. */
export type Lang = (typeof LANGS)[number];

/** A colour theme. */
export type Theme = (typeof THEMES)[number];

/** Where a shot's image lives: `docs/public/images` for English, `docs/public/images/<lang>` otherwise. */
export function imagePath(lang: string, id: string, theme: string): string {
  const dir = lang === "en" ? join(ROOT, "docs/public/images") : join(ROOT, "docs/public/images", lang);
  return join(dir, `${id}-${theme}.webp`);
}
