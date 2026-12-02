import { REFERENCE, resolveIn } from "./resolve";

// every folder in locales/ that holds a meta.json is a language; adding one adds no code
const metas = import.meta.glob<{ name: string }>("../../locales/*/meta.json", {
  eager: true,
  import: "default",
});
const groups = import.meta.glob<Record<string, string>>("../../locales/*/app/*.json", {
  eager: true,
  import: "default",
});

export type Resources = Record<string, Record<string, Record<string, string>>>;

export function build(
  found: Record<string, { name: string }>,
  files: Record<string, Record<string, string>>,
) {
  const resources: Resources = {};
  for (const [path, content] of Object.entries(files)) {
    const [, code, group] = /locales\/([^/]+)\/app\/([^/]+)\.json$/.exec(path) ?? [];
    if (code && group) {
      resources[code] ??= {};
      resources[code][group] = content;
    }
  }
  const languages = Object.entries(found)
    .flatMap(([path, meta]) => {
      const code = /locales\/([^/]+)\/meta\.json$/.exec(path)?.[1];
      return code ? [{ code, name: meta.name }] : [];
    })
    .sort((a, b) => a.code.localeCompare(b.code));
  return { languages, resources };
}

const built = build(metas, groups);
export const languages: readonly { code: string; name: string }[] = built.languages;
export const resources: Resources = built.resources;
export const GROUPS = Object.keys(resources[REFERENCE] ?? {});

export function resolveLanguage(asked: string | null | undefined): string {
  return resolveIn(
    asked,
    languages.map((one) => one.code),
  );
}
