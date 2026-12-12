import { describe, expect, it } from "vitest";

import de from "./locales/de.json";
import en from "./locales/en.json";
import es from "./locales/es.json";
import fr from "./locales/fr.json";
import nl from "./locales/nl.json";
import zh from "./locales/zh.json";

type Tree = { [key: string]: string | Tree };

/** Every leaf of a catalog as `dotted.key -> message`. */
function flatten(tree: Tree, prefix = ""): Map<string, string> {
  const out = new Map<string, string>();
  for (const [key, value] of Object.entries(tree)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === "string") out.set(path, value);
    else for (const [k, v] of flatten(value, path)) out.set(k, v);
  }
  return out;
}

function placeholders(message: string): string[] {
  return [...message.matchAll(/\{\s*([A-Za-z0-9_]+)\s*\}/g)].map((m) => m[1] ?? "").sort();
}

function pluralForms(message: string): number {
  return message.split("|").length;
}

const english = flatten(en as Tree);
const others = {
  fr: flatten(fr as Tree),
  es: flatten(es as Tree),
  nl: flatten(nl as Tree),
  de: flatten(de as Tree),
  zh: flatten(zh as Tree),
};

describe("GUI catalogs", () => {
  for (const [lang, catalog] of Object.entries(others)) {
    it(`${lang} has exactly the English keys`, () => {
      expect([...catalog.keys()].sort()).toEqual([...english.keys()].sort());
    });

    it(`${lang} uses the same placeholders and plural forms as English`, () => {
      for (const [key, message] of english) {
        const translated = catalog.get(key) ?? "";
        expect(placeholders(translated), `${lang}: ${key}`).toEqual(placeholders(message));
        expect(pluralForms(translated), `${lang}: ${key}`).toBe(pluralForms(message));
      }
    });

    it(`${lang} has no empty messages`, () => {
      for (const [key, message] of catalog) {
        expect(message.trim(), `${lang}: ${key}`).not.toBe("");
      }
    });
  }
});
