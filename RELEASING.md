# Releasing CoPanda

`.github/workflows/release.yml` builds, signs and publishes CoPanda. What
follows is what it does and how a release is cut.

## The pipeline

A `v*` tag on `main` fans out in this order. The bundles start as soon as the
tag is known to be on `main`; the wait for CI runs beside them, and everything
that signs for the updater or publishes waits for both:

| Stage                | What it produces                                                       |
| -------------------- | ---------------------------------------------------------------------- |
| `gate`               | Style and prose, so a tag never publishes an unformatted tree.          |
| `version`            | The version resolved from the tag, used by every stage after it.        |
| `on-main`            | Proof the tagged commit is on `main`, in seconds. The bundles wait for it. |
| `tested`             | Proof the commit was green when it landed. Waits up to 40 minutes for CI on `main`, beside the bundles. |
| `bundle-windows`     | `cp-panel` sidecar + the Tauri app, signed, as an NSIS installer.              |
| `bundle-macos`       | The same, per architecture, as a `.dmg`: it and the app inside are each signed and notarised. |
| `bundle-msix`        | MSIX for the Microsoft Store.                                           |
| `sign-updater`       | After `tested` and the bundles: the updater signatures over what they left, and nothing else. |
| `publish`            | After `tested`: the GitHub Release with every artifact, and the `manifest` branch. |
| `verify`             | Installs what was just published and checks the update feed answers.    |
| `msstore`            | Submits the MSIX (stable tags only).                                    |
| `winget`             | Opens the pull request that adds this version to `winget-pkgs`.         |
| `homebrew`           | Rewrites `copanda` (stable) or `copanda-beta` (candidate) in the tap. |

`feed.yml` then watches the published manifest daily: a deleted asset, a
retired release or a force-pushed branch breaks the update feed silently, and
nothing else would notice.

A red CI on `main` stops the release at `tested`: the bundles may already be
built and signed, but they are only artifacts kept seven days, and neither
`sign-updater` nor `publish` runs, so nothing reaches the updater or a release.
The one thing a red CI cannot undo is Apple's notarisation of a build that never
ships.

### macOS is built, and the tag refuses to go out unsigned

`BUILD_MACOS` at the top of `release.yml` gates `bundle-macos` and is set to
`"true"`. On a tag, the first step of `bundle-macos` checks that the `signing`
environment holds everything it needs to sign and notarise, and fails before
anything is built if it does not; `bundle-windows` does the same for Windows.
That is the point: an unsigned, un-notarised `.dmg` is worse than no `.dmg`.

A `workflow_dispatch` run from a branch reaches no environment, so it builds
everything unsigned and publishes nothing: it proves the build, not the
signing. A `-rc` tag is what proves that the sidecar is signed and the bundle
notarises.

### The app checks for updates

`app/src-tauri/src/update.rs` looks 20 seconds after start and then every hour
(`keep_looking`), but only asks again once the answer kept in `update.json` is
a day old or from another version (a look that fails keeps nothing, so it is
tried again the next hour), and whenever the person asks.
The `publish` job keeps three files on the `manifest` branch:
`release-manifest.json` (`latest`, `latestPrerelease`, `published`, `feeds`),
and two channels whose installers are signed with the updater's minisign key,
`latest.json` for stable and `candidate.json` for candidates. Each of the three
carries a `.minisig2` made with the feed's own SLH-DSA minisign key (minisign
2.0.1, pinned by SHA-256 in `.github/actions/minisign2`), whose trusted comment
names the file and `copanda`. A copy reads the manifest to decide what to
offer.

`app/src-tauri/src/feed.rs` reads every file down one chain of base URLs: the
person's own source (`update-source`), `www.copanda.app/update/`,
`rgment.dev/update/copanda/`, the `manifest` branch on
`raw.githubusercontent.com`, then the addresses the last accepted manifest
announced in `feeds`. A source is skipped when it does not answer, its file
does not verify against `COPANDA_FEED_KEY` or `COPANDA_FEED_SPARE` (built in
from `vars.FEED_PQ_KEY` and `vars.FEED_PQ_KEY_SPARE`), or its manifest is older than
the newest `published` kept in `feed.json`. The updater plugin never reads a
channel itself: it is handed the verified JSON with `restore_update`. A build
without the feed's keys, as in CI or locally, reads only our sources unsigned;
a tag cannot be built that way (`COPANDA_FEED_REQUIRED` in `build.rs`).
`looks-for-updates` turns the background look and the early download off.

Before renaming the repository, the owner or a domain, publish a release whose
`feeds` already names the new address and wait for copies to read it; never
bring the old name back. The downloads both channels name stay on `DOWNLOAD_REPO`
(`release.yml`), the old name: copies up to 3.14.3 refuse any other, and GitHub
redirects it. The
`candidates` setting («Get release candidates» in About) decides whether it
tracks candidates, and while it is unset the copy follows its own build: on
for a candidate, off for a stable (`tracking`). A copy that tracks them is
offered the newest of either, one that does not only a stable, and never
anything older than what it runs, so turning the setting off keeps a candidate
until a stable passes it. The feed follows the version offered, not the copy
(`feeds_for`): a candidate downloads from `candidate.json`, falling
back to `latest.json`, so a stable copy that opted in gets it there too; a
stable downloads from `latest.json`. Until
the first stable exists, `latest.json` carries the newest candidate too, so a
copy that only knew that channel is not left behind.

What it does with an offer depends on where the copy came from, which it reads
off its own path: a copy under `WindowsApps` is the Store's to update and is
never offered anything; anything else, a Homebrew copy included, installs its
own update with one click. A copy that cannot replace itself, such as one
running from the mounted `.dmg`, is told to move to Applications first.

Four things guard the install: the download address must be a release of that
exact version on `github.com` (`/<owner>/<repo>/releases/download/v<version>/`)
before a byte is fetched; the version is pinned to the one the person was shown, so a feed that
moves cannot hand over another; every updater signature is bound to its
version (`signer sign --app-version`, `requireSignedVersion`), so an older
release cannot be served under a newer number, and a release whose signatures
do not say it stops before anything is published (`scripts/signed_for.sh`, run
where it is signed, before `publish`, in `verify` and every morning in
`feed.yml`); and a copy running from the mounted `.dmg` refuses rather than
failing after the whole download. The panel is stopped first, because on
Windows an installer cannot replace a binary that is running, and it is brought
back if the install does not go through.

## Channels

### winget

The `winget` job adds each stable version to `rgdevment.CoPanda` in
`microsoft/winget-pkgs`, with Komac pinned by version and checksum. It runs
only while `vars.WINGET_PUBLISH` is `true`, and is skipped whole otherwise.
Komac writes the manifests from the previous version, then
`scripts/winget_listing.sh` lays the listing in `packaging/winget` over them
(name, descriptions, tags, notes and links in `en-US` and `es`) and trims the
release notes to their prose before Komac submits them. To change what
`winget search` and `winget show` say, edit `packaging/winget`; a version
already in winget-pkgs or with an open pull request is left alone.

### Microsoft Store

The `msstore` job submits the MSIX on stable tags while `vars.STORE_PUBLISH` is
`true`. The listing appears once the Store's reviewers accept it.

### Homebrew tap

The `homebrew` job rewrites the cask in the tap itself, so there is nothing to
write by hand. Leave the Linux formulae in the tap alone: the job must not
sweep them.

The casks do not declare `auto_updates`, so `brew upgrade` updates the app as
well as its own button. After the button, Homebrew still counts the copy as
outdated and may reinstall the same version, which does no harm.

The cask's `homepage` is `https://www.copanda.app/`, the product page —
not the repository. The same holds anywhere a store or a package manager asks
for a website: the repository is where the code lives, not where a user is sent.

## Cutting a release

Create and push an **annotated, signed** tag on `main`. The tag body is the
release notes.

```sh
git checkout main && git pull
TAG=v3.0.0
git tag -s "$TAG" -m "$TAG

What changed, in the user's words."
git push origin "$TAG"
```

Nothing to bump by hand: the version travels from the tag name into the
binaries and the manifest.

When what you push is a tag, the `pre-push` hook asks `scripts/news.sh` whether
`app/src/news.json` says what changed in that version: the screen that tells a
person what is new is the only place the app says it, and a tag is the last
moment to notice it is empty. A candidate is exempt, because the screen only
shows versions at or below the one running, and `3.0.0` is above `3.0.0-rc1`.
So is a patch whose minor release already has its entry: `3.0.1` fixes what
`3.0.0` shipped, and the window keeps telling `3.0.0`'s news.

A candidate is tagged `vX.Y.Z-rcN` with N from 1 to 9 and nothing else: semver
orders `rc.3` and `rc10` below `rc2`, so either would never be offered. The
tag is refused when X.Y.Z is not above the stable already out. Candidates
publish the GitHub Release and the `copanda-beta` cask, and skip the Store
and winget.

## Environments and variables

`bundle-windows` and `bundle-macos` use the `signing` environment,
`sign-updater` uses `updater`, behind a required reviewer, `publish` uses
`feed`, which holds `FEED_PQ_SIGNING_KEY` and `FEED_PQ_SIGNING_PASSWORD`, and
`msstore`, `homebrew` and `winget` use `channels`. All of them take only `v*`
tags. The feed's spare private key lives outside GitHub; if the primary is lost,
sign with the spare and rotate the primary in the next version.

| Variable                                                    | Purpose                                                   |
| ----------------------------------------------------------- | --------------------------------------------------------- |
| `STORE_APP_ID`, `STORE_PUBLISH`                             | Store product and its on/off switch.                      |
| `WINGET_PUBLISH`                                            | Turns the `winget` job on.                                |
| `HOMEBREW_PUBLISH`                                          | `false` keeps the tap as it is.                           |
| `BRIDGE_MANIFEST`                                           | Attaches the manifest a 2.x reads to stable releases.     |
| `FEED_PQ_KEY`, `FEED_PQ_KEY_SPARE`                          | The feed's SLH-DSA public keys, the `U0…` line alone.     |
| `MSIX_IDENTITY`, `MSIX_PUBLISHER`, `MSIX_PUBLISHER_DISPLAY` | Package identity of the Store listing.                    |

## Rolling back

A tag is never deleted or re-pointed: the signature over the manifest on the
old tag cannot be revoked retroactively. Cut a new patch tag with the fix, and
if the update manifest ends up carrying `Blocked`, that list on the new signed
manifest is the authoritative signal.

## Reading a panic from a report

A panic in a report is one line: its thread, its place and its frames, each
written as `+offset` from the start of the binary that panicked (`?` is a frame
outside it). The binaries carry no line tables, so the frames are read against
the release they came from:

- **Windows:** download the `symbols-windows-<version>` artifact of that
  release's run (kept 90 days), put `cp_gui.pdb` or `cp_panel.pdb` beside the
  `.exe` of the same version, and give each frame as the image base
  (`0x140000000`) plus the offset minus one:
  `llvm-symbolizer --obj=cp-panel.exe 0x14001d02`.
- **macOS:** the binaries keep their function names, so the shipped one is
  enough: `atos -o CoPanda.app/Contents/MacOS/cp-panel -l 0x100000000 0x100001d02`.
