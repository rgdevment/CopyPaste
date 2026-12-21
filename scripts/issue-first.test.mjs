import assert from "node:assert/strict";
import { test } from "node:test";
import { exemptFor, howTo, read, stateOf, verdict } from "./issue-first.mjs";

const repo = "someone/app";
const issue = (number, state = "open") => ({ number, state });
const numbers = (body) => read(body, repo).numbers;
const judged = (body, issues = []) => verdict(read(body, repo), issues);

test("the maintainer and the bots need no issue", () => {
  assert.ok(exemptFor({ association: "OWNER", type: "User" }));
  assert.ok(exemptFor({ association: "NONE", type: "Bot" }));
});

test("everyone else needs one, a past contributor included", () => {
  for (const association of ["NONE", "FIRST_TIME_CONTRIBUTOR", "CONTRIBUTOR", "COLLABORATOR", undefined])
    assert.equal(exemptFor({ association, type: "User" }), null);
});

test("Refs is read in the forms people write it", () => {
  for (const body of ["Refs #7", "refs #7", "Refs: #7", "Ref #7", "Why\r\n\r\nRefs #7\r\n", "Refs #7 (partial)", "- Refs #7.", "**Refs #7**"])
    assert.deepEqual(numbers(body), [7], body);
});

test("this repository can be named in full or by link, whatever its case", () => {
  assert.deepEqual(numbers("Refs Someone/App#7"), [7]);
  assert.deepEqual(numbers("Refs https://github.com/someone/app/issues/7"), [7]);
});

test("several issues are read, on one line or on many, and once each", () => {
  assert.deepEqual(numbers("Refs #7, #8 and #9\nRefs #7"), [7, 8, 9]);
});

test("a number without Refs does not count", () => {
  for (const body of ["#7", "See #7", "hrefs #7", "Refs #", "Refs #\n#7", "Refs 7", "Refs #7a", "", null, undefined])
    assert.deepEqual(numbers(body), [], String(body));
});

test("the example in the template and quoted code do not count", () => {
  for (const body of ["<!-- as in Refs #123 -->\nRefs #", "<!-- Refs #123", "Write `Refs #123`", "```\nRefs #123\n```", "```\nRefs #123"])
    assert.deepEqual(numbers(body), [], body);
  assert.deepEqual(numbers("<!-- as in Refs #123 -->\nRefs #7\n```\nRefs #8\n```\nRefs #9"), [7, 9]);
});

test("a long list is cut, so one description never asks for hundreds", () => {
  assert.equal(numbers(Array.from({ length: 50 }, (_, at) => `Refs #${at + 1}`).join("\n")).length, 10);
});

test("an open issue of this repository passes and is named", () => {
  assert.deepEqual(judged("Refs #7", [issue(7)]), { passes: true, said: "it starts from #7" });
});

test("no linked issue fails and says how to link one", () => {
  assert.deepEqual(judged("A change"), { passes: false, said: howTo });
});

test("a closed issue does not count, and is named", () => {
  const { passes, said } = judged("Refs #7", [issue(7, "closed")]);
  assert.equal(passes, false);
  assert.match(said, /^#7 is closed/);
});

test("one open issue is enough beside a closed one", () => {
  assert.equal(judged("Refs #7, #8", [issue(7, "closed"), issue(8)]).said, "it starts from #8");
});

test("a pull request or a number nobody used is not an issue", () => {
  assert.equal(stateOf(200, { state: "open", pull_request: {} }), "missing");
  assert.equal(stateOf(404, null), "missing");
  assert.match(judged("Refs #7", [issue(7, "missing")]).said, /^#7 is not an issue here/);
});

test("an issue keeps its state, and an answer GitHub could not give stops the check", () => {
  assert.equal(stateOf(200, { state: "open" }), "open");
  assert.throws(() => stateOf(503, null), /503/);
});

test("an issue of another repository does not count", () => {
  const { passes, said } = judged("Refs someone/else#7");
  assert.equal(passes, false);
  assert.match(said, /another repository/);
});

test("a word that would close the issue on merge is refused, even beside a Refs", () => {
  for (const body of ["Closes #7", "fixes: #7", "Resolved someone/app#7", "Refs #7\nCloses #7"]) {
    const { passes, said } = judged(body, [issue(7)]);
    assert.equal(passes, false, body);
    assert.match(said, /^Write «Refs»/);
  }
  assert.equal(judged("Refs #7\nFixes the crash", [issue(7)]).passes, true);
});
