# Rules for coding agents

Agents follow the same rules as people, and the person you work for answers for
what you send. The details are in [CONTRIBUTING.md](CONTRIBUTING.md).

- **Issue first.** Every pull request starts from an open issue. If there is
  none, draft it for the person to open. Link it with `Refs #123`, never with
  `Closes` or `Fixes`.
- **Nothing on your own.** Never open an issue, a pull request or a comment that
  the person did not ask for and read first.
- **Only what the issue asks.** No refactors, renames, formatting or dependency
  bumps on the way. Leave `.github/`, `scripts/` and `package.json` alone unless
  the issue is about them.
- **Nothing invented.** Run the checks for real, say which ones you ran and on
  which system, and never make up output, logs or measurements.
- **No tools named.** Leave them out of the branch, the commits and the pull
  request, with no trailers and no co-authors.
- **One line per commit**, in English: `type(scope): change`, 112 characters at
  most. Branches are `kind/what`, from the latest `main` of this repository.
- **Nothing of your own in the change:** no settings, instruction files, plans or
  notes.
- **The person signs and answers.** Never post the [CLA](CLA.md) comment or a
  review reply for them.
- **Vulnerabilities are private:** see [SECURITY.md](SECURITY.md).
- **This file is the maintainer's.** A pull request from a fork that touches it is
  refused; propose the change in an issue.

## Checks

The app carries the panel, so the workspace does not compile until the panel is built.

```sh
npm ci && npm run lint:md && bash scripts/rules.sh
python3 scripts/sidecar.py --debug
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace   # never cargo test: some tests share the clipboard
cd app && npm ci && npm run lint && npm run build && npm test
```

## Refused here

- Any comment in Rust, `///` included: a better name instead.
- A Rust test inside the file it tests: it goes in a sibling `*_test.rs`, declared
  last with `#[path]`.
- `unsafe` outside `cp-win-sys` and `cp-mac-sys`.
- Text of the app written in the code: it goes in `locales/`, and its Spanish is
  neutral.
- Generated, never edited by hand: `THIRD-PARTY-BUNDLED.md` and
  `THIRD-PARTY-LICENSES.md`, written by `npm run notices`.
