# Security policy

CoPanda keeps what you copy, and what you copy can be personal or confidential.

This document explains how to report a problem, which versions get fixes, what
CoPanda protects and what it does not. For what is stored and what reaches the
network, see [PRIVACY.md](PRIVACY.md).

## Reporting a vulnerability

**Do not open a public issue or pull request.** Use either private channel:

1. **A private advisory on GitHub**, the preferred one:
   [open it here](https://github.com/rgdevment/CopyPaste/security/advisories/new).
   Only you and the maintainer see it.
2. **Email** <rgdevment@tisty.app>, subject `[SECURITY] short description`.

If you are not sure that something is a security problem, report it this way
too.

### What to include

- What an attacker could do, and to whom.
- The steps to reproduce it.
- The version of CoPanda, your operating system and its version, and where your
  copy came from.
- A proof of concept or a suggested fix helps, but is not required.

**Reproduce it before you report it.** Run it for real, on a version that gets
fixes or on the current `main`, and say which one. Never invent output, logs,
steps or measurements. If you worked out a part from the code and could not run
it, say which part.

AI tools are welcome, as in [CONTRIBUTING.md](CONTRIBUTING.md): read and check
what a tool wrote before you send it, and answer the questions yourself.

### What to expect

One person maintains CoPanda.

- You will hear back within 7 days.
- Serious and critical reports come first, and are worked on as soon as they are
  confirmed. The rest ship in a regular release.
- There is no fixed date for a fix, but you will be told when it is out.
- You will be credited in the release notes unless you prefer otherwise.
- Good-faith security research will never be met with legal threats, and a
  report will never be dismissed for being inconvenient.

Please give a reasonable time to fix the problem before you publish it.

## Supported versions

| Version | Supported |
| :-- | :-- |
| 3.x (latest release) | Yes |
| Pre-releases (`-rc`, `-beta`) | Yes |
| 2.x and older | No |

Fixes, security ones included, land on `main` and ship in the next release; an
earlier release does not receive them. Always use the
[latest version](https://github.com/rgdevment/CopyPaste/releases/latest).

## What counts as a vulnerability

**In scope:**

- Reading, changing or deleting the clipboard history without permission.
- Running something, or gaining privileges, through CoPanda.
- Content marked as secret that is kept where this document or
  [PRIVACY.md](PRIVACY.md) says it is not.
- Clipboard content written to the log, to a report or outside the places
  [PRIVACY.md](PRIVACY.md) names.
- An injection of SQL, of commands or of a path.
- An update accepted without a signature that holds.
- A flaw that loses or corrupts the history.

**Out of scope:**

- Ideas and bugs with no effect on security. Open
  [an issue](https://github.com/rgdevment/CopyPaste/issues/new/choose) for those.
- A flaw in a dependency that CoPanda does not expose. Report it to its project.
- What the section
  [What it deliberately does not protect](#what-it-deliberately-does-not-protect)
  already says.
- The SmartScreen warning on Windows. The installers are signed with the
  project's own certificate, which Windows does not know. The
  [installation guide](https://www.copanda.app/docs/installation/) explains it.

## What the design protects

- **Your history stays on your computer.** No account, no sync, no telemetry and
  no server that receives what you copy. What reaches the network is written out
  in [PRIVACY.md](PRIVACY.md).
- **What an application marks as secret is left out.** Most password managers
  mark what they copy, and CoPanda looks for that mark before it reads anything.
  On macOS, some add the mark a moment after the text: that copy can be kept and
  shown for about two seconds before it is taken back. [PRIVACY.md](PRIVACY.md)
  gives the marks and the limits.
- **The history's folder is yours alone.** On Windows, the usual folder is
  closed to every account but yours and the system's. On macOS, the folder and
  the files in it open only for your user.
- **An update is verified before it is installed.** The feed that announces
  versions carries SLH-DSA signatures (minisign), and the installer an Ed25519
  one that names its version, so an older release cannot pass as a newer one.
  Both are checked against public keys built into your copy. The download has to
  be a GitHub release of that very version, and it is the signature that says
  whose it is. A Microsoft Store copy is updated by the Store.
- **No version locks you out.** An update is an offer. Your history stays within
  reach whether you take it or not.
- **It is written in Rust**, with `unsafe` kept to the two crates that speak to
  the operating system and refused everywhere else by the compiler.
- **The code is public**, under the [GPL-3.0](LICENSE). Continuous integration
  checks the dependencies for known vulnerabilities, and a maintainer reads
  every outside contribution before merging it. What ships is listed in
  [THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md).

## What it deliberately does not protect

- **The history is not encrypted on your computer.** It is a plain SQLite
  database with its files beside it. CoPanda runs as your user, so a key would
  have to sit where your user can reach it, and anything running as you could
  read it, as it can read the history today. Against the theft of the computer,
  turn on full-disk encryption: BitLocker on Windows, FileVault on macOS.
- **Whoever uses your user account can read your history**, change the settings
  or listen to the clipboard with another tool.
- **A secret without a mark is stored like any other text.** A password typed
  into a text file and copied from there carries no mark. Check your password
  manager once: copy a password and see that no card appears.
- **A folder you choose yourself is yours to protect.** On Windows, CoPanda does
  not change its permissions.
- **A backup without a password can be read by whoever holds it.**

## A backup with a password

A backup is the copy of the history that leaves the computer, so it can be
encrypted when you export it.

- **Format:** [age](https://age-encryption.org/v1) with a passphrase. The
  standard `age` tool opens it without CoPanda:
  `age -d -o history.db backup.cpbackup`
- **Key:** drawn from the password with scrypt. The work factor is measured on
  the computer that exports, to take about a second there, and stays between
  2^18 and 2^20 (256 MiB to 1 GiB of memory). A restore refuses anything above
  2^20.
- **Cipher:** ChaCha20-Poly1305 in authenticated chunks, under a random 128-bit
  key for each file. A wrong password, or a file changed after it was made, is
  refused.
- **No public-key cryptography**, so attacks on it, quantum ones included, do
  not apply.
- **The password is the weak point.** CoPanda asks for at least 12 characters,
  twice, and never writes it to the log or the settings.
- **There is no recovery.** If you forget the password, nobody can open the
  backup, CoPanda included.
- **An unencrypted copy** is made on the way. It is deleted once it has been
  encrypted, also when something fails. If CoPanda closes halfway, that copy is
  deleted the next time it starts.

## Questions

- **About security:** <rgdevment@tisty.app>.
- **About anything else:**
  [an issue](https://github.com/rgdevment/CopyPaste/issues/new/choose).
