import { pathToFileURL } from "node:url";

export const howTo =
  "Every pull request starts from an issue. Open one, or pick one that is open, and write «Refs #123» in the description with its number; this check runs again when you save it.";

export const exemptFor = ({ association, type }) => {
  if (type === "Bot") return "a bot opened this pull request";
  if (association === "OWNER") return "the maintainer opened this pull request";
  return null;
};

const one = String.raw`(?:https://github\.com/[\w.-]+/[\w.-]+/issues/\d+|(?:[\w.-]+/[\w.-]+)?#\d+)\b`;
const refs = new RegExp(String.raw`(?<![\w-])refs?:?[ \t]+(${one}(?:(?:[ \t]*,[ \t]*(?:and[ \t]+)?|[ \t]+and[ \t]+)${one})*)`, "gi");
const closing = new RegExp(String.raw`(?<![\w-])(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?):?[ \t]+(${one})`, "gi");

const prose = (body) =>
  (body ?? "")
    .replace(/<!--[\s\S]*?(?:-->|$)/g, " ")
    .replace(/^[ \t]*(```|~~~)[\s\S]*?(?:^[ \t]*\1|$(?![\s\S]))/gm, " ")
    .replace(/`[^`\n]*`/g, " ");

const named = (text, repo) =>
  [...text.matchAll(new RegExp(one, "gi"))].map(([found]) => {
    const [, where, number] = found.match(/^(?:https:\/\/github\.com\/)?(.*?)(?:\/issues\/|#)(\d+)$/i);
    return { number: Number(number), here: !where || where.toLowerCase() === repo.toLowerCase() };
  });

const listed = (numbers) => numbers.map((number) => `#${number}`).join(", ");

export const read = (body, repo) => {
  const text = prose(body);
  const linked = [...text.matchAll(refs)].flatMap((found) => named(found[1], repo));
  return {
    numbers: [...new Set(linked.filter((issue) => issue.here).map((issue) => issue.number))].slice(0, 10),
    elsewhere: linked.some((issue) => !issue.here),
    closes: [...text.matchAll(closing)].map((found) => found[0]),
  };
};

export const verdict = ({ closes, elsewhere }, issues) => {
  if (closes.length > 0)
    return {
      passes: false,
      said: `Write «Refs» in place of the closing word in «${closes.join("», «")}»: the issue stays open until the release that ships the change.`,
    };
  const open = issues.filter((issue) => issue.state === "open");
  if (open.length > 0) return { passes: true, said: `it starts from ${listed(open.map((issue) => issue.number))}` };
  const closed = issues.filter((issue) => issue.state === "closed");
  if (closed.length > 0) return { passes: false, said: `${listed(closed.map((issue) => issue.number))} is closed. ${howTo}` };
  if (issues.length > 0) return { passes: false, said: `${listed(issues.map((issue) => issue.number))} is not an issue here. ${howTo}` };
  if (elsewhere) return { passes: false, said: `The linked issue is in another repository. ${howTo}` };
  return { passes: false, said: howTo };
};

export const stateOf = (status, answer) => {
  if (status === 404 || status === 410) return "missing";
  if (status !== 200) throw new Error(`GitHub answered ${status}`);
  return answer.pull_request ? "missing" : answer.state;
};

const api = (path) =>
  fetch(`https://api.github.com/${path}`, {
    headers: { accept: "application/vnd.github+json", authorization: `Bearer ${process.env.GITHUB_TOKEN}` },
  });

const main = async () => {
  const { GITHUB_REPOSITORY: repo, NUMBER: number, ASSOCIATION: association, AUTHOR_TYPE: type } = process.env;
  const exempt = exemptFor({ association, type });
  if (exempt) {
    console.log(`${exempt}, so it needs no issue`);
    return;
  }
  const answer = await api(`repos/${repo}/pulls/${number}`);
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
  const found = read((await answer.json()).body, repo);
  const issues = await Promise.all(
    found.numbers.map(async (issue) => {
      const got = await api(`repos/${repo}/issues/${issue}`);
      return { number: issue, state: stateOf(got.status, got.ok ? await got.json() : null) };
    }),
  );
  const { passes, said } = verdict(found, issues);
  console.log(passes ? said : `::error::${said}`);
  if (!passes) process.exitCode = 1;
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
