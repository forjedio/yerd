import { describe, expect, it } from "vitest";

import { UNTRANSLATED_PHRASES, UNTRANSLATED_TOKENS } from "./untranslated";

const sources = import.meta.glob<string>("/src/**/*.vue", {
  query: "?raw",
  import: "default",
  eager: true,
});

const TEXT_ATTRIBUTE =
  /(?<![:@#\w.-])((?:[\w-]+-)?(?:label|title|placeholder|description|tooltip|hint|heading|subtitle|message|text))="([^"]*)"/g;

const CODE_TAGS = new Set(["code", "kbd", "pre"]);

const MUSTACHE = "\u00a7";

/**
 * The `<template>` part of a single-file component, without comments. Each
 * mustache becomes one marker character so text glued to it (`grafana.{{ tld }}`)
 * still reads as a technical token.
 */
function templateOf(source: string): string {
  return source
    .replace(/<script\b[\s\S]*?<\/script>/g, "")
    .replace(/<style\b[\s\S]*?<\/style>/g, "")
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(/\{\{[\s\S]*?\}\}/g, MUSTACHE)
    .replace(/&[a-z]+;/g, " ");
}

/** Text nodes outside code-like elements, and the raw source of every tag. */
function scan(template: string): { texts: string[]; tags: string[] } {
  const texts: string[] = [];
  const tags: string[] = [];
  let codeDepth = 0;
  let i = 0;
  while (i < template.length) {
    if (template[i] !== "<") {
      const end = template.indexOf("<", i);
      const stop = end === -1 ? template.length : end;
      if (codeDepth === 0) texts.push(template.slice(i, stop));
      i = stop;
      continue;
    }
    let j = i + 1;
    let quote: string | null = null;
    while (j < template.length) {
      const c = template[j];
      if (quote) {
        if (c === quote) quote = null;
      } else if (c === '"' || c === "'") {
        quote = c;
      } else if (c === ">") {
        break;
      }
      j += 1;
    }
    const tag = template.slice(i, j + 1);
    tags.push(tag);
    const name = /^<\/?([\w-]+)/.exec(tag)?.[1]?.toLowerCase() ?? "";
    if (CODE_TAGS.has(name) && !tag.endsWith("/>")) codeDepth += tag.startsWith("</") ? -1 : 1;
    codeDepth = Math.max(codeDepth, 0);
    i = j + 1;
  }
  return { texts, tags };
}

/** Paths, URLs, hosts, versions and identifiers: never prose. */
function isTechnical(word: string): boolean {
  return /[/:_@=0-9\u00a7]/.test(word) || /\w\.\w/.test(word);
}

/** The words in `text` that would need a translation key. */
function untranslatedWords(text: string): string[] {
  if (UNTRANSLATED_PHRASES.has(text.trim())) return [];
  return text
    .split(/\s+/)
    .map((word) => word.replace(/^[([{"'«¿¡]+/, "").replace(/[)\]}"',:;!?…»]+$/, ""))
    .filter((word) => /[A-Za-z]{2,}/.test(word) && !isTechnical(word))
    .filter((word) => !UNTRANSLATED_TOKENS.has(word) && !UNTRANSLATED_TOKENS.has(word.replace(/\.$/, "")));
}

/** Every untranslated template text or static text attribute in one component. */
function leftovers(source: string): string[] {
  const { texts, tags } = scan(templateOf(source));
  const found: string[] = [];
  for (const text of texts) {
    if (untranslatedWords(text).length > 0) found.push(text.trim().replace(/\s+/g, " "));
  }
  for (const tag of tags) {
    for (const [, name, value] of tag.matchAll(TEXT_ATTRIBUTE)) {
      if (untranslatedWords(value ?? "").length > 0) found.push(`${name}="${value}"`);
    }
  }
  return found;
}

describe("leftover-literal guard", () => {
  it("flags English text and static text attributes", () => {
    expect(
      leftovers(
        `<template><p>Hello there</p><Button label="Save it" :title="t('x')" /></template><script setup>const a = "<b>no</b>";</script>`,
      ),
    ).toEqual(["Hello there", 'label="Save it"']);
  });

  it("accepts keys, product names, units, punctuation and code", () => {
    expect(
      leftovers(
        `<template><p>{{ $t('a.b') }} · PHP 8.4 · 12 ms</p><code>yerd sites</code><span title="Yerd">(.test)</span></template>`,
      ),
    ).toEqual([]);
  });

  it("finds no untranslated text in any component", () => {
    const found: string[] = [];
    for (const [file, source] of Object.entries(sources)) {
      for (const text of leftovers(source)) found.push(`${file}: ${text}`);
    }
    expect(found).toEqual([]);
    expect(Object.keys(sources).length).toBeGreaterThan(100);
  });
});
