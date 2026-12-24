# Privacy

**Everything stays on your computer.** CoPanda has no accounts, no cloud and no server that receives what you copy, and today it sends no usage statistics. That is not a marketing promise: the code is open, and you can read it or watch the network while you use it. If it ever sends usage statistics, it will ask you first.

![CoPanda is private by design](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/en-4-privacy.png)

The full policy is in [PRIVACY.md](https://github.com/rgment-dev/CopyPaste/blob/main/PRIVACY.md). This page is the practical summary.

## What is stored and where

Your history lives in one folder, protected by your user account's permissions:

- Windows: `%USERPROFILE%\.copanda\`
- macOS: `~/Library/Application Support/CopyPaste/`

| What | Where |
| :-- | :-- |
| The text you copied, its kind and the formats it came with | `history.db`, `blobs/` |
| Images and other large content, once each | `blobs/` |
| For files and folders, the path. On Windows, an attachment copied without one (from a mail program, a zip or a remote desktop) is kept whole | `history.db`, `blobs/` |
| The address of the web page a copy came from, when the browser gives it | `history.db`, `blobs/` |
| The name and colour you gave a card | `history.db` |
| Which app each item came from | `history.db` |
| When you copied it, when you used it and how many times you pasted it | `history.db` |
| The text read out of images | `history.db` |
| Thumbnails | `thumbs/` |
| Settings | `config.toml` |
| Logs: events and errors, **never what you copied** | `logs/` |

Outside it, CoPanda writes copies in the system's temporary folder when you open, drag or paste a card as a file. Versions before 3.12 also left a copy of your history in `%LOCALAPPDATA%\CopyPaste\`.

## What CoPanda does not store

When an app marks what it copies as secret, CoPanda **leaves it out**: it looks for the mark first, and does not read, store or write to disk what carries it. This is how password managers keep your passwords out of the history.

| System | Marker it honours |
| :-- | :-- |
| Windows | `ExcludeClipboardContentFromMonitorProcessing`, or `CanIncludeInClipboardHistory` set to 0 |
| macOS | `org.nspasteboard.ConcealedType` and `org.nspasteboard.TransientType` |

On a Mac, some password managers add the marker a moment after the text. If it arrives after CoPanda kept the copy, CoPanda takes it back out within about two seconds, so you may see the card for an instant before it leaves.

**The limits, plainly:**

- The marker is set by **the other app**, not by CoPanda. Most password managers set it, but it depends on each one, its version and its settings.
- On a Mac, a marker that arrives more than about two seconds after the text is not seen, and that copy stays.
- Content that only *looks* sensitive is not detected: a password typed into a text file and copied from there is stored like any other text.
- **Test it once with your password manager**: copy a password and check that it does not show up in the panel. Ten seconds, and it tells you more than any list.

If something sensitive slipped in, select it and delete it with `Delete` (`⌘⌫` on a Mac). Tokens have a kind of their own, so `#token` shows them all together.

## The only network request

On its own, CoPanda makes one kind of request, to find out whether a newer version exists:

- **When**: once a day while CoPanda is running, in the background: it looks shortly after it starts and then every hour, but only asks again when its last answer is a day old, or the next hour if the last look failed. Also when you press **Check now**, switch **Get release candidates** or save **Your own update source**. With **Look for updates on its own** off, it asks only when you do one of those things or press **Update**.
- **What**: it downloads a small public file with the number of the latest version. Besides standard headers, the request carries only the version you run (`copypaste/` and the number). **No data of yours is sent.**
- **Where, in order**: your own source if you set one, `www.copanda.app/update/`, `rgment.dev/update/copanda/`, GitHub (`raw.githubusercontent.com`), and the addresses a signed answer announced. It moves to the next one when a source does not answer, its file is not signed by us, or it is older than the last one CoPanda accepted. The two domains are served by Cloudflare and hand the request on to GitHub, so Cloudflare and GitHub see your IP address, as any website you visit does; the download itself comes from GitHub. Whoever maintains CoPanda sees how many version checks arrive, by version and country.
- **Signed**: every file of the feed carries our SLH-DSA signature, checked against a key built into the app. A source that changes it, or serves an old one, is skipped, so a wrong or hostile address can make a look fail and never install anything.
- **Update**: the installer is downloaded only when you press **Update**, or on its own if you turned on **Update automatically**, which installs it the next time CoPanda starts, never while you use it. Its signature is checked against a public key built into the app before anything is installed.
- **Microsoft Store**: nothing runs in the background. While **Settings** is open, at most every half hour or when you press **Check now**, it asks the Store, and reads that same file, to know whether there's an update; the Store delivers it.
- **Turning it off**: **Settings › About › Look for updates on its own** stops the background look and the early download. **Your own update source** lets you point CoPanda at a copy of the feed you trust; it is believed only with our signature.

The links in **Settings › About** (repository, sponsoring, etc.) and the ones you open from a card are opened by your browser because you clicked them; CoPanda does not make those requests.

## Text in images, without the cloud

The text in your screenshots is read by the operating system itself: Windows OCR on Windows, Apple Vision on macOS. Nothing is uploaded to any AI service or any server.

## Logs and reports

The logs (`logs/cp-gui.log` and `logs/cp-panel.log`) hold application events and errors, **never what you copied**, and are not sent anywhere.

**Settings › About › Save a report…** puts the log, the version, your system and your settings into one file, with your user name and home folder blanked out. The names of the tags you created, without the text of their rules, and your own update source are in it, so read it first. It is saved wherever you choose, and you attach it to a bug report only if you want to.

## Windows clipboard history (Win+V)

CoPanda works separately from the Windows clipboard history. Your CoPanda settings do not change Windows', and vice versa. CoPanda never writes to the registry to take Win+V: if you free it yourself to use it with CoPanda, only the shortcut changes, and the Windows history stays as it was.

## Deleting everything

See [[Backup and migration|Backup-and-Migration#a-completely-clean-slate]].
