# Privacy Policy

**Last updated:** December 17, 2026

---

## The Short Version

**Everything stays on your computer.** CoPanda does not collect, transmit, or share any of your data. There's no cloud, no accounts, no telemetry, no analytics, no tracking — nothing leaves your machine, ever.

**"Everything local" is not a feature — it's the foundation.** It's a technical fact you can verify yourself: the entire source code is [open and public](https://github.com/rgdevment/CopyPaste). Read the code, run a network monitor, check for yourself.

---

## Our Privacy Philosophy: Everything Local

CoPanda was built with a **privacy-first** mindset from day one. This isn't an afterthought or a feature — it's a core design principle. **Everything stays on your machine.**

- 🔒 **Local-only by design** — Your data never leaves your computer
- 🚫 **No telemetry** — We don't measure, track, or analyze your usage
- 🚫 **No analytics** — No Google Analytics, no App Insights, no Sentry, nothing
- 🚫 **No accounts** — No sign-up, no login, no user profiles
- 🚫 **No cloud sync** — Your clipboard history is yours alone
- 🚫 **No automatic reporting** — Errors are logged locally only; nothing is sent anywhere without your action
- 🔍 **Fully auditable** — Every line of code is open source under [GPLv3](LICENSE)

**The data on your computer is yours.** I built CoPanda to respect that boundary completely — not just in policy, but in code.

---

## What Data Does CoPanda Store?

CoPanda monitors your system clipboard to maintain a local history. The following data is stored **exclusively on your computer**:

### Clipboard Content

| What | What's Stored | Where |
| :--- | :--- | :--- |
| Content | The text you copied, its kind, and the formats it came with (small ones inline, larger ones as files) | `history.db`, `blobs/` |
| Images and other large data | The bytes of what you copied, stored once per distinct content | `blobs/` |
| Files and folders | Their paths; the files themselves stay where they are | `history.db` |
| Name and colour | What you named a card and the colour you gave it | `history.db` |
| Source app | The application the copy came from | `history.db` |
| Usage | When you copied it, when you last used it, how many times you pasted it, and whether it is pinned | `history.db` |
| Details | Dimensions, duration, size and similar facts read from what you copied | `history.db` |
| Text in pictures | The text the system read out of an image, so it can be searched | `history.db` |
| Thumbnails | Previews of images, video and audio | `thumbs/` |
| Settings | Your preferences | `config.toml` |
| Logs | Application events and errors, never what you copied. They name the app in front when a copy was refused, and they keep when CoPanda last updated itself and last wrote a backup. Warnings and errors from the libraries that draw the windows, talk to the system and check for updates are written there too; the ones that read what you copied (pictures, SVG, audio, fonts) are never listened to | `logs/` |

Everything lives in one folder: `%USERPROFILE%\.copanda\` on Windows, a hidden
folder the Microsoft Store and installer versions share, and
`~/Library/Application Support/CopyPaste/` on macOS, unless you move it to a
folder of your own from Settings → History. Before 3.12, Windows kept it in
`%LOCALAPPDATA%\CopyPaste\`; the first start of 3.12 or later copies what was
there into `.copanda` and leaves the old folder in place, with a note saying
where the history went.

These folders are protected by your operating system's user account permissions. Other users on the same computer cannot access them under normal conditions. A folder you choose yourself keeps whatever permissions it already has, so pick one only you can read.

---

## What CoPanda Does NOT Do

To be absolutely clear:

- ❌ **Does not send data to any server** — No clipboard content, no metadata, no usage data
- ❌ **Does not use cookies or tracking technologies**
- ❌ **Does not create user accounts or profiles**
- ❌ **Does not share data with third parties**
- ❌ **Does not use advertising or ad networks**
- ❌ **Does not send your data to any cloud AI** — The text in your pictures is read on your machine, by the operating system itself (Windows OCR on Windows, Apple Vision on macOS)
- ❌ **Does not sync across devices**
- ❌ **Does not upload crash reports** — A crash is written to the local log beside the history, and sharing it is a file you attach yourself. **Save a report…** in About puts into one file, wherever you choose: the version and the system, your settings (whether you chose your own font, never its name), how much the history holds (items and megabytes, never what they are), when CoPanda last updated and last wrote a backup, how many crashes, restarts and failed pastes there were in the last day, and the log. Your user name and home folder are blanked out, a data folder of your own is written as `<data>`, and the message of a crash is kept only when it was written in CoPanda's code, never when it was put together from what the app was handling
- ❌ **Does not phone home** — No network calls except the update checker described below (all platforms)

---

## Network Requests

CoPanda makes **one type of network request** for update checking:

### Update Checker

| Detail | Value |
| :--- | :--- |
| **Purpose** | Check whether a newer version of CoPanda is available |
| **File** | `release-manifest.json` and its signature, `release-manifest.json.minisig2` |
| **Sources, in order** | 1. Your own source, if you set one in Settings → About<br>2. `https://www.copanda.app/update/`<br>3. `https://rgment.dev/update/copanda/`<br>4. `https://raw.githubusercontent.com/rgdevment/CopyPaste/manifest/`<br>5. The addresses a signed manifest announced, at most four |
| **Method** | `GET` (read-only) |
| **Data sent** | Standard HTTP headers only, among them a `User-Agent` of `copypaste/` and the version you run — **no user data** |
| **Who sees the request** | Whoever serves each source. The two domains are served by Cloudflare and answer with a redirect to GitHub, so Cloudflare and GitHub see your IP address and that user agent, as any website you visit does. Your own source sees the same |
| **Data received** | A small signed JSON file naming the latest version (and the latest test version), the date it was published and the addresses that also serve it |
| **Frequency** | Once a day while CoPanda runs: it looks 20 seconds after starting and then every hour, but asks only when the last answer is a day old or came from another version. Also whenever you press «Check now», switch «Get release candidates» or save your own source. A look that fails keeps no answer, so it is tried again the next hour |
| **Cached locally** | Yes — the last answer is kept in `update.json`, and the newest publication date accepted and the announced addresses in `feed.json`, both next to your settings |

**Important notes:**

- This request is **read-only** — it downloads one small public file; no data is ever uploaded
- **No clipboard content, no usage data, no personal information** is ever sent
- The check runs **in the background**, whether Settings is open or not, on every copy except the Microsoft Store one. **Look for updates on its own** in Settings → About turns it off: then nothing is asked until you press «Check now», and nothing is downloaded ahead
- **Everything is signed.** Every file of the feed carries an SLH-DSA signature (minisign 2) made with our feed key, checked against the public keys built into the app, and the signature names the file and the app. CoPanda moves to the next source when one does not answer, serves a file without a valid signature, or serves a manifest older than the newest it already accepted. A wrong or hostile source can only make a look fail; it cannot offer an old version or a file we did not sign
- **Your own source** (Settings → About, folded away) is an https address you trust that serves a copy of the feed, for instance if our domains ever went away. It is asked first and believed only with our signature. Leave it empty to use ours
- Test versions are offered only to a copy that asks for them with «Get release candidates» in Settings → About, or that is already one. The request is the same either way: the switch only decides what is offered
- Only when you press «Update», or when «Update automatically» fetches a new version ahead, does the app also read `latest.json` (or `candidate.json` for test versions), signed the same way and from the same sources in the same order, which says where the installer lives and carries its signature
- The installer is **cryptographically signed**, and the signature, which names the version, is verified against a public key built into the app before anything is installed. The download address must be a GitHub release of that exact version before a single byte is fetched
- **Microsoft Store version:** nothing runs in the background and CoPanda downloads nothing itself. While the Settings window is open, at most every half hour or when you press «Check now», it asks the Store whether it has an update and may read the same manifest to know whether a newer version exists. «Update» asks the Store to install it
- **Homebrew** (`copanda`, or `copanda-beta` for test versions): the same as a standalone build, «Update» downloads and installs it. The cask tells Homebrew that CoPanda updates itself, so `brew upgrade --cask` keeps working too
- **winget** (`rgdevment.CoPanda`): it installs the same Windows installer as a standalone build, so «Update» works the same. `winget upgrade rgdevment.CoPanda` works too
- **Standalone builds (Windows / macOS):** if you press «Update», the installer is downloaded and run, and CoPanda restarts itself. With «Update automatically» on (it stays off until you turn it on), a new version the background check finds is downloaded right away and installed the next time CoPanda starts, never while you use it; that start checks the feed again, and after three starts without a connection the version is left to «Update». Nothing is downloaded or installed unless you press «Update» or turn that on

### User-Initiated Browser Navigation

When you explicitly click one of the links in **Settings → About**, CoPanda opens it in your default browser:

- **Repository** and **Give it a star** → `https://github.com/rgdevment/CopyPaste`
- **AlternativeTo** → `https://alternativeto.net/software/copypaste/about/`
- **Privacy** → `https://github.com/rgdevment/CopyPaste/blob/main/PRIVACY.md`
- **Sponsor the project** → `https://github.com/sponsors/rgdevment`
- **Buy me a coffee** → `https://buymeacoffee.com/rgdevment`
- **Rate it on the Store** (Windows only) → opens the Microsoft Store app on CoPanda's review page
- **Other tools** → `https://www.tisty.app/` and `https://www.tabear.app/`
- **Download from the website** → `https://www.copanda.app/#download` (`/es/#download` in Spanish)
- **See all versions** → `https://www.copanda.app/changelog/` (`/es/novedades/` in Spanish)

The same goes for a link you open from a card in the panel. If [TaBear](https://www.tabear.app/) is installed, these web links go through it so it can pick the browser; otherwise they go straight to your default browser.

These are standard browser navigations initiated by your action — CoPanda does not make these requests itself.

---

## Sensitive Data Protection

CoPanda includes built-in protections for sensitive content:

### Concealed Content Exclusion

When an application marks what it copies as secret, CoPanda **skips it entirely** — while the marker is there when CoPanda looks, the content is never hashed, never turned into an entry, never written to the database or to disk. This is how password managers keep their output out of clipboard history. On macOS, a marker that arrives a moment after its text is the one exception: that copy is kept briefly and then taken back, as described below.

### How It Works

Each platform has a standard marker that the copying application sets, and CoPanda checks for it before reading anything:

| Platform | Marker it honours |
| :--- | :--- |
| Windows | `ExcludeClipboardContentFromMonitorProcessing`, or `CanIncludeInClipboardHistory` set to 0 |
| macOS | `org.nspasteboard.ConcealedType` and `org.nspasteboard.TransientType` |

The check asks only whether the marker is present, never for the secret's contents, so its bytes are never requested in the first place.

On macOS some password managers write the text first and add the marker a moment later, in a separate step, without the pasteboard counting it as a new copy. CoPanda waits for the pasteboard to hold still before reading, and checks for the marker again after reading. If the marker still arrives after the copy was kept, CoPanda keeps watching that copy for about two seconds and takes it back out the moment the marker shows up: the entry is deleted the same way as when you delete a card, and its text is cleared from the search index. During those two seconds the card can show in the panel. Only an entry that this copy added is taken back; a copy that matched an entry already in the history only moved that entry to the top, and the entry is not removed.

### What This Does Not Cover

The limits matter more than the promise, so plainly:

- **The marker is set by the other application, not by CoPanda.** Whether a given password manager sets it depends on that application, its version and its own settings. Most major ones do. We do not publish a list of "supported" managers, because that would be a compatibility claim we cannot keep honest across every release of every one of them.
- **On macOS, a marker that arrives more than about two seconds after its text is not seen**, and that copy stays in the history like any other.
- **Content that merely looks sensitive is not detected.** A password you type into a text file and copy carries no marker, so it is stored like any other text.
- If you rely on this, verify it once with your own password manager: copy a credential and check that no entry appears in CoPanda. Ten seconds, and it tells you more than any list we could publish.

### Private Browser Windows (Optional, Off by Default)

Browsers mark what you copy in a private window too, and by default CoPanda skips it like any other marked copy. On Windows, the setting **Keep what you copy in private windows** (Settings › History) changes that for five browsers only: **Google Chrome** (Incognito), **Microsoft Edge** (InPrivate), **Brave**, **Vivaldi** and **Opera** (Opera GX included). It is off unless you turn it on, and turning it on asks you to confirm first.

With it on, what you copy from a web page in a private window of those browsers is kept, **including passwords shown on web pages**, such as a password manager's web vault opened in that window. Keep that in mind before you turn it on.

A copy counts as coming from a private window only when all of these hold:

| Check | What CoPanda looks for |
| :--- | :--- |
| No concealed marker | `ExcludeClipboardContentFromMonitorProcessing` and the other markers above are absent. They always win |
| The private-window marker | `CanIncludeInClipboardHistory` set to 0 |
| The browser placed it | The clipboard's owner is `chrome.exe`, `msedge.exe`, `brave.exe`, `vivaldi.exe` or `opera.exe` |
| It came from a web page | The browser's source address for the copy is an `http` or `https` address |

The source address is only used to decide. It is never stored, and neither is the copy of it the browser writes at the top of the page's HTML: CoPanda removes that line before keeping a private copy.

The list of browsers is closed: each one is named and was tried before it was added. An app that is not one of them never counts, even when it is built on the same engine as Chrome. That is what keeps password managers out, since some of them are built that way too.

What stays excluded, even with the setting on:

- **Password managers.** What they mark is never kept. Some of them, such as Bitwarden's desktop app, use the same private-window marker as the browsers, but they are not one of the five and do not leave a web page's address, so they stay out.
- **The browsers' own password managers.** Copying a saved password from Chrome's settings leaves no web page address, so it stays out.
- **Firefox and the browsers built on it.** Their private windows use the same marker as password managers such as KeePass, so the two cannot be told apart and those private windows stay out.
- **What you copy from the browser itself** rather than from a page, such as the address bar.

How long they stay is up to you, under **Keep private items**:

- **When the private window closes**, the choice when you turn the setting on. What you copied in a private window is deleted when you close that window, even if other private windows are still open, and after 12 hours in any case, whichever comes first.
- **12 hours**, **7 days** or **Same as the history**. The time counts from the moment you copied it: using, pasting or copying it again does not extend it. With **Same as the history**, private items go when the rest of your history would.
- If you turned the setting on in CoPanda 3.11, you keep 12 hours until you change it.
- If you pick a shorter time, what is already past it is deleted right away.

How CoPanda knows a window closed:

- When it keeps a private copy, CoPanda notes the browser window in front at that moment, but only if it belongs to the same browser process that placed the copy, together with that process and the time it started. It does not read the window's title or the page.
- When that window no longer exists, or the process behind it is not the same one, what was copied in it is deleted. CoPanda checks every minute while it runs and before the panel lists anything. If CoPanda was closed or the computer was asleep or restarted, it checks as soon as it starts again, before anything is shown; after a restart everything kept this way is gone.
- When CoPanda cannot tell which window a copy came from, that copy falls back to the 12-hour limit and its card shows the time left instead of "until closed". It never promises more than it can keep.

Everything else about private items:

- Deleting a private item removes it completely: it leaves no trace behind, unlike other deleted items. They are left out of backups.
- **Pinning a private card makes it a regular card**: it loses its mark, stays like any other item and from then on can reach a backup.
- **One card, not two.** Copying the same thing outside a private window turns the private card into a regular one. Copying in a private window something you already have keeps the regular card as it is; a regular card never becomes private.
- Each private card says so and how long it has left. While the setting is on, the card that appears when CoPanda starts says so too, with the time you chose, and it cannot be hidden; it stays a little longer than usual and also appears after the welcome or the release notes. The tray menu shows the setting and turns it off.

These notices cannot protect you from someone who already uses your Windows session: that person can turn the setting on, read the history or listen to the clipboard with another tool. Your Windows account is what keeps others out.

On macOS the setting does not exist. Chrome's Incognito windows there put no marker on what they copy, so CoPanda already keeps those copies like any other. Firefox's private windows use the same concealed marker as password managers, so they stay out.

### Windows Clipboard History

CoPanda operates independently from Windows' built-in clipboard history (`Win+V`). Your CoPanda settings do not affect Windows clipboard behavior, and vice versa. CoPanda never writes to the registry to take `Win+V`: if you free that shortcut yourself to open CoPanda with it, only the shortcut changes, and the Windows clipboard history keeps its own setting.

---

## Other Things Read on Your Machine

A few features read something else on your computer. All of it stays local:

- **Importing CopyPaste 2's history** (Settings → Backup, or the welcome tour) reads the 2.x database and pictures from disk, only when you ask. Nothing of the 2.x is changed or uploaded.
- **Pasting a picture into a terminal** works by checking which application is in front when you paste, so the picture can arrive as its file path. That check is a local look at the foreground process; nothing about it is stored or sent.
- **Opening a web link** goes through [TaBear](https://www.tabear.app/) if it is installed. CoPanda only checks whether it is there.

---

## Backup and Restore

CoPanda can export a backup and restore from one. Both are **manual actions you start yourself** — nothing is backed up automatically, and no backup ever leaves your machine on its own.

### What the Backup Contains

A backup is a single `.cpbackup` file: a SQLite database copied from your history, with the images and other stored data inside it.

| Content | Included |
| :--- | :--- |
| Your entire clipboard history, pinned items included | Yes |
| Stored images and other data | Yes |
| Settings and configuration | No |

This is deliberate — a backup that dropped your history would not be a backup. But it means the file is as sensitive as the history itself. On macOS the file is made readable and writable by your user only. You choose where it is written; treat it accordingly, and think twice before putting it in cloud storage or attaching it to a bug report.

### Protecting a Backup with a Password

When you export, you can choose **Protect with a password**. The file is then encrypted with [age](https://age-encryption.org/v1): without the password nobody can read it, wherever it ends up. The details are in [SECURITY.md](SECURITY.md#-cryptographic-disclosure).

- The password needs at least 12 characters and is asked twice
- It is never saved, neither in the settings nor in the log
- **If you forget it, the backup is lost:** nobody can recover it, CoPanda included
- When you import a protected backup, CoPanda notices it from the file itself and only then asks for the password
- A backup exported without a password works as before

### Importing

Importing **adds** what the file holds to the history you already have. It never overwrites or deletes anything, and importing the same file twice does not duplicate anything.

### Leftovers from CopyPaste 2

CopyPaste 2 could leave `.pre-restore-<timestamp>` folders in its data directory after an interrupted restore. CoPanda 3 never creates them. If you find one, it is a copy of your old history, and **Delete CopyPaste 2's data** in Settings → Backup removes it along with the rest of the 2.x data.

---

## Data Retention & Deletion

### Automatic Cleanup

- CoPanda automatically deletes unpinned items older than your configured retention period: 7, 30 or 90 days, or Forever (default: **30 days**)
- If you set a history size (256 MB, 512 MB or 1 GB), the oldest unpinned items go first once it is exceeded
- Cleanup runs periodically in the background
- **Pinned items are preserved** regardless of the retention setting

### Manual Deletion

You can delete any clipboard item at any time: select it and press `Delete` on
Windows or `⌘⌫` on a Mac, or use the bin on the card itself.

### Emptying the History

**Settings → History → Empty the history** deletes everything you copied and
keeps what you pinned. It cannot be undone, and nothing leaves your machine
either way.

### Complete Data Removal (Uninstall)

To completely remove all CoPanda data when uninstalling:

**Windows:**

1. Uninstall CoPanda (via Settings → Apps or the standalone uninstaller)
2. Delete the data folder: `%USERPROFILE%\.copanda\`, and the folder you moved it to if you did
3. If you used a version before 3.12, also delete the copy it left in `%LOCALAPPDATA%\CopyPaste\`

**macOS:**

1. Move CoPanda to Trash from Applications
2. Delete the data folder: `~/Library/Application Support/CopyPaste/`, and the folder you moved it to if you did

After these steps, no CoPanda data remains on your system.

---

## Children's Privacy

CoPanda does not knowingly collect any personal information from anyone, including children under 13. The application does not collect personal information from any user — it has no accounts, no registration, and no data transmission.

---

## Microsoft Store Distribution

CoPanda is available through the [Microsoft Store](https://apps.microsoft.com/detail/9NBJRZF3K856). The Store version:

- **Follows the same privacy principles** as the standalone version
- **Makes no background update check** — while Settings is open it asks the Microsoft Store at most every half hour, and the Store delivers the update
- **Uses MSIX packaging** — installs/uninstalls cleanly with Windows standard mechanisms
- **Microsoft Store policies** apply to distribution, but CoPanda itself does not share any data with Microsoft beyond what the Store platform requires for installation and updates

For Microsoft's own privacy practices regarding the Store, refer to [Microsoft's Privacy Statement](https://privacy.microsoft.com/privacystatement).

---

## Open Source Transparency

The best privacy policy is one you can verify. CoPanda is **100% open source** under the [GNU General Public License v3.0](LICENSE):

- 📂 **Full source code:** [github.com/rgdevment/CopyPaste](https://github.com/rgdevment/CopyPaste)
- 🔍 **Audit the code yourself** — every network request, every database write, every file operation
- 🐛 **Report concerns** — [open an issue](https://github.com/rgdevment/CopyPaste/issues) or [email us](mailto:rgdevment@tisty.app)

We encourage security researchers and privacy advocates to inspect the code. See our [Security Policy](SECURITY.md) for responsible disclosure guidelines.

---

## Changes to This Policy

If we ever change this privacy policy, the changes will be:

- Committed to the public repository with a clear commit message
- Reflected in the "Last updated" date at the top
- Documented in the release notes

Since CoPanda is open source, any change to privacy behavior would also be visible as a code change in the public repository before it reaches you.

---

## Contact

If you have questions or concerns about this privacy policy:

- 📧 **Email:** [rgdevment@tisty.app](mailto:rgdevment@tisty.app)
- 🐛 **Issues:** [github.com/rgdevment/CopyPaste/issues](https://github.com/rgdevment/CopyPaste/issues)

---

<div align="center">
  <p><em>Everything local. Your clipboard is yours — I built CoPanda to keep it that way.</em></p>
</div>
