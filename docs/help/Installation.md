# Installation

CoPanda runs on **Windows** and **macOS**. There is no Linux or mobile version today.

| System | Recommended | Alternative |
| :-- | :-- | :-- |
| **Windows** | Microsoft Store | winget or `.exe` installer |
| **macOS** | Homebrew | `.dmg` image |

## Windows

**Microsoft Store** (recommended): one click, automatic updates, no security warnings.

> [Install from the Microsoft Store](https://apps.microsoft.com/detail/9NBJRZF3K856)

**winget**: installs the same `.exe` installer from the terminal.

```powershell
winget install rgdevment.CoPanda
```

Afterwards CoPanda updates itself from **Settings › About**, and `winget upgrade rgdevment.CoPanda` works too. `winget upgrade --all` leaves it alone.

**`.exe` installer**: download it from [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases/latest). It's called `copanda-installer-<version>-windows-x86_64.exe`.

The installer is signed with a self-issued certificate rather than a purchased one, so Windows and your browser may warn you. **That's expected**:

- **Chrome or Edge** may block the download: choose *Keep* or *Keep anyway*.
- **SmartScreen** shows "Windows protected your PC": click *More info* › *Run anyway*. It only happens once.

If you'd rather not see those warnings, use the Microsoft Store.

> [!NOTE]
> The Scoop bucket carries CopyPaste 2, not 3.

## macOS

**Homebrew** (recommended): picks the build for your chip, Apple Silicon or Intel.

```sh
brew tap rgment-dev/tap && brew trust rgment-dev/tap && brew install --cask rgment-dev/tap/copanda
```

Afterwards CoPanda updates itself from **Settings › About**, and `brew upgrade --cask` keeps working too.

**`.dmg` image**: download it from [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases/latest). There's one per chip:

- `copanda-installer-<version>-macos-aarch64.dmg` for Apple Silicon (M1, M2, M3…)
- `copanda-installer-<version>-macos-x86_64.dmg` for Intel

Not sure which one you have? Apple menu › *About This Mac*: a **Chip** line with Apple M1, M2… means Apple Silicon; a **Processor** line with Intel means Intel.

Open the `.dmg` and drag CoPanda into **Applications**. Open it from there, not from the mounted image.

## Test versions

They arrive before anyone else's and can break. If you're up for it:

```sh
brew tap rgment-dev/tap && brew trust rgment-dev/tap && brew install --cask rgment-dev/tap/copanda-beta
```

On Windows, test versions are marked *Pre-release* on [GitHub Releases](https://github.com/rgment-dev/CopyPaste/releases). The Microsoft Store and winget only deliver stable versions.

Already have CoPanda from GitHub, Homebrew or winget? Turn on **Get release candidates** in **Settings › About**, and **Update** offers the test versions too. Turning it off takes you back to the stable ones with the next stable version, without going back a version. The Microsoft Store copy doesn't have this option.

## Requirements

| System | Versions | Architecture |
| :-- | :-- | :-- |
| **Windows** | Windows 10 (1809 or later) and Windows 11 | x64 |
| **macOS** | Ventura 13.3 or later | Apple Silicon or Intel |

No administrator rights are needed to use it or to have it start at login.

## Verifying a download

Each release carries a `SHA256SUMS` file with the checksum of every installer, and a GitHub attestation that ties each file to the build that produced it in the repository.

On Windows (PowerShell):

```powershell
Get-FileHash .\copanda-installer-3.2.0-windows-x86_64.exe -Algorithm SHA256
```

On macOS:

```sh
shasum -a 256 copanda-installer-3.2.0-macos-aarch64.dmg
```

Compare the result with the matching line in `SHA256SUMS`.

## Updates

- **Microsoft Store**: the Store handles it. CoPanda checks nothing in the background; while **Settings** is open it asks the Store.
- **Homebrew, winget and direct downloads**: CoPanda checks once a day while it's running, and when you press **Check now** in **Settings › About**. If there's a newer version, an **Update** button appears there: it downloads, verifies the signature, installs, and CoPanda restarts itself. With **Update automatically** on, the new version downloads on its own and installs the next time CoPanda starts.

Nothing is downloaded or installed unless you press **Update** or turn on **Update automatically**. Details in [[Privacy]].

## Uninstalling

**Windows**: *Settings › Apps › Installed apps*, find CoPanda and choose *Uninstall*. If you installed it with winget: `winget uninstall rgdevment.CoPanda`.

**macOS**: quit CoPanda from the menu bar and drag the app from *Applications* to the Trash. If you installed it with Homebrew: `brew uninstall --cask copanda`.

Uninstalling **does not delete your history**: reinstall and you'll find it as you left it. To leave completely, also delete the data folder:

- Windows: `%USERPROFILE%\.copanda\`. Versions before 3.12 left a copy of your history in `%LOCALAPPDATA%\CopyPaste\`; delete it too.
- macOS: `~/Library/Application Support/CopyPaste/`

Next: [[First steps|First-Steps]].
