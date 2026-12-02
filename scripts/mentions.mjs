import { pathToFileURL } from "node:url";

export const marker = "<!-- mentions -->";
export const textSaid =
  "Thanks for the contribution! One small ask: please leave out mentions of the tools or assistants behind the work. It keeps the history focused on the change itself, and leaves everyone free to choose their own.";
export const pathSaid = (path) =>
  `Thanks for the contribution! This change includes \`${path}\`, which belongs to a personal setup rather than the project. Could you keep it out of the PR? That way the repo stays focused on the code, and everyone's setup stays their own.`;

// One regex per line. In the text list, "branch:" keeps a line to the branch name; in the paths list, "!" lets a path through.
// The lists are secret, so a bad line is named by its number and never echoed.
export const parse = (listed) =>
  (listed ?? "")
    .split(/\r?\n/)
    .map((line, index) => ({ line: line.trim(), number: index + 1 }))
    .filter(({ line }) => line && !line.startsWith("#"))
    .map(({ line, number }) => {
      const branchOnly = line.startsWith("branch:");
      const allows = line.startsWith("!");
      const source = branchOnly ? line.slice(7).trim() : allows ? line.slice(1) : line;
      try {
        return { branchOnly, allows, regex: new RegExp(source, "i") };
      } catch {
        throw new Error(`line ${number} is not a valid regular expression`);
      }
    });

export const textHits = (rules, sources) =>
  sources
    .filter(({ where, text }) =>
      rules.some(({ branchOnly, regex }) => (!branchOnly || where === "the branch name") && regex.test(text ?? "")),
    )
    .map(({ where }) => where);

export const pathHits = (rules, paths) =>
  paths.filter(
    (path) =>
      rules.some(({ allows, regex }) => !allows && regex.test(path)) &&
      !rules.some(({ allows, regex }) => allows && regex.test(path)),
  );

export const commentFor = (whereText, paths) => {
  if (whereText.length === 0 && paths.length === 0) return null;
  const parts = [marker];
  if (whereText.length > 0) parts.push(textSaid, `Seen in ${whereText.join(", ")}.`);
  for (const path of paths.slice(0, 5)) parts.push(pathSaid(path));
  if (paths.length > 5) parts.push(`And ${paths.length - 5} more files like these.`);
  return parts.join("\n\n");
};

const api = async (path, init = {}) => {
  const answer = await fetch(`https://api.github.com/${path}`, {
    ...init,
    headers: {
      accept: "application/vnd.github+json",
      authorization: `Bearer ${process.env.GITHUB_TOKEN}`,
      "x-github-api-version": "2022-11-28",
      ...(init.body ? { "content-type": "application/json" } : {}),
    },
  });
  if (!answer.ok) throw new Error(`${init.method ?? "GET"} ${path} answered ${answer.status}`);
  return answer.status === 204 ? null : answer.json();
};

const pages = async (path, most) => {
  const all = [];
  for (let page = 1; page <= most; page++) {
    const some = await api(`${path}${path.includes("?") ? "&" : "?"}per_page=100&page=${page}`);
    all.push(...some);
    if (some.length < 100) break;
  }
  return all;
};

const main = async () => {
  const texts = parse(process.env.MENTIONS_PATTERNS);
  const paths = parse(process.env.MENTIONS_PATHS);
  if (texts.length === 0 && paths.length === 0) {
    console.log("MENTIONS_PATTERNS and MENTIONS_PATHS are not set, so nothing was looked at");
    return;
  }
  const repo = process.env.GITHUB_REPOSITORY;
  const number = process.env.NUMBER;
  const pull = await api(`repos/${repo}/pulls/${number}`);
  const commits = await pages(`repos/${repo}/pulls/${number}/commits`, 3);
  const files = await pages(`repos/${repo}/pulls/${number}/files`, 30);

  const whereText = textHits(texts, [
    { where: "the branch name", text: pull.head.ref },
    { where: "the title", text: pull.title },
    { where: "the description", text: pull.body },
    ...commits.map((one) => ({ where: `commit ${one.sha.slice(0, 7)}`, text: one.commit.message })),
  ]);
  const pathsFound = pathHits(
    paths,
    files.filter((file) => file.status !== "removed").map((file) => file.filename),
  );
  const body = commentFor(whereText, pathsFound);

  const said = (await pages(`repos/${repo}/issues/${number}/comments`, 10)).find(
    (one) => one.user?.type === "Bot" && one.body?.startsWith(marker),
  );
  if (body && said) await api(`repos/${repo}/issues/comments/${said.id}`, { method: "PATCH", body: JSON.stringify({ body }) });
  else if (body) await api(`repos/${repo}/issues/${number}/comments`, { method: "POST", body: JSON.stringify({ body }) });
  else if (said) await api(`repos/${repo}/issues/comments/${said.id}`, { method: "DELETE" });

  const found = whereText.length + pathsFound.length;
  await api(`repos/${repo}/check-runs`, {
    method: "POST",
    body: JSON.stringify({
      name: "Mentions",
      head_sha: pull.head.sha,
      status: "completed",
      conclusion: found ? "neutral" : "success",
      output: {
        title: found ? "A small ask is waiting on the pull request" : "Nothing to ask",
        summary: found ? "The comment on the pull request says what and where." : "Nothing in the pull request needs a change.",
      },
    }),
  });
  console.log(found ? `${found} place(s) asked about in the comment` : "nothing to ask");
};

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
