import assert from "node:assert/strict";
import { test } from "node:test";
import { commentFor, marker, parse, pathHits, pathSaid, textHits, textSaid } from "./mentions.mjs";

const texts = parse(["# placeholder names only", "made with widgetron", "branch:^widgetron/", ""].join("\n"));
const paths = parse(["(^|/)\\.gizmo/", "(^|/)GIZMO\\.md$", "!^fixtures/GIZMO\\.md$"].join("\n"));

const branch = (text) => ({ where: "the branch name", text });
const title = (text) => ({ where: "the title", text });

test("an empty or missing list holds no rules", () => {
  assert.deepEqual(parse(""), []);
  assert.deepEqual(parse(undefined), []);
});

test("comments and blank lines are skipped", () => {
  assert.equal(texts.length, 2);
});

test("a bad line is named by its number without echoing it", () => {
  assert.throws(() => parse("fine\n(unclosed"), (error) => {
    assert.equal(error.message, "line 2 is not a valid regular expression");
    return true;
  });
});

test("a credit in the title is found, in any case", () => {
  assert.deepEqual(textHits(texts, [title("feat: Made With Widgetron")]), ["the title"]);
});

test("a title that names nothing passes", () => {
  assert.deepEqual(textHits(texts, [title("feat(panel): the menu yields to the wheel")]), []);
});

test("a branch-only line looks at the branch name and nowhere else", () => {
  assert.deepEqual(textHits(texts, [branch("widgetron/fix-login")]), ["the branch name"]);
  assert.deepEqual(textHits(texts, [title("widgetron/fix-login")]), []);
});

test("a missing description counts as empty", () => {
  assert.deepEqual(textHits(texts, [{ where: "the description", text: null }]), []);
});

test("every place with a credit is named once", () => {
  const found = textHits(texts, [
    branch("fix/login"),
    { where: "commit 1a2b3c4", text: "fix: login\n\nmade with widgetron" },
    { where: "the description", text: "made with widgetron" },
  ]);
  assert.deepEqual(found, ["commit 1a2b3c4", "the description"]);
});

test("a path from the list is found at any depth", () => {
  assert.deepEqual(pathHits(paths, [".gizmo/settings.json", "docs/GIZMO.md", "src/main.rs"]), [
    ".gizmo/settings.json",
    "docs/GIZMO.md",
  ]);
});

test("a path the list lets through passes", () => {
  assert.deepEqual(pathHits(paths, ["fixtures/GIZMO.md"]), []);
});

test("a clean pull request gets no comment", () => {
  assert.equal(commentFor([], []), null);
});

test("the comment carries the marker, the ask and where it was seen", () => {
  const said = commentFor(["the title", "commit 1a2b3c4"], []);
  assert.ok(said.startsWith(marker));
  assert.ok(said.includes(textSaid));
  assert.ok(said.includes("Seen in the title, commit 1a2b3c4."));
});

test("the comment asks about each path, five at most", () => {
  const many = ["a/GIZMO.md", "b/GIZMO.md", "c/GIZMO.md", "d/GIZMO.md", "e/GIZMO.md", "f/GIZMO.md", "g/GIZMO.md"];
  const said = commentFor([], many);
  assert.ok(said.includes(pathSaid("a/GIZMO.md")));
  assert.ok(!said.includes(pathSaid("f/GIZMO.md")));
  assert.ok(said.includes("And 2 more files like these."));
  assert.ok(!said.includes(textSaid));
});

test("the AGENTS.md at the root is the project's own, and one further down is not", () => {
  const every = parse("(^|/)AGENTS\\.md$");
  assert.deepEqual(pathHits(every, ["AGENTS.md", "app/AGENTS.md"]), ["app/AGENTS.md"]);
});

test("a file's name neither leaves its code span nor calls anybody", () => {
  const said = pathSaid("x`@someone\n@else`.md");
  assert.ok(said.includes("`xsomeoneelse.md`"));
  assert.ok(!said.includes("@"));
});
