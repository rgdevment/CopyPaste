# Settings

Open **Settings** from the tray or menu bar icon (right click › *Settings…*), or with `F1` from the panel (`⌘,` on a Mac).

![The Appearance section of Settings](https://raw.githubusercontent.com/rgdevment/CopyPaste/main/resources/screens/3.2/en-5-settings.png)

There are no *Save* or *Cancel* buttons: every change applies and is saved on the spot.

Settings has six sections.

## General

**Language**

- **Language**: English or Spanish. By default, *System*: if your computer is set to Spanish (from any country), CoPanda speaks Spanish; in any other language, it speaks English.

**Behaviour**

- **Start at login**: CoPanda opens when you log in and waits in the tray. It is on from the first run. It needs no administrator rights.
- **Hide when you click elsewhere**: the panel goes away on its own as soon as you click another window.
- **Permission to paste** (Mac only): shows whether macOS gave CoPanda the Accessibility permission. Without it, what you pick stays on the clipboard for you to paste. The **Grant** button takes you to System Settings. More in [[First steps|First-Steps#on-a-mac-permission-to-paste]].

## Appearance

**Theme and colour**

- **Theme**: *System*, *Light* or *Dark*.
- **Accent colour**: marks the chosen card and what a search finds. Indigo, Blue, Teal, Green, Amber or Rose.
- **Panel colours**: your own colour for each part of the panel (accent, background, text, card, border and highlight), in light and in dark. What you leave empty follows the accent and the theme. If two colours end up with too little contrast, a notice tells you. *Reset the colours* clears them all. With *High contrast* on, the panel uses its own colours and sets these aside.

**Text**

- **Size**: makes the whole panel larger or smaller, text included. Small, Normal, Large or Larger.
- **Font**: the one for the text on the cards.
- **Code font**: the one for code and JSON snippets.

**Cards**

- **Card height**: how many lines a closed card shows. Compact, Normal or Roomy. Code shows up to two.

The **preview** changes as you adjust. **Reset the appearance** puts everything back the way it came.

## Keyboard shortcuts

**Anywhere**

- **Panel shortcut**: the one that opens the panel from anywhere. By default `Ctrl+Alt+V` (Windows) or `⌃⌥V` (Mac). **Change**, press the new combination and you are done; *Leave it as it is* cancels.
- **Paste as copied**: `Ctrl+V` (`⌘V` on a Mac), the normal paste of the app you're in. It's there as a reminder and can't be changed.
- **Paste as plain text**: pastes the latest item as text alone, without opening the panel. By default `Alt+Shift+V` (Windows) or `⌃⇧V` (Mac).
- **Paste as…**: shows a small card next to the pointer with the ways to paste the latest item. By default `Ctrl+Alt+P` (Windows) or `⌃⌥P` (Mac).

The last two also have **Remove**, which leaves them *Not set*; the button then says **Set** so you can assign one again.

If you pick a combination another CoPanda shortcut already uses, it isn't accepted and a message tells you why. If another program already uses it, a notice appears on that line with a list of combinations that are free right now.

- **What the panel answers to**: the list of keys that work while the panel is open. The full list is in [[Keyboard shortcuts|Keyboard-Shortcuts]].

## History

**Panel filters**

Choose which kinds and which of your tags show up as filters above the list, and in what order: *By use* or *By hand*, dragging them or with the arrows. The eye hides a filter; hiding it deletes nothing and the clip is still saved. *+ New* creates a tag before you put it on anything, and *Reset* brings back the usual order and filters.

**Kinds CoPanda saves**

Each kind of clip has its own switch, on by default. Turn one off and CoPanda stops saving it from then on. Your system clipboard works as always: what you copy still pastes anywhere. What is already saved stays.

**How long each kind is kept**

Each kind you save can have its own time instead of the history's: *Until the computer restarts*, 1 hour, 1 day, 3 days, 1 week, 30 days, 90 days, *Forever*, *Like the history* (default) or *Other…* for a number of hours, days or weeks. Next to each kind you see how many items it holds and how much space they take. If you stop saving a kind that has its own time, that time still applies to what is already saved, and the kind stays in the list until you set it back to *Like the history*. Pinned items never go, and the history size limit still applies.

*By app* adds a rule for one app, for all its kinds or just one, and wins over the rule for the kind. An app rule can also be *Don't save*. The app is the one that put the copy on the clipboard; when it does not say, the window in front is used, so a screenshot tool can show up under the game you were playing. When a shorter time would delete items right away, CoPanda tells you how many and how much space first, and asks.

**What is kept**

- **Keep**: 7 days, 30 days (default), 90 days or Forever. Older items are deleted automatically. Pinned items never expire.
- **History size**: 512 MB, 1, 2, 5 (default) or 10 GB, or no limit. When the limit is reached the oldest goes, whatever it is; pinned items stay. Below it you see how much it takes up today.

**Your data**

- **Data folder**: where your history lives. **Open folder** opens it.
- **Clear the history**: deletes what you copied in the last hour, week or month, or everything, and **keeps what you pinned**. It asks for confirmation and cannot be undone.

## Backup

**Export and import**

- **Export…**: writes a `.cpbackup` file with your whole history: text, images and what you pinned.
- **Choose a file…**: imports a `.cpbackup` and **adds** what it holds to what you already have. Nothing is lost or duplicated.

**The previous version**

- **Bring the history over**: imports what you kept in CopyPaste 2.
- **Delete CopyPaste 2's data**: for when you no longer want it.

All of this is explained in [[Backup and migration|Backup-and-Migration]].

## About

- The version you have and, outside the Microsoft Store, whether a newer one exists: **Check now** and **Update**.
- **Get release candidates**: **Update** also offers the test versions, which come before a version is finished. It starts on when the copy you have is a test version. Turning it off keeps the one you have until the next stable version replaces it. Not on the Microsoft Store copy.
- **Look for updates on its own**: on by default. Turned off, CoPanda asks nothing in the background and downloads nothing ahead; **Check now** still works. Not on the Microsoft Store copy.
- **Your own update source**: an advanced option, folded away. An https address that serves CoPanda's signed feed, asked before ours; what it says is believed only with our signature. Leave it empty to use ours. See [[Privacy|Privacy#the-only-network-request]].
- **If something goes wrong**: **Save a report…** and **Open the log**. See [[Troubleshooting|Troubleshooting#putting-together-a-report]].
- Links to the repository, the privacy policy, the third-party notices and the licence texts.
- **Support**: give it a star, rate it on the Store, sponsor the project or buy me a coffee.
- **Show the welcome again**.

## Where settings are stored

In the `config.toml` file inside the data folder:

- Windows: `%USERPROFILE%\.copanda\config.toml`
- macOS: `~/Library/Application Support/CopyPaste/config.toml`

Settings are **not** included in a `.cpbackup`.
