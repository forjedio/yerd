import { afterEach, describe, expect, it, vi } from "vitest";
import { createI18n } from "vue-i18n";

import { currentLanguage, frPlural, i18n, initLanguage, parseLanguage, setLocale, t } from "./index";

afterEach(() => {
  setLocale("en");
});

describe("frPlural", () => {
  it("treats 0 and 1 as singular for two-form messages", () => {
    expect([0, 1, 2, 5].map((n) => frPlural(n, 2))).toEqual([0, 0, 1, 1]);
    expect([0, 1, 2, 7].map((n) => frPlural(n, 3))).toEqual([0, 1, 2, 2]);
  });

  it("makes vue-i18n pick the French singular for 0", () => {
    const local = createI18n({
      legacy: false,
      locale: "fr",
      messages: { fr: { sites: "{n} site | {n} sites" }, en: { sites: "{n} site | {n} sites" } },
      pluralRules: { fr: frPlural },
    });
    expect(local.global.t("sites", { n: 0 }, 0)).toBe("0 site");
    expect(local.global.t("sites", { n: 2 }, 2)).toBe("2 sites");
    local.global.locale.value = "en";
    expect(local.global.t("sites", { n: 0 }, 0)).toBe("0 sites");
  });
});

describe("language state", () => {
  it("parses only shipped languages", () => {
    expect(["en", "fr", "es", "nl", "de", "zh", "it", "", null, undefined].map(parseLanguage)).toEqual([
      "en",
      "fr",
      "es",
      "nl",
      "de",
      "zh",
      "en",
      "en",
      "en",
      "en",
    ]);
  });

  it("switches the global composer and the document language", () => {
    setLocale("es");
    expect(currentLanguage()).toBe("es");
    expect(i18n.global.locale.value).toBe("es");
    expect(document.documentElement.lang).toBe("es");
    expect(t("settings.language.label")).toBe("Idioma");
  });

  it("adopts the bridge language, then follows change events", async () => {
    let apply: ((code: string) => void) | undefined;
    await initLanguage(
      async () => "fr",
      async (cb) => {
        apply = cb;
      },
    );
    expect(currentLanguage()).toBe("fr");
    apply?.("es");
    expect(currentLanguage()).toBe("es");
  });

  it("subscribes before fetching so no change is lost", async () => {
    const order: string[] = [];
    await initLanguage(
      async () => {
        order.push("fetch");
        return "fr";
      },
      async () => {
        order.push("subscribe");
      },
    );
    expect(order).toEqual(["subscribe", "fetch"]);
  });

  it("keeps a change that lands while the fetch is in flight", async () => {
    let apply: ((code: string) => void) | undefined;
    await initLanguage(
      async () => {
        apply?.("es");
        return "fr";
      },
      async (cb) => {
        apply = cb;
      },
    );
    expect(currentLanguage()).toBe("es");
  });

  it("stays English when the bridge is unavailable", async () => {
    const subscribe = vi.fn(async () => {
      throw new Error("no bridge");
    });
    await initLanguage(async () => {
      throw new Error("no bridge");
    }, subscribe);
    expect(currentLanguage()).toBe("en");
    expect(subscribe).toHaveBeenCalled();
  });
});
