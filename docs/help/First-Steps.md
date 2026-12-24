# First steps

## The welcome tour

The first time you open CoPanda it shows a short welcome. You can skip it, but it takes a minute:

1. **The shortcut.** It asks you to try it right there: press `Ctrl+Alt+V` (Windows) or `⌃⌥V` (Mac) and the panel opens. On keyboards where `AltGr+V` types a character, the welcome shows you `Ctrl+Alt+Shift+V`. If another program already uses that combination, it offers others that are free on your computer.
2. **Where to find it.** CoPanda has no main window: it lives next to the clock.
3. **How to use it.** Type to search, Enter to paste, and not much more.

If you're coming from CopyPaste 2, it also offers to bring your old history over. You can say *Not now* and do it later from **Settings › Backup**. More in [[Backup and migration|Backup-and-Migration]].

Want to see it again? **Settings › About › Show the welcome**.

## On a Mac: permission to paste

To paste into the app you were in, macOS needs you to allow CoPanda under **Accessibility**. The welcome tour walks you through it:

1. Press **Allow**. macOS shows a notice: choose **Open System Settings**.
2. Under **Privacy & Security › Accessibility**, turn on **CoPanda**.
3. Come back to CoPanda: it carries on by itself.

CoPanda **does not read what you type**: the permission only lets it send `⌘V` when you choose something.

Without the permission, everything works the same except the last step: what you choose stays on the clipboard and you paste it yourself with `⌘V`.

> [!TIP]
> If CoPanda was already turned on under Accessibility and still won't paste, remove it from the list with **−** and add it again. It sometimes happens after an update.

macOS may also ask whether CoPanda can read the clipboard. Answer **Allow**: otherwise it can't keep what you copy.

## Where it lives

| | Windows | macOS |
| :-- | :-- | :-- |
| **Where** | The system tray, bottom right, next to the clock | The menu bar, top right |
| **Click** | Opens the panel | Opens the panel |
| **Right click** | Menu: *Show the panel*, *Settings…*, *Restart the panel*, *Quit CoPanda* | The same menu |

On Windows, if you don't see the icon, check the hidden-icons arrow and drag it onto the taskbar to keep it in view. On a Mac with many icons it can hide behind the notch.

## Your first paste

1. Copy three or four different things: some text, a link, a screenshot.
2. Go anywhere you can type: a chat, an email, a document.
3. Press `Ctrl+Alt+V` (or `⌃⌥V`). The panel appears with the latest item on top.
4. Move with the arrow keys, or type to search.
5. Press **Enter**. Your choice is pasted where you were and the panel closes.

Wanted just the text, without bold or colours? Use **Shift+Enter** (`⇧⏎`). Wanted another form, like the colour in `rgb()` or the JSON formatted? Use **Alt+Enter** (`⌥⏎`). That's [[Paste as…|Paste-As]].

To close the panel without pasting: **Esc**, or click outside it.

## Start with your computer

**Settings › General › Start at login**. CoPanda opens when you log in and waits in the tray or menu bar. No administrator rights needed.

- On Windows, if the switch doesn't respond, check *Settings › Apps › Startup*: Windows has the last word there.
- On macOS, you may need to allow it in *System Settings › General › Login Items*.

## Next

- [[The panel|The-Panel]]: everything you can do with what you copied.
- [[Keyboard shortcuts|Keyboard-Shortcuts]]: the full list.
- [[Settings]]: how long to keep things, the theme, the text size.
