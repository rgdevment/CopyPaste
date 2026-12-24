# Privacy policy

**Last updated:** December 24, 2026

## The short version

What you copy stays on your computer. There is no account and there are no ads.
Today CoPanda sends no usage statistics and no crash reports of its own, and if
that ever changes it will ask you first.

On its own, it checks whether a newer version exists. That request says only
which version you run, and whoever answers it sees your IP address, as with any
website. You can turn it off.

What CoPanda does today is not something you have to take on trust — it is a
property of the code, which is [public and auditable](https://github.com/rgment-dev/CopyPaste).
Run a network monitor against it if you like.

## What is stored, and how

Your history sits in one folder, unless you choose another in Settings ›
Backup:

| System | Folder |
| :-- | :-- |
| Windows, installer and Microsoft Store alike | `%USERPROFILE%\.copanda\` |
| macOS | `~/Library/Application Support/CopyPaste/` |

**Nothing is encrypted.** Your operating system's permissions keep other
accounts out of that folder. A folder you choose yourself keeps its permissions
on Windows, so pick one only you can read. On macOS, CoPanda closes it to other
users.

| What | Where |
| :-- | :-- |
| What you copied, its kind and the formats it came with: text, images and other data. Small ones go in the database and larger ones, up to 64 MB each, in files | `history.db`, `blobs/` |
| The paths of files and folders. On Windows, a file that arrives without a path, such as an attachment copied from a mail program, a zip or a remote desktop, is kept whole | `history.db`, `blobs/` |
| The address of the web page a copy came from, when the browser gives it. Never for a private copy (below) | `history.db`, `blobs/` |
| The application it came from, when you copied and used it, how many times you pasted it and whether it is pinned | `history.db` |
| The name, the colour and the tags you gave it or a rule put on it, and the tags you took off it | `history.db` |
| Details read from it, such as its size or duration, and the text the system read in an image, for the search | `history.db` |
| Previews of images, video, audio and files you copied | `thumbs/` |
| Your settings, with the text the rules of your tags look for | `config.toml` |
| The log (below), and when CoPanda started, updated and made a backup | `logs/` |
| The last version check and the newest feed accepted, and an update downloaded ahead | `update.json`, `feed.json`, `update-package` |
| A history or settings that got damaged, set aside whole. CoPanda does not delete them on its own; the Windows uninstaller does, if you ask it to delete the application data | `history.corrupt-*`, `blobs.corrupt-*`, `thumbs.corrupt-*`, `config.broken-*` |

Outside that folder:

- **Copies in the system's temporary folder**, under `CopyPaste`. When you open
  a card, drag a picture, or paste one as a file, CoPanda writes a copy for the
  other program to read, a private one included. While CoPanda runs, it deletes
  each copy about an hour after its last use. A copy of a private item goes
  about five minutes after its last use, or sooner if you delete a private item
  or one expires. A copy that another program holds open, or that the clipboard
  still points at, waits until it is free. What is left when CoPanda closes goes
  some time after it starts again.
- **The Settings window's own storage**, kept by the system's web view: in
  `%LOCALAPPDATA%\com.rgdevment.copypaste\` on Windows and in WebKit's folders
  in `~/Library/` on macOS.
- **The start with the system**, which is on from the first run. You can turn it
  off in Settings.
- **On Windows, what versions before 3.12 left.** They kept the history in
  `%LOCALAPPDATA%\CopyPaste\`. The first start of 3.12 or later copied it to
  `.copanda` and left the old folder as it was. Nothing you delete now is
  deleted there.

### The log

The log notes events and errors, **never what you copied**. It can name an
application, such as the one in front when a copy was refused. It takes about 4
MB at most, stays on your computer and leaves it only in a report you share.

### What else it reads

- **The text in your pictures** is read by the operating system, on your
  computer: Windows OCR on Windows, Apple Vision on macOS.
- **The files and folders you copy**, where they are: the text in a picture, the
  waveform of a sound, details such as a size or a duration, and how many items
  a folder holds. Windows makes the previews of files. CoPanda makes only those
  of pictures in a card with several files: on macOS always, and on Windows when
  the system has none. The history keeps what it finds, not the file.
- **The application in front**, to know where a copy came from and how to paste.
- **Your screenshots, on macOS**, if you turn on **Keep screenshots**, which is
  off until you do. CoPanda then watches the folder where macOS saves them.
- **CopyPaste 2's history**, only when you ask to import it.

On macOS it needs your permission in the system's settings to paste for you
(Accessibility) and to read the clipboard. The system can also ask before
CoPanda reads a folder or a disk, for the screenshots saved there or for a file
you copied from it.

## What CoPanda does not do

- Does not send what you copy, or anything about it, anywhere.
- Does not create accounts or profiles.
- Does not use cookies, analytics, advertising, or tracking of any kind in the app.
- Does not share your data with third parties on its own.
- Does not upload crash reports.
- Does not make background network calls beyond those named here.
- Does not sync between computers.
- Does not send your pictures or your text to any AI service.

## The request CoPanda makes on its own

This is the version check. A copy from the Microsoft Store does not make it on
its own; see the next section.

| | |
| :--- | :--- |
| **Why** | To tell you a newer CoPanda exists |
| **What it asks for** | `release-manifest.json` and its signature, `release-manifest.json.minisig2`, from the first of these that answers with a file it can believe, in this order: your own source, if you set one; `https://www.copanda.app/update/`; `https://rgment.dev/update/copanda/`; `https://raw.githubusercontent.com/rgment-dev/CopyPaste/manifest/`; and the addresses a signed file announced, four at most |
| **Who sees it** | The two domains are served through Cloudflare and redirect to GitHub, so both see it. The third address is GitHub's. Your own source is whoever runs it. Whoever maintains CoPanda sees how many version checks arrive, by version and country |
| **What it sends** | A GET with your IP address, as any request has, and `copypaste/<version>`. When a file does not verify, it is asked for once more with the time added, so no cache answers. Nothing is uploaded |
| **How often** | It looks 20 seconds after CoPanda starts, every hour, and when Settings opens, but asks only when the last answer is a day old or came from another version. It asks at once when you press **Check now**, switch **Get release candidates** or save your own source |
| **Timeout** | 10 seconds for each request, and 30 seconds for the whole look |
| **If it fails** | It tries again at the next turn |
| **How to turn it off** | **Look for updates on its own**, in Settings › About. After that it asks only when you do one of the three things above or press **Update** |

**Everything is signed.** Each file of the feed carries an SLH-DSA signature
(minisign), checked against public keys built into your copy. It names the file
and the application, so one cannot stand in for another. A source whose file
does not verify, or is older than the newest one already accepted, is skipped.

**Your own source** is an `https` address that serves the same signed files. It
is asked first and held to the same checks, so a wrong address can only fail.

## If CoPanda came from the Microsoft Store

That copy makes no check in the background. While Settings is open, at most
every half hour or when you press **Check now**, it asks the Store, through
Windows, whether there is an update. It may also read the feed above, to know
whether a newer version exists.

The Store downloads and installs the update.

The Store gives the developer figures added up over many computers, such as
downloads, crashes and versions. They come from Microsoft, not from CoPanda.

What Microsoft does with what the Store sees is in [its privacy
statement](https://privacy.microsoft.com/privacystatement).

## The requests only you can start

**Update** reads the signed channel file for the version you were offered,
`latest.json` or `candidate.json`, from the same addresses. Then it downloads
the installer from a GitHub release of that very version, and checks its
signature, which says whose it is, before installing it. GitHub sees your IP
address, the name of the file, which tells your system, and the updater's own
name, `tauri-plugin-updater`.

**If you turned on Update automatically** (off until you do, and not on a Store
copy), that same download follows a check by itself. It installs the next time
CoPanda starts, never while you use it, and that start reads the feed again.

Copies from winget and Homebrew update the same way. The Windows installer
downloads WebView2 from Microsoft if your system lacks it.

A link you open from a card, or from Settings, opens in your browser because you
pressed it. If [TaBear](https://www.tabear.app/) is installed, CoPanda hands it
the address so it can ask which browser to use. CoPanda does not request those
pages.

## What an application marks as secret

When an application marks what it copies as secret, CoPanda leaves it out: it
looks for the mark first, and what carries it is not read, kept or written to
disk. This is how password managers keep their passwords out of a history.

| System | Marks it honours |
| :-- | :-- |
| Windows | `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` set to 0, and others that older tools use |
| macOS | `org.nspasteboard.ConcealedType`, `org.nspasteboard.TransientType`, and others that some password managers use |

**On macOS, some password managers add the mark a moment after the text.** If it
arrives once the copy was kept, CoPanda takes that copy back within about two
seconds. During that time the card can show in the panel.

The limits, plainly:

- **The other application sets the mark, not CoPanda.** Most password managers
  do, but it depends on each one, its version and its settings.
- **On macOS, a mark that arrives later than about two seconds is not seen**,
  and that copy stays.
- **What only looks sensitive is not detected.** A password copied from a text
  file is stored like any other text.
- **Check yours once:** copy a password and see that no card appears.

CoPanda and the Windows clipboard history (`Win+V`) are apart: the settings of
one do not change the other.

## Private browser windows, on Windows

Browsers mark what you copy in a private window too, so CoPanda leaves it out.
**Keep what you copy in private windows**, in Settings › History, changes that
for Google Chrome, Microsoft Edge, Brave, Vivaldi and Opera. It is off until you
turn it on, and it asks you to confirm.

**With it on, what you copy from a web page in those windows is kept, passwords
shown on the page included**, such as the ones in a password manager's web
vault.

A copy counts as private only when all of these hold:

- None of the other marks above is there. They always win.
- `CanIncludeInClipboardHistory` is set to 0.
- The clipboard belongs to `chrome.exe`, `msedge.exe`, `brave.exe`,
  `vivaldi.exe` or `opera.exe`.
- The browser gives an `http` or `https` address for it. That address decides
  and is not kept.

So these stay out even with it on: password managers, the browsers' own password
lists, the address bar, and Firefox and the browsers built on it, whose mark is
the same one password managers use.

How long they stay is up to you, under **Keep private items**:

- **When the private window closes**, the choice when you turn it on, and after
  12 hours in any case. To know it, CoPanda notes the window and the process in
  front, never the window's title. When it cannot tell which window it was, the
  12 hours apply.
- **12 hours**, **7 days** or **Same as the history**, counted from the moment
  you copied it.

A private item is left out of backups, and deleting it takes its whole record
out of the history. Pinning it, or copying the same thing outside a private
window, turns it into a regular one.

On macOS this setting does not exist. Chrome's private windows there put no mark
on what they copy, so CoPanda keeps it like any other copy. Firefox's do, and
stay out.

## Backups

A backup is made only when you ask, where you choose, and never leaves your
computer on its own. It is one `.cpbackup` file with your whole history, pinned
items and page addresses included. Private items and your settings are not in
it.

**It is as sensitive as the history itself.** You can protect it with a password
when you export it; [SECURITY.md](SECURITY.md#a-backup-with-a-password) tells
how. If you forget the password, nobody can open the backup.

A backup with a password is put together in a working folder next to your
history, which is not encrypted either, and only the encrypted file is written
where you choose. Restoring one works the same way. The working folder is deleted
when the backup or the restore ends, and if CoPanda closes halfway, the next time
it starts.

Importing one adds to the history you have. It never overwrites anything, and the
file is not touched. What is already past the time you keep things for, and has
no pin, is deleted.

## A report for a bug

**Save a report…**, in Settings › About, writes a text file where you choose. It
is made on your computer and **never sent anywhere**.

It holds:

- The version of CoPanda, where it is installed, how long it has been running,
  and when it last updated and made a backup.
- Your system and its version.
- Your settings, the names of the tags you created and your own update source
  included, but not the text the rules of your tags look for.
- How many items the history holds and how much they take, never what they are.
- The crashes, restarts and failed pastes of the last day, and the log.

It leaves out what you copied, your user name and your home folder, which are
blanked out, a data folder of your own, written as `<data>`, and the names of
the fonts you chose. **Read it before you share it.**

## Deleting your data

- **On its own.** What you did not pin goes 30 days after you last copied or
  used it, or after the time you choose: from one hour to never, or at every
  restart of the computer. Past the size you set, 5 GB unless you change it, the
  oldest goes first. A kind or an application with a time of its own keeps to it.
  It looks every hour, and more often when you keep things for a short time.
- **One card.** Select it and press `Delete`, or `⌘⌫` on a Mac, or use the bin
  on the card.
- **Many at once.** **Clear the history**, in Settings › History, deletes what
  you copied in the time you choose and keeps what you pinned.

Deleting erases the content. A record without it stays, with its dates and an
internal identifier, and nothing about what it was. It does not reach the copies
outside the history: your backups, a damaged history set aside or the folder of
versions before 3.12. The copies in the temporary folder go as told above.

**Uninstalling leaves your history in place**, unless you ask for more on
Windows.

On Windows, the uninstaller takes the program, its shortcuts and the start with
the system. If you check **Delete the application data**, it also deletes:

- The history with its files and previews, the settings and the logs, also in
  the folder you chose for them.
- The damaged histories and settings set aside, the updates downloaded and the
  copies in the temporary folder.
- The Settings window's own storage, and what versions before 3.12 left.

If the Microsoft Store copy is installed too, it deletes only the Settings
window's storage, because both copies share the rest. It never touches the
history of CopyPaste 2, or files that are not CoPanda's in those folders.

On a Mac, moving CoPanda to the Trash takes only the application.

To remove by hand what stays, delete these folders after uninstalling, where
they exist, and the one you moved your history to:

| System | What to delete |
| :-- | :-- |
| Windows | `%USERPROFILE%\.copanda\`, `%LOCALAPPDATA%\CopyPaste\`, which also holds the history of CopyPaste 2 if you used it, `%LOCALAPPDATA%\com.rgdevment.copypaste\` and `%TEMP%\CopyPaste\` |
| macOS | `~/Library/Application Support/CopyPaste/`, `~/Library/Application Support/com.rgdevment.copypaste/` from CopyPaste 2, `~/Library/Preferences/com.rgdevment.copypaste.plist`, `~/Library/Saved Application State/com.rgdevment.copypaste.savedState`, the folders named `com.rgdevment.copypaste` in `~/Library/WebKit/` and `~/Library/Caches/`, and `CopyPaste` in the folder that `echo $TMPDIR` shows in Terminal |

On a Mac, also take CoPanda out of System Settings › General › Login Items if it
is still there.

Backups and reports you saved stay where you saved them.

## Children's privacy

CoPanda collects no personal information from anyone, of any age. There are no
accounts and no registration.

## Changes to this policy

Any change is committed to the public repository with a clear message, updates
the date above, and appears in the release notes. Because the project is open
source, a change in privacy behaviour would be visible as a code change before
it ever reached you.

## Contact

Write to <rgdevment@tisty.app>. For a security problem, follow
[SECURITY.md](SECURITY.md).
