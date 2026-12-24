<div align="center">
  <img src="resources/brand/svg/copanda.svg" width="140" height="140" alt="CoPanda — Free Open Source Clipboard Manager for Windows and macOS"/>

  <h1>CoPanda (formerly CopyPaste) — Free Open Source Clipboard Manager</h1>
  <p><em>An extra thumb for your clipboard.</em></p>
  <p><strong>A fast, local-first clipboard history for Windows and macOS.<br/>No accounts. No subscriptions. No ads. What you copy stays on your computer.</strong></p>

  <p>
    <a href="https://github.com/rgment-dev/CopyPaste/releases">
      <img src="https://img.shields.io/github/v/release/rgment-dev/CopyPaste?style=flat-square&label=Latest&color=0078D4" alt="Latest Release"/>
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS-0078D4?style=flat-square" alt="Platform: Windows, macOS"/>
    <a href="#license">
      <img src="https://img.shields.io/github/license/rgment-dev/CopyPaste?style=flat-square&color=lightgrey" alt="License GPL-3.0"/>
    </a>
    <a href="https://github.com/sponsors/rgment-dev">
      <img src="https://img.shields.io/badge/GitHub-Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white" alt="Sponsor CoPanda on GitHub"/>
    </a>
    <a href="https://buymeacoffee.com/rgdevment">
      <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-☕-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black" alt="Buy me a coffee"/>
    </a>
  </p>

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
    <sub>Prefer a direct download? <a href="https://github.com/rgment-dev/CopyPaste/releases/latest">GitHub Releases</a> has standalone installers — Windows (.exe) · macOS (.dmg)</sub>
  </p>
</div>

---

I copy and paste hundreds of times a day, and I got tired of clipboard tools that felt heavy, ran on one system only, or wanted to send my clipboard to someone else's cloud. So I built CoPanda. Copy as you always do, press `Ctrl+Alt+V` on most keyboards (`⌃⌥V` on a Mac), type a few letters and press Enter: what you copied last week is back where you were writing.

<p align="center">
  <img src="resources/screens/3.12/en-paste-as.gif" width="70%" alt="Paste as in CoPanda: a copied color pasted as rgb(), a one-line JSON pasted formatted, and a token pasted as its decoded contents, without altering what was copied"/>
</p>

## Quick Install

**Windows**: get it from the [Microsoft Store](https://apps.microsoft.com/detail/9NBJRZF3K856), which also keeps it up to date, or with winget:

```powershell
winget install rgdevment.CoPanda
```

**macOS**: Homebrew picks the right build for Apple Silicon or Intel:

```sh
brew tap rgment-dev/tap && brew trust rgment-dev/tap && brew install --cask rgment-dev/tap/copanda
```

**Direct download**: on [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases/latest), take the `.exe` for Windows, the `aarch64.dmg` for Apple Silicon or the `x86_64.dmg` for an Intel Mac. The `.exe` is self-signed, so [Windows may warn you once](https://www.copanda.app/docs/installation/#windows).

It needs Windows 10 (1809 or later) or 11 on x64, or macOS 13.3 or later. On keyboards where `AltGr+V` types a character, the shortcut is `Ctrl+Alt+Shift+V`; the welcome shows you yours. If you used CopyPaste 2, [you can bring your history over](https://www.copanda.app/docs/backup-and-migration/).

## What makes CoPanda different

- **Find a screenshot by what it says.** Offline OCR reads the text inside your images on your own machine and makes it searchable.
- **Paste it another way.** Plain text, Markdown, formatted JSON, a color as `rgb()`, a token as a `curl` command. What you copied stays as it was.
- **Filter instead of scrolling.** Links, code, colors, files and eleven more kinds are recognized on their own: type `#link` or `#image`. Add tags of your own, and give a tag a rule so it adds itself.
- **Decide what stays.** Links for months, pictures for a day, one app never. What you pin stays until you delete it.
- **Drag it out.** Drop an image or a file into a chat, a browser or a folder. In a terminal, an image is pasted as its path.

## Privacy & Architecture

Your history is a folder on your disk. There is no account, no cloud and no ads, and what password managers such as 1Password or Bitwarden mark as secret is left out. On Windows, private browser windows stay out too, unless you ask. The only thing CoPanda asks the network is whether there is a new version, and it downloads one only if you say so: [PRIVACY.md](PRIVACY.md) has every detail.

It is written in Rust. The panel is drawn with [Slint](https://slint.dev), so it opens without waiting for a webview; Settings uses Tauri 2, and search runs on SQLite. Start reading at [`crates/cp-core`](crates/cp-core). To report a vulnerability, see [SECURITY.md](SECURITY.md).

## Alternatives

| Project | Platform | Where your data lives | License |
| :-- | :-- | :-- | :-- |
| **CoPanda** | Windows, macOS | Your disk, no account | GPL-3.0 |
| [Ditto](https://github.com/sabrogden/Ditto) | Windows | Your disk (optional machine-to-machine sync) | GPL-3.0 |
| [CopyQ](https://github.com/hluk/CopyQ) | Windows, macOS, Linux | Your disk | GPL-3.0 |
| [Maccy](https://github.com/p0deje/Maccy) | macOS | Your disk | MIT |
| [Raycast](https://www.raycast.com) / [Paste](https://pasteapp.io) | Raycast: macOS, Windows · Paste: macOS, iOS | Local or vendor cloud sync | Closed source |
| Clipboard history (Win+V) | Windows, built in | Your disk; Microsoft's cloud if you turn syncing on | Part of Windows |

Each of these is better than CoPanda at something: CopyQ is unmatched for scripting and runs on Linux, Maccy is lighter on macOS, Ditto has years of Windows polish and LAN sync, and Raycast or Paste fit if you want a full launcher or cloud sync. Platform, data location, and license were checked against each project in December 2026. Pick what fits how you work — or see the full comparison at [copanda.app/compare](https://www.copanda.app/compare/).

## Documentation

The full manual is at [copanda.app/docs](https://www.copanda.app/docs/), in English and Spanish. Good places to start: the [keyboard shortcuts](https://www.copanda.app/docs/keyboard-shortcuts/), [opening it with Win+V](https://www.copanda.app/docs/keyboard-shortcuts/#opening-the-panel-with-winv) and [help when something fails](https://www.copanda.app/docs/troubleshooting/).

Coming from EcoPaste? [EcoPaste to CoPanda](https://github.com/Starkxim/ecopaste-to-copanda) is a community tool that previews and imports your backup. Back up CoPanda first.

## Contributing & Translating

Found a bug, miss something, or want CoPanda in your language? [Open an issue](https://github.com/rgment-dev/CopyPaste/issues/new/choose), in English or Spanish. Every pull request starts from one, and [CONTRIBUTING.md](CONTRIBUTING.md) covers the rest. Coding agents follow [AGENTS.md](AGENTS.md).

CoPanda speaks English, Spanish, and Simplified and Traditional Chinese, the last two thanks to [@omiyilove](https://github.com/omiyilove). A language is a folder of text files, no code needed: see [TRANSLATING.md](TRANSLATING.md).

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
  <a href="https://github.com/rgment-dev/CopyPaste/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/rgment-dev/CopyPaste/ci.yml?style=flat-square&logo=github-actions&label=Build" alt="Build status"/>
  </a>
  <a href="https://github.com/rgment-dev/CopyPaste/actions/workflows/mutants-sweep.yml">
    <img src="https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgment-dev%2FCopyPaste%2Fscore%2Fmutants.json" alt="Mutation score"/>
  </a>
  <a href="https://github.com/rgment-dev/CopyPaste/actions/workflows/rules.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/rgment-dev/CopyPaste/rules.yml?style=flat-square&logo=github-actions&label=Conventions" alt="Project conventions"/>
  </a>
</p>

## License

Copyright © 2026 Mario Hidalgo García (rgdevment). Distributed under the **GNU General Public License v3.0** ([LICENSE](LICENSE)) — free to use, audit, package, fork and redistribute. Shipping it inside a product you do not license under the GPL needs separate terms ([COMMERCIAL.md](COMMERCIAL.md)); contributions require a one-time [CLA](CLA.md).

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
