import { describe, expect, it } from "vitest";

import en from "./locales/en.json";

type Tree = { [key: string]: string | Tree };

const sources = import.meta.glob<string>(["/src/**/*.{vue,ts}", "!/src/**/*.{test,spec}.ts"], {
  query: "?raw",
  import: "default",
  eager: true,
});

const KEY_PATTERNS = [
  /(?<![\w$])\$?t\(\s*["']([^"'`$]+)["']/g,
  /(?<![:\w-])keypath=["']([^"']+)["']/g,
];

/** Every literal translation key used in `source`. */
function usedKeys(source: string): string[] {
  return KEY_PATTERNS.flatMap((pattern) => [...source.matchAll(pattern)].map((m) => m[1] ?? ""));
}

function resolves(key: string): boolean {
  let node: string | Tree | undefined = en as Tree;
  for (const part of key.split(".")) {
    if (typeof node !== "object" || node === null) return false;
    node = node[part];
  }
  return typeof node === "string";
}

describe("translation key usage", () => {
  it("finds the keys a component uses", () => {
    expect(
      usedKeys(
        `{{ $t('a.b') }} t("c.d") <i18n-t keypath="e.f" /> <i18n-t :keypath="v.k" /> print("no")`,
      ),
    ).toEqual(["a.b", "c.d", "e.f"]);
  });

  it("every <i18n-t> uses the global scope", () => {
    const parentScoped: string[] = [];
    for (const [file, source] of Object.entries(sources)) {
      for (const match of source.matchAll(/<i18n-t\b[^>]*>/g)) {
        if (!/\sscope="global"/.test(match[0])) parentScoped.push(`${file}: ${match[0]}`);
      }
    }
    expect(parentScoped).toEqual([]);
  });

  it("every literal key in the sources exists in the English catalog", () => {
    const missing: string[] = [];
    for (const [file, source] of Object.entries(sources)) {
      for (const key of usedKeys(source)) {
        if (!resolves(key)) missing.push(`${file}: ${key}`);
      }
    }
    expect(missing).toEqual([]);
    expect(Object.keys(sources).length).toBeGreaterThan(50);
  });
});
