# Contributing to CoPanda

Thank you for considering contributing to **CoPanda**! 🎉

This project exists thanks to people like you. Whether it's your first open source contribution or you're an experienced developer—**everyone is welcome here**.

---

## Our Philosophy

**CoPanda** is a personal project that grew into something bigger—a community effort. It was created by an individual developer ([@rgdevment](https://github.com/rgdevment)) with a simple idea: build the clipboard tool he always wanted to use.

We believe in:

- **Simplicity and minimalism** — Features that matter, no bloat
- **Performance and stability** — Every millisecond counts
- **Absolute privacy** — Your data is yours, always
- **Collaborative community** — We build together, not in silos
- **Valuable feedback** — Your opinion matters as much as code

**There is no premium version and no feature is ever held back** — what you install is the whole application. CoPanda is free software, created by and for the community.

It is also dual licensed: anyone who wants to redistribute it inside a product of their own needs [separate terms](COMMERCIAL.md). Using it, deploying it across a company, or packaging it for a distribution never does.

> **Maintainers:** the full release process (tagging, manifest and store publication) lives in [RELEASING.md](RELEASING.md).

---

## 🛠 How Can I Contribute?

In many ways! Code is just one of them:

### Share Your Feedback

- **Use the app** — The most valuable feedback comes from real users
- **Report issues** — If something doesn't work, [let us know](https://github.com/rgdevment/CopyPaste/issues)
- **Suggest improvements** — Have an idea? [Open an issue](https://github.com/rgdevment/CopyPaste/issues/new)
- **Ask anything** — [Open an issue](https://github.com/rgdevment/CopyPaste/issues/new/choose): questions, ideas and bugs all live there

### Report Bugs

1. First search [Issues](https://github.com/rgdevment/CopyPaste/issues) to see if it was already reported
2. If it doesn't exist, open a new one with:
   - Clear description of the problem
   - Steps to reproduce
   - CoPanda version and OS (with version)
   - Screenshots if applicable

### Contribute Code

**Before you start.** You need the Rust toolchain (rustup reads
`rust-toolchain.toml`), Node 24, Python 3 with `pyyaml` reachable as `python3`,
and Bash (Git Bash on Windows). On Windows, the Microsoft Store alias does not
count as `python3`, and Developer Mode has to be on: one test creates a symlink.

**Something large?** Open an issue first, so nobody builds what would not be
merged.

1. **Fork** the repository, and add this one beside it as `upstream`
   (`git remote add upstream https://github.com/rgdevment/CopyPaste.git`)
2. **Create a branch** from its `main`
   (`git fetch upstream && git checkout --no-track -b feat/my-improvement upstream/main`)
3. **Make your changes** following the [Style Guide](#style-guide), with tests
   when appropriate, each in [a file of its own](#where-a-test-goes)
4. **Run what CI runs:**

   ```sh
   npm ci && npm run lint:md                 # the root: installs the hooks, lints the prose
   bash scripts/rules.sh
   bash scripts/commits.sh upstream/main..HEAD
   python3 scripts/sidecar.py --debug        # the app carries the panel; build it first
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cd app && npm ci && npm run lint && npm test
   ```

5. **Push the branch** to your fork: the branch starts with no upstream, so the
   first push names it (`git push -u origin feat/my-improvement`)
6. **Open a Pull Request** to `main`. Say what changes for the person using the
   app, how you tested it and on which system, and what you could not test.
   CoPanda runs on Windows and macOS: if you have only one, say so and CI covers
   the other.

   Check that every commit is [signed](#commit-messages) before you push so
   GitHub shows it as **Verified** — unsigned commits cannot be merged. When
   you open the pull request, leave **Allow edits by maintainers** ticked so a
   maintainer can add a test or tidy small details with a new commit on top,
   without rewriting your commits or touching your authorship, sparing you
   another round over minor things.

   The checks wait for a maintainer to start them, on every pull request and
   after every push to it. A pull request that changes `.github/`, `scripts/`,
   a `package.json` or a `package-lock.json` also waits for a maintainer to
   read those files and label it `ci: read`, again after every push. Line
   coverage stays at 85% or more, and the lines you change go through mutation
   testing.

### Translate

Translations live inside the application itself — check the
[localization guide](README.md#localization-help-translate-copanda) in the README
to bring CoPanda to another language. Repository documentation stays in English
only, without translated copies such as `README.<lang>.md`.

### Improve Documentation

Found something confusing? Missing information? Documentation is also code—PRs welcome!

### Share the Project

- Give us a star on GitHub
- Tell your friends and colleagues
- Share it on social media

---

## Style Guide

We keep the code simple and consistent:

- **Rust 2024, and the toolchain the repository pins** — `rust-toolchain.toml` decides, not your machine
- **Code and identifiers in English** — Spanish in an identifier fails CI
- **Neutral Spanish where a person reads it** — the app and the docs say «tú», with no voseo and nothing peninsular; `.github/not-this-spanish.txt` lists the words CI refuses
- **Descriptive names** — Code should read like prose
- **`unsafe` only in the `-sys` crates** — and the core neither prints to a
  terminal nor reaches for a platform or the interface
- **No comments in the Rust** — CI rejects any `//` or `/*` under `crates` and
  `app/src-tauri/src`: a name that needs a comment is the wrong name, and
  whatever needs explaining goes on the record
- **`cargo fmt`, `cargo clippy` and `biome` all clean** — CI runs them on macOS and on Windows
- **KISS** — Keep It Simple, Stupid
- **DRY** — Don't Repeat Yourself

**UI/UX:**

- Native look and feel on each platform (Windows, macOS)
- Functional minimalism
- Smooth and fluid transitions
- Respect for system Light/Dark themes

### Where a test goes

Never inside the file it tests. Each file keeps its tests in a sibling,
declared at the bottom of the file under test:

```rust
#[cfg(test)]
#[path = "watch_test.rs"]
mod tests;
```

The sibling lives in the same directory, holds the body without the
`mod tests { }` wrapper, and is still a child module — `use super::*` and
access to private items work exactly as if it were inline. Its name is the
file plus `_test.rs`; when one file has several test modules, the name says
which one it is and still ends in `_test.rs`: `store_listing_test.rs`,
`kind_borders_test.rs`, `waking_windows_test.rs`. The suffix is not decorative:
the ceiling refuses a declaration pointing at a name without it, so a sibling
named anything else is measured as production code and fails at 1500 lines.
The declaration goes **last** in the file, after the code — clippy asked for
that while the module was inline and cannot see it any more, so
`scripts/oversized.py --inline` does. A test module written inside the file
fails CI, as does a `*_test.rs` that nothing declares.

### What stays out of the repository

A pull request carries the change and nothing about how it was made:

- No configuration for your own tools: editor or IDE settings, instruction
  files or folders that your tools read, local server settings.
- No working notes: plans, audits, task lists, migration write-ups.

Keep them out with your global gitignore or `.git/info/exclude`, not with this
repository's `.gitignore`. What the project shares on purpose
(`.editorconfig`, `rust-toolchain.toml`, `hooks/`) is already here.

### Run the conventions before CI does

`scripts/rules.sh` holds the conventions a person can break in a second, from a
comment in the Rust to a file grown past what anybody reads through, and
`scripts/commits.sh` holds the commit convention below. Both say every rule that
broke rather than stopping at the first. `npm ci` at the root points git at
`hooks/`, unless `core.hooksPath` is already set, in this clone or globally: it
leaves that alone, so run `git config --local core.hooksPath hooks` here to use
these. `pre-commit` runs the conventions, the branch's name, `cargo fmt` and
biome, `commit-msg` weighs the message while the fix is still an `--amend`, and
`pre-push` checks the conventions, the branch and every message you are about to
send. The suite, the build and the markdown lint take minutes, and they belong
to CI.

### Commit messages

One line, in English, and nothing else:

```text
type(scope): the concrete change
```

- **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`,
  `build`, `ci`, `chore`, `revert`. The scope is optional.
- **At most 112 characters**, and 120 for the title with its `(#123)`.
- **No body and no trailers** — no `Co-authored-by`, no `Signed-off-by`. The
  CLA below is signed once on the pull request, not on each commit.
- **No links**, except `#123` for an issue or pull request of this repository.
- Say what changed, not how it was found.

**Signed commits.** Every commit carries an SSH, GPG or S/MIME signature that
GitHub shows as **Verified** — unsigned commits cannot be merged. This is a
key signature (`-S`), not a `Signed-off-by` or `Co-authored-by` trailer; commits
carry no trailers and nothing under the subject line.

To sign with the SSH key you already push with, add it to GitHub once more as a
**Signing key** (**Settings → SSH and GPG keys**) and tell git to use it, or
use GPG or S/MIME as described in
[GitHub's guide](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits):

```sh
git config --global gpg.format ssh
git config --global user.signingkey ~/.ssh/id_ed25519.pub
git config --global commit.gpgsign true
```

Commits made before that can be signed again without changing anything else,
then pushed over the old ones (use `origin/main` if you have no `upstream`
remote):

```sh
git rebase --exec 'git commit --amend --no-edit -S' upstream/main
git push --force-with-lease
```

A pull request's title follows the same rule, because the squash keeps it as
the subject on `main`, and GitHub adds a space and `(#123)` after it: a commit's
subject stops eight characters short so the title still fits. Its description
is yours: the squash leaves it out of the history.

A branch says the same thing before its first commit: `kind/what`, in lowercase,
where the kind is one of the types above or `hotfix` or `release`, as in
`feat/search-ranking` or `fix/tokio-yanked`. `scripts/branches.sh` holds that
shape.

---

## License and Rights

CoPanda is released under the **GNU General Public License v3.0 (GPL-3.0)**
and offered under separate [commercial terms](COMMERCIAL.md) to organisations
that cannot comply with it. Your contributions are licensed the same way.

### Contributor License Agreement

Because of that dual model, every contributor signs a one-time [CLA](CLA.md)
before their code can be merged. Offering commercial terms requires the right
to license the whole codebase that way, and that right has to come from each
author explicitly.

**You keep the copyright on your work.** The CLA is a licence you grant, not a
transfer of ownership.

The first time you open a Pull Request, a bot asks you to sign. Reply on that
Pull Request with exactly:

```text
I have read the CLA Document and I hereby sign the CLA
```

That is it — every later Pull Request from the same account is covered.

**Tools are welcome; the author answers for the result.** Write with whatever
helps you: section 4 of the CLA puts the responsibility for what you submit on
you. Commits still carry no trailers, so if a tool adds one, drop it before you
push.

**In return, the project commits that:**

- The community edition stays available under the GPL-3.0.
- Your contribution is never removed from the open source project to make it
  exclusive to a commercial edition.
- Your authorship is preserved; history is not rewritten to erase it.
- No release already published is ever retroactively withdrawn.

Read [CLA.md](CLA.md) for the full text — it is short, and worth the two
minutes before you sign it.

If you would rather not sign, you can still use CoPanda, report bugs,
request features, discuss design, package it for your distribution, and fork
the project under the GPL-3.0. Only merging code into this repository requires
the agreement.

**Packaging CoPanda for a distribution or package manager needs no agreement
and no commercial licence** — that is ordinary GPL redistribution, and
packagers are welcome. See [COMMERCIAL.md](COMMERCIAL.md).

---

## Code of Conduct

We want this to be a safe and welcoming space for everyone. Please read our [Code of Conduct](CODE_OF_CONDUCT.md) before participating.

**TL;DR:** Be respectful, be constructive, assume good intentions.

---

## Questions?

- **Issues** — For questions, ideas, suggestions and bugs
- **Email** — <rgdevment@tisty.app> for sensitive matters

**Remember:** There are no stupid questions. If you have doubts, ask. We're here to help.

---

<div align="center">
  <p><strong>Thank you for being part of CoPanda. 💙</strong></p>
  <p><em>— Mario (rgdevment)</em></p>
</div>
