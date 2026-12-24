# Settings

Open **Settings** from the tray or menu bar icon (right click › *Settings…*), or with `F1` from the panel (`⌘,` on a Mac).

![The Appearance section of Settings](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/en-5-settings.png)

There are no *Save* or *Cancel* buttons: every change applies and is saved on the spot.

Whatever deletes items from the history asks first: a bar at the foot of the window says how many there are and how much space they take, and nothing goes until you confirm. **Cancel**, `Esc` or moving to another section leaves everything as it was.

Settings has seven sections.

## General

**System**

- **Language**: by default, *System*. You can also pick English, Spanish, Simplified Chinese or Traditional Chinese.
- **Start at login**: CoPanda opens when you log in and waits in the tray. It is on from the first run. It needs no administrator rights.
- **Permission to paste** (Mac only): shows whether macOS gave CoPanda the Accessibility permission. Without it, what you pick stays on the clipboard for you to paste. The **Grant** button makes macOS ask you for the permission; after that, you can open System Settings from there. More in [[First steps|First-Steps#on-a-mac-permission-to-paste]].

**Panel**

- **Open the panel at**: *The newest*, or *Where I left it*, the item you had chosen when you closed it.
- **Paste with**: *Single click* or *Double click*. With a single click, `Shift + click` pastes as plain text and the right arrow opens the card.
- **Hide when you click elsewhere**: the panel goes away on its own as soon as you click another window.

## Appearance

The **preview** is always in view, beside the controls, and changes as you adjust.

**Theme**

- **Theme**: *System*, *Light* or *Dark*.
- **Accent colour**: marks the chosen card and what a search finds. Indigo, Blue, Teal, Green, Amber or Rose.
- **High contrast**: stronger text and stronger card edges.
- **Panel colours**: **Customise** opens a colour for each part of the panel (accent, background, text, card, border and highlight), in light and in dark. What you leave empty follows the colours you chose and stays readable on them: the text over the background, the icons, the edges and the scrollbar. The colours you choose are never changed; if two of them end up with too little contrast, a notice tells you. *Reset the colours* clears them all. With *High contrast* on, the panel uses its own colours and sets these aside.

**Text**

- **Text size**: makes the whole panel larger or smaller, text included. Small, Normal, Large or Larger.
- **Font**: the one for the text on the cards and in these settings.
- **Code font**: the one for code and JSON snippets.

**Panel**

- **Panel size**: Normal, Large, or Tall, which takes the full height of the screen.
- **Density**: how many lines a closed card shows. Compact, Normal or Roomy; *List* shows one row per item.
- **Image preview quality**: how sharp the pictures on the cards look. Higher takes more memory and disk.

**Bubble**

- **Full-text bubble**: shows the whole long text of the chosen card, beside the panel. You can change its colour, shape and size.

**Reset the appearance** puts the size, fonts, colours, density and panel size back the way they came.

## Keyboard shortcuts

**Anywhere**

- **Panel shortcut**: the one that opens the panel from anywhere. By default `Ctrl+Alt+V` (Windows) or `⌃⌥V` (Mac); on a new Windows install it's `Ctrl+Alt+Shift+V` if `AltGr+V` types a character on one of your keyboards. **Change**, press the new combination and you are done; *Leave it as it is* cancels.
- **Paste as copied**: `Ctrl+V` (`⌘V` on a Mac), the normal paste of the app you're in. It's there as a reminder and can't be changed.
- **Paste as plain text**: pastes the latest item as text alone, without opening the panel. By default `Alt+Shift+V` (Windows) or `⌃⇧V` (Mac).
- **Paste as…**: shows a small card next to the pointer with the ways to paste the latest item. By default `Ctrl+Alt+P` (Windows) or `⌃⌥P` (Mac).

The last two also have **Remove**, which leaves them *Not set*; the button then says **Set** so you can assign one again.

If you pick a combination another CoPanda shortcut already uses, it isn't accepted and a message tells you why. If another program already uses it, a notice appears on that line with a list of combinations that are free right now.

- **With the panel open**: the list of keys that work while you see it. The full list is in [[Keyboard shortcuts|Keyboard-Shortcuts]].

## Filters

Choose which kinds and which of your tags show up as filters above the panel's list. *How it will look* shows the result.

- **The eye** hides a filter or shows it again. Hiding it deletes nothing: CoPanda always saves every kind and keeps counting them.
- **Order**: *By use* or *By hand*, dragging them or with the arrows. *Reset* brings back the usual order and filters.
- **Your tags**: *+ New* creates one before you put it on anything. A tag no item has can be removed.
- **The pencil** opens a tag's rule, so it is added on its own. Each tag has one:
  - *Contains* looks for a text, whatever its case or accents. *Regex* uses a regular expression, which does tell them apart: `FAC-\d{4,}` finds `FAC-20481`. Start it with `(?i)` to ignore case. It doesn't support `(?=…)`, `(?!…)`, `(?<=…)`, `(?<!…)` or `\1`.
  - Before you save it you see how many items in your history it matches. It looks at the copied text or the file's path, up to the first 64 KB; the text CoPanda reads inside a picture doesn't count.
  - It works on what you copy from then on, also when you copy again something you already had. With *Add it to what is already saved too*, what is already there gets it as well.
  - If you take the tag off a card, the rule doesn't put it back. *Remove the rule* leaves the tag where it already was. A tag only sorts: it doesn't change how long anything lasts.

## History

Beside the title you see how many items there are and how much space they take.

**Limits**

- **Keep**: *Until the computer restarts*, 1 hour, 1 day, 3 days, 1 week, 30 days (default), 90 days, *Forever* or *Other…* for a number of hours, days or weeks. Older items are deleted automatically. Pinned items never expire. With *Until the computer restarts*, every restart deletes all you copied, except what you pinned and the kinds or apps with their own time.
- **History size**: 512 MB, 1, 2, 5 (default) or 10 GB, or no limit. When the limit is reached the oldest goes, whatever it is; pinned items stay. Below it you see how much it takes up today.

**By kind**

One row for each kind, with how many items it holds and how much space they take.

- **Keep**: each kind can have its own time instead of the history's: *Until the computer restarts*, 1 hour, 1 day, 3 days, 1 week, 30 days, 90 days, *Forever*, *Like the history* (default) or *Other…* for a number of hours, days or weeks. The history size limit still applies. On Windows, *Until the computer restarts* counts when you choose **Restart**; shutting down with **fast startup** on does not count, so those items are still there when you turn it back on.
- **The bin** deletes that kind now, without changing its time. Pinned items stay.

**By app**

A rule for one app, for all its kinds or just one, which wins over the one for the kind. It can also be *Don't save*, handy to leave a password manager out. The app is the one that put the copy on the clipboard; when it does not say, the window in front is used, so a screenshot tool can show up under the game you were playing.

**Private windows** (Windows only)

- **Keep what you copy in private windows**: off by default. When you turn it on you choose how long private items are kept. More in [[Privacy|Privacy]].

**Screenshots** (Mac only)

- **Keep screenshots**: the ones macOS saves as a file join your history. Off by default.

**Clear the history**

- **Delete what you copied**: in the last hour, week or month, or everything, and **keeps what you pinned**. It cannot be undone.

## Backup

**Data folder**

- Where your history lives. **Open folder** opens it and **Move…** takes the history, pictures and settings to an empty folder. If you moved it, **Back to the usual one** brings them home.

**Export and import**

- **Export…**: writes a `.cpbackup` file with your whole history: text, images and what you pinned. **Protect with a password** encrypts it.
- **Choose a file…**: imports a `.cpbackup` and **adds** what it holds to what you already have. Nothing is duplicated. If **Keep** is set to anything but *Forever*, it asks first: what is already past that time and has no pin will be deleted. The file is not touched.
- **CopyPaste 2 data**: only shown while there is some on this computer. **Bring the history over** imports it and **Delete its data…** removes it when you no longer want it.

All of this is explained in [[Backup and migration|Backup-and-Migration]].

## About

**Updates**

- The version you have and whether a newer one exists: **Check now** and **Update**, with the progress of the download. The Store updates the Microsoft Store copy.
- **Update automatically**: the new version installs when CoPanda starts, never while you use it.
- **Get release candidates**: **Update** also offers the test versions, which come before a version is finished. It starts on when the copy you have is a test version. Turning it off keeps the one you have until the next stable version replaces it. Not on the Microsoft Store copy.
- **Look for updates on its own**: on by default. Turned off, CoPanda asks nothing in the background and downloads nothing ahead; **Check now** still works. Not on the Microsoft Store copy.
- **Your own update source**: an advanced option, behind **Set up**. An https address that serves CoPanda's signed feed, asked before ours; what it says is believed only with our signature. Leave it empty to use ours. See [[Privacy|Privacy#the-only-network-request]].

**The rest**

- **If something goes wrong**: **Save a report…** and **Open the log**. See [[Troubleshooting|Troubleshooting#putting-together-a-report]].
- **Support**: give it a star, rate it on the Store, sponsor the project or buy me a coffee.
- **Show the welcome**, and links to the repository, the privacy policy, the third-party notices and the licence texts.

## Where settings are stored

In the `config.toml` file inside the data folder:

- Windows: `%USERPROFILE%\.copanda\config.toml`
- macOS: `~/Library/Application Support/CopyPaste/config.toml`

Settings are **not** included in a `.cpbackup`.
