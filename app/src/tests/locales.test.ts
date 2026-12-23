import { afterEach, describe, expect, it } from "vitest";
import { resources } from "../languages";
import { adopt, currentLanguage, panelKeys, panelTroubleSaid, spoken, t } from "../locales";
import news from "../news.json";

describe("the language the window speaks", () => {
  afterEach(() => adopt("es"));

  it("speaks Spanish only to a locale that starts with es", () => {
    for (const locale of ["es", "es-CL", "ES-mx"]) {
      adopt(locale);
      expect(currentLanguage(), locale).toBe("es");
      expect(document.documentElement.lang).toBe("es");
    }
  });

  it("speaks English to every other locale, not only to en", () => {
    for (const locale of ["en", "en-GB", "pt-BR", "fr", "de-DE", ""]) {
      adopt(locale);
      expect(currentLanguage(), locale).toBe("en");
      expect(document.documentElement.lang).toBe("en");
    }
  });

  it("uses Simplified Chinese for Chinese system and manual locale variants", () => {
    for (const locale of [
      "zh",
      "zh-Hans",
      "zh-SG",
      "zh-Hans-CN",
      "ZH_cn",
      "zh-MY",
      "zh-Hans-TW",
      "zh-Hans-HK",
    ]) {
      adopt(locale);
      expect(currentLanguage()).toBe("zh-Hans");
      expect(document.documentElement.lang).toBe("zh-Hans");
      expect(t("railGeneral")).toBe("常规");
    }
  });

  it("uses Traditional Chinese for Taiwan, Hong Kong, Macao and Hant", () => {
    for (const locale of ["zh-TW", "zh-HK", "zh-MO", "zh-Hant", "zh-Hant-CN", "ZH_hAnT_hK"]) {
      adopt(locale);
      expect(currentLanguage()).toBe("zh-Hant");
      expect(document.documentElement.lang).toBe("zh-Hant");
      expect(t("railGeneral")).toBe("一般");
      expect(t("keysPlain")).toBe("貼上為純文字");
    }
  });

  it("uses Traditional Chinese tags and screen reader labels", () => {
    adopt("zh-HK");
    expect(panelKeys(false).find((one) => one.id === "tags")?.keys).toBe("#圖片  ·  #資料夾");
    expect(spoken("⌘⌫ →")).toBe("Command 退格 右方向鍵");
  });

  it("translates keyboard instructions and screen reader labels together", () => {
    adopt("zh-Hans");
    const bindings = panelKeys(false);
    expect(bindings.find((one) => one.id === "tags")?.keys).toBe("#图片  ·  #文件夹");
    expect(bindings.find((one) => one.id === "pin")?.does).toBe("固定或取消固定");
    expect(spoken("⌘⌫ →")).toBe("Command 退格 右方向键");
  });

  it("translates folder relocation in both Chinese scripts without losing placeholders", () => {
    adopt("zh-Hans");
    expect(t("whereMove")).toBe("移动…");
    expect(t("whereMoved")).toContain("{{path}}");
    expect(panelTroubleSaid("unreachable")).toContain("文件夹");
    adopt("zh-Hant");
    expect(t("whereMove")).toBe("移動…");
    expect(t("whereMoved")).toContain("{{path}}");
    expect(panelTroubleSaid("unreachable")).toContain("資料夾");
  });

  it("describes every shortcut in every language and interaction mode", () => {
    for (const locale of ["es", "en", "zh-Hans", "zh-Hant"]) {
      adopt(locale);
      for (const mac of [false, true]) {
        for (const oneClick of [false, true]) {
          for (const binding of panelKeys(mac, oneClick)) {
            expect(binding.does, `${locale} ${binding.id}`).toBeTypeOf("string");
            expect(binding.does.trim(), `${locale} ${binding.id}`).not.toBe("");
            expect(binding.keys.trim(), binding.id).not.toBe("");
            expect(binding.said.trim(), binding.id).not.toBe("");
          }
        }
      }
    }
    adopt("zh-Hant");
    expect(panelKeys(false).find((binding) => binding.id === "dismiss")?.does).toBe(
      "關閉開啟的選單或卡片；都沒有開啟時，關閉面板",
    );
  });
});

describe("what the panel's trouble says", () => {
  afterEach(() => adopt("es"));

  const KEYS = [
    "unstarted",
    "history-replaced",
    "history-unopened",
    "undrawn",
    "unwatched",
    "unemptied",
    "clipboard-denied",
    "stopped",
    "unsteady",
    "unanswering",
    "unreachable",
  ];

  it("gives every key the panel sends its own words in both languages", () => {
    for (const locale of ["es", "en", "zh-Hans", "zh-Hant"]) {
      adopt(locale);
      const unknown = panelTroubleSaid("no-such-trouble");
      const said = KEYS.map((key) => panelTroubleSaid(key));
      for (const [at, one] of said.entries()) {
        expect(one, KEYS[at]).not.toBe(unknown);
      }
      expect(new Set(said).size).toBe(KEYS.length);
    }
  });

  it("is said in the language the window speaks", () => {
    adopt("es");
    expect(panelTroubleSaid("stopped")).toContain("dejó de vigilar el portapapeles");
    adopt("en");
    expect(panelTroubleSaid("stopped")).toContain("stopped watching the clipboard");
  });

  it("a note that leaves copying on never claims nothing is being kept", () => {
    adopt("en");
    expect(panelTroubleSaid("history-replaced")).toContain("still being kept");
    expect(panelTroubleSaid("unemptied")).toContain("still being kept");
    expect(panelTroubleSaid("stopped")).toContain("Nothing you copy is being kept");
  });

  it("never shows a key it does not know, nor what an object inherits", () => {
    adopt("en");
    expect(panelTroubleSaid("the panel is not answering")).toContain("something went wrong");
    expect(panelTroubleSaid("toString")).toContain("something went wrong");
  });
});

describe("the Traditional Chinese wording", () => {
  afterEach(() => adopt("es"));

  const MAINLAND = [
    /應用(?!程式)/,
    /圖標/,
    /選單欄/,
    /劉海/,
    /文檔/,
    /網路連接/,
    /信息/,
    /操作系統/,
    /卸載/,
    /應用包/,
    /系統系統匣/,
    /[“”]/,
  ];

  const stray = (text: string) => MAINLAND.filter((term) => term.test(text)).map(String);

  it("says Enter for the return key to a zh-TW reader", () => {
    adopt("zh-Hant");
    expect(spoken("⏎")).toBe("Enter");
  });

  it("keeps mainland terms and curly quotes out of the Traditional dictionary", () => {
    const dictionary = Object.assign({}, ...Object.values(resources["zh-Hant"])) as Record<
      string,
      string
    >;
    for (const [key, text] of Object.entries(dictionary)) {
      expect(stray(text), key).toEqual([]);
    }
  });

  it("keeps mainland terms and curly quotes out of the Traditional news", () => {
    for (const entry of news as { version: string; zhHant?: { title: string; said: string }[] }[]) {
      for (const one of entry.zhHant ?? []) {
        expect(stray(one.title), `${entry.version} ${one.title}`).toEqual([]);
        expect(stray(one.said), `${entry.version} ${one.title}`).toEqual([]);
      }
    }
  });
});
