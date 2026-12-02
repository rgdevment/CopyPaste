export const REFERENCE = "en";

// the codes a requested locale may be spelled as, best first: zh-TW also means zh-Hant-TW
export function candidates(asked: string): string[] {
  let locale: Intl.Locale;
  try {
    locale = new Intl.Locale(asked.trim().replaceAll("_", "-"));
  } catch {
    return [];
  }
  const { language, script, region } = locale;
  const likely = locale.maximize().script;
  const spelled = (...parts: (string | undefined)[]) => parts.filter(Boolean).join("-");
  const all = script
    ? [spelled(language, script, region), spelled(language, script), language]
    : [
        spelled(language, region),
        spelled(language, likely, region),
        spelled(language, likely),
        language,
      ];
  return [...new Set(all)];
}

export function resolveIn(asked: string | null | undefined, available: readonly string[]): string {
  const folders = new Map(available.map((code) => [code.toLowerCase(), code]));
  for (const one of candidates(asked ?? "")) {
    const found = folders.get(one.toLowerCase());
    if (found) {
      return found;
    }
  }
  return REFERENCE;
}

// regional → base → en: zh-Hant-HK looks in zh-Hant-HK, zh-Hant, zh and then en
export function fallbacksOf(code: string): string[] {
  const parts = code.split("-");
  const chain = parts.slice(1).map((_, at) => parts.slice(0, parts.length - 1 - at).join("-"));
  return [...chain, REFERENCE].filter((one) => one.toLowerCase() !== code.toLowerCase());
}
