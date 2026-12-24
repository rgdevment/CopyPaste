# Contributing to CoPanda

Thank you for considering a contribution to **CoPanda**. Whether it is your first
one or your hundredth, you are welcome here, in English or in Spanish.

## Before you open a pull request

1. **Start from an issue.** Open one, or pick one that is already open.
2. **Branch** from the latest `main`, named `kind/what`.
3. **Make the change**, and nothing beside it, with a test where it can have one.
4. **Run what CI runs**, as [Build and check](#build-and-check) lists it.
5. **Open the pull request**, fill in the template and write `Refs #123` in the
   description.
6. **Sign the [CLA](#license-and-cla)** the first time, with the comment the bot
   asks for.

### Issue first

Every pull request starts from an open issue, translations and documentation
included, and a check looks for the link. For anything large, wait for a
maintainer's answer before you write code, so nobody builds what would not be
merged. Only the maintainer's own pull requests and the ones a bot opens are
exempt.

Link it by writing `Refs #123` in the description. The check does not read links
made from the sidebar. Do not write `Closes` or `Fixes` before the number: the
issue stays open until the release that ships the change.

### Using AI

AI tools are welcome. The person who opens the pull request answers for it.

- Understand every line you send, and be able to explain it in your own words.
- Run it for real. Never invent output, logs, steps or measurements.
- Read and edit what a tool wrote before you post it, in an issue as much as in a
  pull request, and answer the review yourself.
- No agent opens issues, pull requests or comments that a person did not read
  first.
- You do not need to say which tool you used. Leave its name out of the branch,
  the commits and the pull request, and drop any trailer it adds.
- Coding agents follow [AGENTS.md](AGENTS.md). Only the maintainer edits that
  file: propose a change to it in an issue.

A pull request that skips this may be closed without a review.

## Build and check

You need Rust through rustup, which reads `rust-toolchain.toml`,
[cargo-nextest](https://nexte.st), Node 24, [pnpm](https://pnpm.io/installation) 12,
Python 3 with `pyyaml` reachable as
`python3`, and Bash (Git Bash on Windows). Windows also needs the C++ tools of
Visual Studio with their redistributable files, and Developer Mode on, because one
test creates a symlink; the `python3` alias of the Microsoft Store does not count.

Fork the repository, add this one beside it and branch from its `main`:

```sh
git remote add upstream https://github.com/rgment-dev/CopyPaste.git
git fetch upstream && git checkout --no-track -b feat/my-improvement upstream/main
```

Then run what CI runs:

```sh
pnpm install && pnpm run lint:md                 # the root: installs the hooks, lints the prose
bash scripts/rules.sh
bash scripts/commits.sh upstream/main..HEAD
python3 scripts/sidecar.py --debug        # the app carries the panel; build it first
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace             # not cargo test: some tests share the clipboard
cd app && pnpm install && pnpm run lint && pnpm run build && pnpm test
```

`pnpm run tauri dev`, from `app` and with the panel built, opens the app. It uses
the same data folder as an installed CoPanda, so close that one first. After a
change to a lockfile, run `pnpm run notices` at the root and commit what it writes.

CoPanda runs on Windows and macOS. If you have only one, say so in the pull
request. Before the merge, CI runs the tests on Windows and builds the macOS
crates; the tests on macOS run once it is on `main`.

## What the checks do

The checks of a pull request from a fork wait for a maintainer to start them,
after every push, so they show as waiting until then. Leave **Allow edits by
maintainers** ticked: a maintainer can then add a test or tidy a detail on top,
without rewriting your commits or your authorship.

A pull request from a fork that changes `.github/`, `scripts/`, a `package.json` or
a `pnpm-lock.yaml` also waits for a maintainer to read those files and label it
`ci: read`, again after every push. One that changes `AGENTS.md` is refused.

- **Blocks the merge:** the open issue, the conventions, the commits and the title,
  the CLA, clippy and the tests on Windows, that the macOS crates still build,
  formatting, the window, the markdown, the notices, licences and the installer.
- **Runs on `main` after the merge:** the tests on macOS, the end to end tests on
  both systems, 85% of line coverage in Rust, SonarCloud and latency. On your pull
  request they show as skipped.
- **Only informs:** a new security advisory in a dependency, and Mentions, which
  comments when a tool's name or a personal file slipped in.
- **Not on your pull request:** mutation testing, which runs once a week, on
  Saturdays, on `main`.

## Style and tests

**Comments default to none.** Write one only where a future reader would be
surprised without it: a hidden constraint, a workaround, a subtle invariant. One
line, never to narrate the code, and no `TODO`.

- **Rust 2024**, with the toolchain that `rust-toolchain.toml` pins.
- **CI refuses four lines of comment in a row** in the Rust.
- **`unsafe` only in the `-sys` crates.** `cp-core` neither prints to a terminal nor
  reaches for a platform or the interface.
- **Code, identifiers and test names in English.** Spanish that a person reads is
  neutral: «tú», no voseo, nothing peninsular. `.github/not-this-spanish.txt` lists
  the words CI refuses.
- **The interface** feels native on each system, follows its light or dark theme and
  stays minimal.

**A test never goes inside the Rust file it tests.** It goes in a sibling, declared
last in the file under test:

```rust
#[cfg(test)]
#[path = "watch_test.rs"]
mod tests;
```

The sibling lives in the same directory, holds the body without the `mod tests { }`
wrapper, and still reaches private items through `use super::*`. Its name always
ends in `_test.rs`; when one file has several test modules, the name says which one
it is, as in `store_listing_test.rs`. CI refuses a test module written inside the
file, a `*_test.rs` that nothing declares, and a file past 1500 lines.

## Commits, branches and titles

One line in English and nothing under it:

```text
type(scope): the concrete change
```

- **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
  `ci`, `chore` or `revert`. The scope is optional.
- **At most 112 characters.** The pull request's title follows the same rule,
  because the squash keeps it as the subject on `main`, and GitHub adds its
  number after it: 120 with that.
- **No body and no trailers**: no `Co-authored-by`, no `Signed-off-by`.
- **Branches** are `kind/what`, in lowercase, where the kind is one of the types
  above, `hotfix` or `release`.

The pull request's description is yours: the squash leaves it out of the history.

**Signing commits is optional.** GitHub signs the squash when it lands on `main`.
To see yours as **Verified**, follow
[GitHub's guide](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits).

`pnpm install` at the root points git at `hooks/`, unless `core.hooksPath` is already set;
then run `git config --local core.hooksPath hooks`. `pre-commit` runs
`scripts/rules.sh`, the branch's name, `cargo fmt` and biome; `commit-msg` checks the
message, which may link only to a `#123` of this repository; `pre-push` checks the
conventions, the branch and every message you send. The tests, the build and the
markdown lint are left to CI.

## What stays out of the repository

A pull request carries the change and nothing about how it was made:

- No configuration for your own tools: editor or IDE settings, instruction files
  or folders that your tools read, local server settings.
- No working notes: plans, audits, task lists, migration write-ups.

Keep them out with your global gitignore or `.git/info/exclude`, not with this
repository's `.gitignore`. What the project shares on purpose (`AGENTS.md`,
`.editorconfig`, `rust-toolchain.toml`, `hooks/`) is already here.

## Translations

A language is a folder of text files, and you can translate from the browser without
programming: [TRANSLATING.md](TRANSLATING.md) has the steps. The documentation of the
repository stays in English, without copies such as `README.<lang>.md`.

## License and CLA

CoPanda is released under the GPL-3.0 and offered under separate [commercial
terms](COMMERCIAL.md) to organisations that cannot comply with it. Because of that dual
model, every contributor signs the [CLA](CLA.md) once before their work can be
merged.

**You keep the copyright on your work.** The CLA is a licence you grant, not a
transfer of ownership.

The first time you open a pull request, a bot asks you to sign. Reply there,
yourself, with exactly:

```text
I have read the CLA Document and I hereby sign the CLA
```

Every later pull request from the same account is covered, unless a later version
of the CLA needs a new signature; the bot asks for it then.

**Code in an issue or in a review suggestion counts too.** The bot only watches
pull requests, so those routes reach the codebase without passing it. If you
have not signed, keep such snippets to a description of the fix rather than the
patch itself, and a maintainer will write it.

If what you send includes something you did not write, or something a tool
reproduced from someone else's work, say what it is and under what licence.

**In return, the project commits that:**

- The community edition stays available under the GPL-3.0.
- Your contribution is never removed from the open source project to make it
  exclusive to a commercial edition.
- Your authorship is preserved; history is not rewritten to erase it.
- No release already published is ever retroactively withdrawn.

If you would rather not sign, you can still use CoPanda, report bugs, request
features, discuss design, package it and fork it under the GPL-3.0. Only merging
into this repository requires the agreement.

**Packaging CoPanda for a distribution or package manager needs no agreement and no
commercial licence**: that is ordinary GPL redistribution. See
[COMMERCIAL.md](COMMERCIAL.md).

## Code of Conduct, security and questions

- Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).
- Do not open a public issue for a vulnerability: see [SECURITY.md](SECURITY.md).
- Questions, ideas and bugs all go in the
  [issues](https://github.com/rgment-dev/CopyPaste/issues/new/choose).
- For sensitive matters, write to <rgdevment@tisty.app>.
- Maintainers: the release process is in [RELEASING.md](RELEASING.md).
