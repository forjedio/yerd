/**
 * The GUI's translations (vue-i18n, Composition API).
 *
 * English is the source language and the fallback for any missing key. The
 * daemon owns the language setting: `initLanguage` adopts the bridge's current
 * language before the first paint and then follows the bridge's
 * `language-changed` event, which fires in every window (including the dumps
 * and mails windows, which do not poll the daemon).
 *
 * Components use `$t` in templates and `useI18n()` in `<script setup>`.
 * Composables and plain TS modules use the global {@link t} exported here,
 * never `useI18n()`, because they also run outside a component setup.
 */
import { createI18n } from "vue-i18n";

import type { Language } from "@/ipc/types";

import de from "./locales/de.json";
import en from "./locales/en.json";
import es from "./locales/es.json";
import fr from "./locales/fr.json";
import nl from "./locales/nl.json";
import zh from "./locales/zh.json";

/** The shape every catalog must match: English's. */
export type MessageSchema = typeof en;

/** The event the bridge emits to every webview when the language changes. */
export const LANGUAGE_CHANGED_EVENT = "language-changed";

/** The languages the GUI ships, each labelled with its own name for itself. */
export const LANGUAGE_OPTIONS: readonly { value: Language; label: string }[] = [
  { value: "en", label: "English" },
  { value: "fr", label: "Français" },
  { value: "es", label: "Español" },
  { value: "nl", label: "Nederlands" },
  { value: "de", label: "Deutsch" },
  { value: "zh", label: "简体中文" },
];

/**
 * French plural rule for `singular | plural` messages: 0 and 1 are singular,
 * as in CLDR and the CLI's Fluent catalogs (vue-i18n's default treats 0 as
 * plural). Three-form `zero | one | many` messages keep the default choice.
 */
export function frPlural(choice: number, choicesLength: number): number {
  const n = Math.abs(choice);
  if (choicesLength === 2) return n < 2 ? 0 : 1;
  return Math.min(n, 2);
}

/** The app-wide i18n instance, installed as a plugin in `main.ts`. */
export const i18n = createI18n<[MessageSchema], Language, false>({
  legacy: false,
  locale: "en",
  fallbackLocale: "en",
  messages: { en, fr, es, nl, de, zh },
  pluralRules: { fr: frPlural },
  missingWarn: import.meta.env.DEV,
  fallbackWarn: false,
});

/** Translate a key with the global composer, for code outside components. */
export const t = i18n.global.t;

/** Narrows any string to a shipped language, falling back to English. */
export function parseLanguage(value: string | null | undefined): Language {
  return LANGUAGE_OPTIONS.find((option) => option.value === value)?.value ?? "en";
}

/** The language the GUI is rendering in. */
export function currentLanguage(): Language {
  return i18n.global.locale.value;
}

/** Switch every mounted component to `lang` immediately. */
export function setLocale(lang: Language): void {
  i18n.global.locale.value = lang;
  if (typeof document !== "undefined") document.documentElement.lang = lang;
}

/**
 * Follow the bridge's language changes, then adopt its current language. The
 * listener is registered first so a change made while the fetch is in flight
 * is not lost; a change that lands first also wins over the fetched value,
 * which may predate it. Both sources are passed in so this module stays free
 * of IPC imports; a failure leaves the GUI in English rather than blocking
 * startup.
 */
export async function initLanguage(
  fetchLanguage: () => Promise<string>,
  onLanguageChange: (apply: (code: string) => void) => Promise<unknown>,
): Promise<void> {
  let changed = false;
  await onLanguageChange((code) => {
    changed = true;
    setLocale(parseLanguage(code));
  }).catch(() => undefined);
  const fetched = await fetchLanguage().then(parseLanguage, (): Language => "en");
  if (!changed) setLocale(fetched);
}
