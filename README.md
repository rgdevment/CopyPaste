<div align="center">
  <img src="resources/brand/svg/copanda.svg" width="140" height="140" alt="CoPanda — Free Open Source Clipboard Manager for Windows and macOS"/>

  <h1>CoPanda (formerly CopyPaste) — Free Open Source Clipboard Manager</h1>
  <p><em>An extra thumb for your clipboard.</em></p>
  <p><strong>A fast, local-first clipboard history for Windows and macOS.<br/>No accounts. No subscriptions. No telemetry.</strong></p>

  <p>
    <a href="https://github.com/rgdevment/CopyPaste/releases">
      <img src="https://img.shields.io/github/v/release/rgdevment/CopyPaste?style=flat-square&label=Latest&color=0078D4" alt="Latest Release"/>
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS-0078D4?style=flat-square" alt="Platform: Windows, macOS"/>
    <a href="#license">
      <img src="https://img.shields.io/github/license/rgdevment/CopyPaste?style=flat-square&color=lightgrey" alt="License GPL-3.0"/>
    </a>
    <a href="https://github.com/sponsors/rgdevment">
      <img src="https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white" alt="Sponsor CoPanda on GitHub"/>
    </a>
    <a href="https://buymeacoffee.com/rgdevment">
      <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-☕-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black" alt="Buy me a coffee"/>
    </a>
  </p>

  <p><strong>CopyPaste is now CoPanda</strong> — the same app, the same history, a name of its own.<br/>
  Get it from <a href="https://github.com/rgdevment/CopyPaste/releases/latest">Releases</a>.</p>

  <p>
    <img src="resources/screens/3.2/en-7-panda.png" width="92%" alt="CoPanda, an extra thumb for your clipboard: searchable, private, and always on your machine"/>
  </p>

  <h4>Download CoPanda</h4>

  <p align="center">
    <a href="https://apps.microsoft.com/detail/9NBJRZF3K856">
      <img src="https://img.shields.io/badge/Windows-Microsoft_Store-0078D4?style=for-the-badge&logo=microsoft" alt="Get CoPanda from Microsoft Store"/>
    </a>
    &nbsp;
    <a href="#quick-install">
      <img src="https://img.shields.io/badge/Windows-winget-0078D4?style=for-the-badge" alt="Install CoPanda with winget on Windows"/>
    </a>
    &nbsp;
    <a href="#quick-install">
      <img src="https://img.shields.io/badge/macOS-Homebrew-FBB040?style=for-the-badge&logo=homebrew&logoColor=black" alt="Install CoPanda via Homebrew on macOS"/>
    </a>
  </p>

  <p align="center">
    <a href="https://www.copanda.app/"><b>www.copanda.app</b></a>
  </p>

  <p align="center">
    <sub>Prefer a direct download? <a href="https://github.com/rgdevment/CopyPaste/releases/latest">GitHub Releases</a> has standalone installers — Windows (.exe) · macOS (.dmg)</sub>
  </p>
</div>

---

I built CoPanda because I copy and paste hundreds of times a day and got tired of tools that felt bloated, Windows-only, or eager to send my clipboard to someone else's cloud. It keeps everything you copy searchable and instant — screenshots included, by the text inside them — lets you paste any card back in another form, and never sends a byte of it anywhere. Light enough to forget it is running until you reach for it.

## Quick Install

- **Windows (recommended):** [Install from the Microsoft Store](https://apps.microsoft.com/detail/9NBJRZF3K856) for one-click setup and automatic updates.
- **Windows (winget):** Installs the same standalone installer from the terminal:

```powershell
winget install rgdevment.CoPanda
```

- **macOS (recommended):** Install via Homebrew (picks Apple Silicon or Intel automatically):

```sh
brew tap rgdevment/tap && brew trust rgdevment/tap && brew install --cask copanda
```

- **Direct downloads:** Standalone `.exe` and `.dmg` (Apple Silicon & Intel) installers with `SHA256SUMS` live on [GitHub Releases](https://github.com/rgdevment/CopyPaste/releases/latest). The standalone `.exe` is self-signed — see the [installation guide](https://www.copanda.app/docs/installation/) if Windows SmartScreen prompts once.
- **Requirements:** Windows 10 (1809+) / 11 (x64) · macOS 13.3+ (Apple Silicon & Intel).

Once installed, press the shortcut the welcome shows you to open the panel over whatever you are working on: `⌃⌥V` on macOS and `Ctrl+Alt+V` on Windows, or `Ctrl+Alt+Shift+V` on keyboards where `AltGr+V` types a character.

## What makes CoPanda different

- **15 content kinds recognized automatically** — code, JSON, links, colors, emails, phone numbers, IPs, UUIDs, and tokens among them, each with its own icon, preview, and `#kind` filter.
- **100% local OCR inside screenshots** — text inside copied images is read on your machine by Apple Vision (macOS) or `Windows.Media.Ocr` (Windows) so screenshots are searchable by what they say, with nothing uploaded.
- **Paste as…** — paste any card as plain text, Markdown, formatted or minified JSON, a color in `rgb()`/`hsl()`, or a token as an auth header or `curl` command, without altering what is stored.
- **Drag & drop and terminal-smart pasting** — drag images or files straight into browsers, chats, or folders with the name you gave the card (or a unique name, avoiding duplicate `image.png` uploads), and paste images into terminals as their file path.
- **Private at the root** — leaves out what password managers (1Password, Bitwarden, etc.) mark as secret or concealed, keeps private browser windows out on Windows unless you ask, and works fully offline: no account, no cloud, no telemetry. The only network traffic is the [update check](PRIVACY.md), which sends no user data (once a day while it runs; a Microsoft Store copy asks the Store, and only while Settings is open), and the download, if you press Update or turn on Update automatically.
- **Keyboard-first and native** — the search box has focus the moment the panel opens, pinned items stay forever, and the UI follows your system's light or dark theme automatically.

<p align="center">
  <img src="resources/screens/3.12/en-paste-as.gif" width="70%" alt="Paste as in CoPanda: a copied color pasted as rgb(), a one-line JSON pasted formatted, and a token pasted as its decoded contents, without altering what was copied"/>
</p>

## Privacy & Architecture

CoPanda is a native Rust workspace split so the hot path stays instant: the history panel is rendered by [Slint](https://slint.dev) in a separate process that opens in milliseconds without waiting for a webview, while Tauri 2 handles only Settings, the tray/menu bar, global shortcuts, and updates. Everything is indexed locally in SQLite (`rusqlite`) with FTS5 full-text search under `%USERPROFILE%\.copanda\` (Windows) or `~/Library/Application Support/CopyPaste/` (macOS).

Every line is open to audit: core logic lives in [`crates/cp-core`](crates/cp-core), and OS calls (clipboard, keystrokes, thumbnails, OCR) live in [`crates/cp-win-sys`](crates/cp-win-sys) and [`crates/cp-mac-sys`](crates/cp-mac-sys) — the only crates in the workspace containing `unsafe`. Read [PRIVACY.md](PRIVACY.md) for data handling details and [SECURITY.md](SECURITY.md) for vulnerability reporting.

## Alternatives

| Project | Platform | Where your data lives | License |
| :-- | :-- | :-- | :-- |
| **CoPanda** | Windows, macOS | Your disk, no account | GPL-3.0 |
| [Ditto](https://github.com/sabrogden/Ditto) | Windows | Your disk (optional machine-to-machine sync) | GPL-3.0 |
| [CopyQ](https://github.com/hluk/CopyQ) | Windows, macOS, Linux | Your disk | GPL-3.0 |
| [Maccy](https://github.com/p0deje/Maccy) | macOS | Your disk | MIT |
| [Raycast](https://www.raycast.com) / [Paste](https://pasteapp.io) | macOS (Paste: +iOS) | Local or vendor cloud sync | Closed source |
| Clipboard history (Win+V) | Windows, built in | Your disk; Microsoft's cloud if you turn syncing on | Part of Windows |

Each of these is better than CoPanda at something: CopyQ is unmatched for scripting and runs on Linux, Maccy is lighter on macOS, Ditto has years of Windows polish and LAN sync, and Raycast or Paste fit if you want a full launcher or cloud sync. Platform, data location, and license were checked against each project in October 2026. Pick what fits how you work — or see the full comparison at [copanda.app/compare](https://www.copanda.app/compare/).

## Documentation

- [Overview](https://www.copanda.app/docs/) — installation, data folder, and getting started
- [Panel & search](https://www.copanda.app/docs/the-panel/) — browsing cards, `#kind` filters, naming, and pinning
- [15 kinds & offline OCR](https://www.copanda.app/docs/content-kinds/) — automatic detection and text search inside images
- [Paste as…](https://www.copanda.app/docs/paste-as/) — all supported paste forms by kind
- [Keyboard shortcuts](https://www.copanda.app/docs/keyboard-shortcuts/) — complete Windows and macOS keymap
- [Backup & CopyPaste 2 migration](https://www.copanda.app/docs/backup-and-migration/) — `.cpbackup` export/import and bringing over CopyPaste 2 history
- [EcoPaste to CoPanda](https://github.com/Starkxim/ecopaste-to-copanda) — community tool to preview and import an EcoPaste backup. Back up CoPanda first.
- [FAQ](https://www.copanda.app/docs/faq/) & [Troubleshooting](https://www.copanda.app/docs/troubleshooting/) — common questions and local logs

## Contributing & Translating

Bug reports, feature ideas, and pull requests are always welcome. Every pull request starts from an [issue](https://github.com/rgdevment/CopyPaste/issues/new/choose): open one or pick one that is open, then read [CONTRIBUTING.md](CONTRIBUTING.md) to build, test and send the change. Coding agents follow [AGENTS.md](AGENTS.md).

CoPanda currently ships in English, Spanish, and Simplified and Traditional Chinese — the Chinese translations by [@omiyilove](https://github.com/omiyilove). Translations live as plain text files in `locales/` and require no code changes — see [TRANSLATING.md](TRANSLATING.md) to add or refine a language.

## Other Tools by the Same Author

<table>
  <tr>
    <td width="96" align="center">
      <a href="https://www.tisty.app/"><img src="app/src/tisty.svg" alt="Tisty the beaver" width="72"/></a>
    </td>
    <td><b><a href="https://www.tisty.app/">Tisty</a></b> — Notes, documents and tasks kept as plain files on your own disk, readable without the application. Windows and macOS.</td>
  </tr>
  <tr>
    <td width="96" align="center">
      <a href="https://www.tabear.app/"><img src="app/src/tabear.svg" alt="TaBear the bear" width="72"/></a>
    </td>
    <td><b><a href="https://www.tabear.app/">TaBear</a></b> — A browser picker that opens every link in the right browser, by your rules or from a small picker by the cursor. Windows and macOS, and Linux in beta.</td>
  </tr>
</table>

## Project health

<p>
  <a href="https://github.com/rgdevment/CopyPaste/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/rgdevment/CopyPaste/ci.yml?style=flat-square&logo=github-actions&label=Build" alt="Build status"/>
  </a>
  <a href="https://github.com/rgdevment/CopyPaste/actions/workflows/mutants-sweep.yml">
    <img src="https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgdevment%2FCopyPaste%2Fscore%2Fmutants.json" alt="Mutation score"/>
  </a>
  <a href="https://github.com/rgdevment/CopyPaste/actions/workflows/rules.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/rgdevment/CopyPaste/rules.yml?style=flat-square&logo=github-actions&label=Conventions" alt="Project conventions"/>
  </a>
</p>

CI builds on Windows and macOS, runs the core's tests twenty times a night on both to catch flakes, and tracks mutation score to verify the tests catch real regressions.

## License

Copyright © 2026 Mario Hidalgo García (rgdevment). Distributed under the **GNU General Public License v3.0** ([LICENSE](LICENSE)) — free to use, audit, package, and fork. Redistributing CoPanda inside a product of your own requires separate terms ([COMMERCIAL.md](COMMERCIAL.md)); contributions require a one-time [CLA](CLA.md).

AI reciprocity (training, research, and study): see [ART.md](ART.md).

Third-party open source components are listed in [THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md), with their license texts in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md); both are also shown in the app under **About**. The panel is drawn with [Slint](https://slint.dev).

<p align="center">
  <a href="https://slint.dev">
    <img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" alt="Made with Slint" height="60"/>
  </a>
</p>

<div align="center">
  <p>Built with care and too much coffee.</p>
</div>
