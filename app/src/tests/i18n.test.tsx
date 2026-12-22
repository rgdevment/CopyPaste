import { render, screen } from "@testing-library/react";
import i18next from "i18next";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Kept } from "../core";
import { languages } from "../languages";
import { adopt, currentLanguage, items, resolved, t } from "../locales";
import { candidates, fallbacksOf, resolveIn } from "../resolve";
import General from "../ui/General";

describe("the fallback to English", () => {
  it("looks in the region, then the base, then English", () => {
    expect(fallbacksOf("zh-Hant-HK")).toEqual(["zh-Hant", "zh", "en"]);
    expect(fallbacksOf("zh-Hant")).toEqual(["zh", "en"]);
    expect(fallbacksOf("pt-BR")).toEqual(["pt", "en"]);
    expect(fallbacksOf("es")).toEqual(["en"]);
    expect(fallbacksOf("en")).toEqual([]);
  });

  it("serves a key a regional language lacks from its base, and then from English", async () => {
    const instance = i18next.createInstance();
    await instance.init({
      lng: "zh-Hant-HK",
      fallbackLng: fallbacksOf,
      load: "currentOnly",
      defaultNS: "common",
      ns: ["common"],
      keySeparator: false,
      nsSeparator: false,
      initAsync: false,
      resources: {
        en: { common: { both: "EN both", base: "EN base", only: "EN only" } },
        zh: { common: { base: "ZH base" } },
        "zh-Hant": { common: { both: "HANT both" } },
        "zh-Hant-HK": { common: { both: "HK both" } },
      },
    });
    expect(instance.t("both")).toBe("HK both");
    expect(instance.t("base")).toBe("ZH base");
    expect(instance.t("only")).toBe("EN only");
  });

  it("speaks English when the language is not one of ours", () => {
    adopt("pt-BR");
    expect(t("railGeneral")).toBe("General");
    expect(currentLanguage()).toBe("en");
  });
});

describe("detecting the language", () => {
  afterEach(() => adopt("es"));

  it("uses Simplified Chinese for the Simplified scripts and regions", () => {
    for (const locale of ["zh", "zh-CN", "zh-SG", "zh-MY", "zh-Hans-TW"]) {
      adopt(locale);
      expect(currentLanguage(), locale).toBe("zh-Hans");
      expect(document.documentElement.lang, locale).toBe("zh-Hans");
    }
  });

  it("uses Traditional Chinese for the Traditional scripts and regions", () => {
    for (const locale of ["zh-TW", "zh-HK", "zh-MO", "zh-Hant", "zh-Hant-CN"]) {
      adopt(locale);
      expect(currentLanguage(), locale).toBe("zh-Hant");
      expect(document.documentElement.lang, locale).toBe("zh-Hant");
    }
  });

  it("uses Spanish for any Spanish region", () => {
    adopt("es-CL");
    expect(currentLanguage()).toBe("es");
    expect(document.documentElement.lang).toBe("es");
  });

  it("uses English for what it does not know, or for nothing", () => {
    for (const locale of ["pt-BR", "", "fr"]) {
      adopt(locale);
      expect(currentLanguage(), locale).toBe("en");
      expect(document.documentElement.lang, locale).toBe("en");
    }
  });

  it("says no language for a stored locale that is not there", () => {
    expect(resolved(null)).toBe("");
    expect(resolved(undefined)).toBe("");
    expect(resolved("zh-HK")).toBe("zh-Hant");
  });

  it("spells a locale as every code it may be found under, best first", () => {
    expect(candidates("zh-TW")).toEqual(["zh-TW", "zh-Hant-TW", "zh-Hant", "zh"]);
    expect(candidates("ZH_hAnT_hK")).toEqual(["zh-Hant-HK", "zh-Hant", "zh"]);
    expect(candidates("not a locale!")).toEqual([]);
  });

  it("prefers a regional folder and lets a base folder serve its regions", () => {
    const available = ["en", "zh-Hant-HK", "pt-BR", "zh"];
    expect(resolveIn("zh-HK", available)).toBe("zh-Hant-HK");
    expect(resolveIn("zh-Hant-HK", available)).toBe("zh-Hant-HK");
    expect(resolveIn("zh-Hant-TW", available)).toBe("zh");
    expect(resolveIn("zh-SG", available)).toBe("zh");
    expect(resolveIn("pt-BR", available)).toBe("pt-BR");
    expect(resolveIn("pt-PT", available)).toBe("en");
    expect(resolveIn("pt", available)).toBe("en");
    expect(resolveIn("PT-br", available)).toBe("pt-BR");
    expect(resolveIn("de", available)).toBe("en");
    expect(resolveIn(null, available)).toBe("en");
  });
});

describe("plurals", () => {
  afterEach(() => adopt("es"));

  it("says one item and many in Spanish and English", () => {
    adopt("es");
    expect(items(1)).toBe("1 elemento");
    expect(items(3)).toBe("3 elementos");
    adopt("en");
    expect(items(1)).toBe("1 item");
    expect(items(3)).toBe("3 items");
  });

  it("says the same form for one and many in Chinese", () => {
    for (const locale of ["zh-Hans", "zh-Hant"]) {
      adopt(locale);
      expect(items(1), locale).toMatch(/^1 /);
      expect(items(3), locale).toMatch(/^3 /);
      expect(items(1).replace("1", "")).toBe(items(3).replace("3", ""));
    }
  });

  it("counts the days the history is kept", () => {
    adopt("es");
    expect(t("keepsDays", { count: 1 })).toBe("1 día");
    expect(t("keepsDays", { count: 30 })).toBe("30 días");
    adopt("en");
    expect(t("keepsDays", { count: 1 })).toBe("1 day");
    expect(t("keepsDays", { count: 30 })).toBe("30 days");
    adopt("zh-Hans");
    expect(t("keepsDays", { count: 1 })).toBe("1 天");
    expect(t("keepsDays", { count: 30 })).toBe("30 天");
  });

  it("fills named variables", () => {
    adopt("en");
    expect(t("quotaUsed", { used: "1 GB", total: "5 GB" })).toBe(
      "1 GB of 5 GB · when it is full the oldest goes",
    );
  });
});

describe("the list of languages", () => {
  const kept: Kept = {
    locale: "en",
    theme: "system",
    shortcut: "Ctrl+Alt+V",
    "hides-when-left": true,
    "keeps-days": 30,
    "images-quota-mb": 0,
  } as Kept;

  afterEach(() => adopt("es"));

  it("comes from the folders that have a meta.json, named in their own language", () => {
    expect(languages).toEqual([
      { code: "en", name: "English" },
      { code: "es", name: "Español" },
      { code: "zh-Hans", name: "简体中文" },
      { code: "zh-Hant", name: "繁體中文" },
    ]);
  });

  it("offers one option per language plus the system one", async () => {
    adopt("en");
    vi.spyOn(console, "error").mockImplementation(() => {});
    render(<General kept={kept} change={vi.fn()} />);
    const select = await screen.findByLabelText(t("tongue"));
    const options = [...select.querySelectorAll("option")];
    expect(options.map((one) => one.value)).toEqual(["", ...languages.map((one) => one.code)]);
    expect(options.slice(1).map((one) => one.textContent)).toEqual(
      languages.map((one) => one.name),
    );
    expect(options[0].textContent).toBe(t("tongueTheirs"));
    expect(select).toHaveValue("en");
  });
});
