import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The repository root. */
export const ROOT = fileURLToPath(new URL("../../", import.meta.url));

/** Placeholder values for a catalog or Fluent message. */
export type Params = Record<string, string | number>;

/** A Fluent message lookup for one `.ftl` file in one language. */
export type Ftl = (key: string, params?: Params) => string;

type Catalog = { [key: string]: string | Catalog };

const catalogs = new Map<string, Catalog>();

/** The GUI's vue-i18n catalog for `lang`, read once and cached. */
export function catalog(lang: string): Catalog {
  let cached = catalogs.get(lang);
  if (!cached) {
    cached = JSON.parse(readFileSync(join(ROOT, "apps/yerd-gui/src/i18n/locales", `${lang}.json`), "utf8")) as Catalog;
    catalogs.set(lang, cached);
  }
  return cached;
}

/** The GUI's own string for `key` in `lang`, with `{name}` placeholders filled from `params`. */
export function L(lang: string, key: string, params: Params = {}): string {
  const value = key.split(".").reduce<string | Catalog | undefined>(
    (node, part) => (node && typeof node === "object" ? node[part] : undefined),
    catalog(lang),
  );
  if (typeof value !== "string") throw new Error(`missing catalog key ${key} (${lang})`);
  return value.replaceAll(/\{(\w+)\}/g, (match, name: string) => (name in params ? String(params[name]) : match));
}

/** A regex matching the catalog string for `key` with every placeholder as a wildcard. */
export function Lre(lang: string, key: string): RegExp {
  const escaped = L(lang, key).replaceAll(/[.*+?^$()|[\]\\]/g, String.raw`\$&`);
  return new RegExp(escaped.replaceAll(/\\?\{\w+\\?\}/g, ".+"));
}

/** The daemon's Fluent messages from `file` in `lang`, for mocked daemon text the real daemon would localise. */
export function loadFtl(lang: string, file: string): Ftl {
  const text = readFileSync(join(ROOT, "crates/yerd-i18n/locales", lang, `${file}.ftl`), "utf8");
  const messages = new Map<string, string>();
  for (const line of text.split("\n")) {
    const m = /^([a-z][\w-]*) = (.*)$/.exec(line);
    if (m) messages.set(m[1], m[2]);
  }
  return (key, params = {}) => {
    const message = messages.get(key);
    if (message === undefined) throw new Error(`missing ftl key ${key} (${lang})`);
    return message.replaceAll(/\{ \$(\w+) \}/g, (all, name: string) => (name in params ? String(params[name]) : all));
  };
}
