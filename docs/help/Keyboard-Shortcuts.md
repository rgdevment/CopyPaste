# Keyboard shortcuts

CoPanda leaves `Ctrl+V` to the app you're in and has three global shortcuts of its own: one opens the panel, and two paste the latest item without opening it. On a Mac the panel answers to Mac keys: `⌘` where Windows uses `Ctrl`.

You can also see this list inside the app, in **Settings › Keyboard shortcuts**.

## From any app

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| `Ctrl+V` | `⌘V` | Normal paste. CoPanda doesn't intercept it |
| `Ctrl+Alt+V` | `⌃⌥V` | Open the panel |
| `Alt+Shift+V` | `⌃⇧V` | Paste the latest item as plain text, without opening the panel |
| `Ctrl+Alt+P` | `⌃⌥P` | Show the *Paste as…* card for the latest item |

**Paste as plain text** pastes the latest item of your history (the one at the top of the panel) as text alone, without formatting. Text with formatting arrives as just the text; an image, as the text CoPanda read in it (if it has none, nothing is pasted); files, as their paths.

**Paste as…** shows a small card next to the pointer with the ways to paste the latest item, the same ones the panel's [[Paste as…|Paste-As]] sheet offers for it. What you choose lands where you were typing.

On some Windows keyboards, such as Hungarian, Czech, Slovak or Croatian, `AltGr+V` types `@`, and to Windows `AltGr` is the same as `Ctrl+Alt`. If one of your keyboards types a character there when you first install CoPanda, the panel opens with `Ctrl+Alt+Shift+V`, so you can keep typing it. If you were already using CoPanda, your shortcut doesn't change: **Settings › Keyboard shortcuts** tells you and suggests others.

### Changing the global shortcuts

**Settings › Keyboard shortcuts › Anywhere**, then **Change** on the line you want and press the new combination. *Paste as plain text* and *Paste as…* also have **Remove**, which leaves them *Not set*; **Set** assigns one again. *Paste as copied* is `Ctrl+V` itself and appears there only as a reminder.

If another CoPanda shortcut already uses the combination, CoPanda doesn't accept it and tells you. If another program already uses it, CoPanda tells you and suggests combinations that are free on your computer.

On Windows the combination can also use the Windows key, even with just one more key: `Win+J`, for example. Windows keeps most of those for itself (`Win+E`, `Win+L`, `Win+V`…); when it does, the key you press never reaches CoPanda, or CoPanda can't take it and tells you so.

### Opening the panel with Win+V

`Win+V` opens the Windows clipboard history, and Windows doesn't give it up on its own. CoPanda doesn't take it from Windows either: it doesn't touch that registry value or watch the keyboard. If you want `Win+V` to open CoPanda, free it yourself in Windows:

1. Open PowerShell or a terminal and run:

   ```powershell
   reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v DisabledHotkeys /t REG_SZ /d V /f
   ```

   If `DisabledHotkeys` already has letters (another app or you used it before), add `V` to them instead of replacing them.
2. Restart Windows Explorer: in Task Manager, right-click **Windows Explorer** and choose **Restart**. Signing out and back in also works.
3. In CoPanda, **Settings › Keyboard shortcuts**, **Change** on **Panel shortcut**, and press `Win+V`.

Only the shortcut changes. The Windows clipboard history stays as it was in **Settings › System › Clipboard**, and you can still open it from there.

**To undo it**, first give CoPanda another shortcut, so it lets go of `Win+V`. Then delete the value and restart Windows Explorer again:

```powershell
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v DisabledHotkeys /f
```

If you had other letters in `DisabledHotkeys`, remove only the `V` instead of deleting the value.

> [!NOTE]
> In CopyPaste 2 the shortcut was `Ctrl+Alt+C`. In 3 it's `Ctrl+Alt+V`.

## In the panel

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| *type* | *type* | Search. The search box always has the focus |
| `↑` `↓` | `↑` `↓` | Move through the list. From the first card, `↑` reaches the notice of a new version |
| `Page Up` · `Page Down` | `fn↑` · `fn↓` | Move one page up or down |
| `Home` · `End` | `fn←` · `fn→` | Go to the start or the end (with the search box empty) |
| `Enter` | `⏎` | Paste the selected item |
| `Shift+Enter` | `⇧⏎` | Paste as plain text |
| `Alt+Enter` · `Ctrl+Enter` | `⌥⏎` · `⌘⏎` | Open or close *Paste as…* |
| `Ctrl+C` | `⌘C` | Copy it without pasting. With text selected in the search box, it copies that text |
| `→` | `→` | Open the card; again, see it large. With words in the search box, the cursor has to be at the end |
| `←` | `←` | Go back one step: from the large view to the card, and from there to the list |
| Click | Click | Paste that card |
| `Shift` + click | `⇧` + click | Paste it as plain text |
| `Ctrl+P` | `⌘P` | Pin or unpin |
| `F2` · `Ctrl+E` | `F2` · `⌘E` | Give it a name |
| `Ctrl+T` | `⌘3` | Put your tags on it or take them off |
| `Ctrl+O` | `⌘O` | Open it outside, with its app |
| `Delete` | `⌘⌫` | Delete it (with the search box empty). A pinned one asks first. On Windows it also deletes with words in the search box, if you chose the card with the arrows |
| `Ctrl+Shift+Delete` | `⌘⇧⌫` | Clear the history by period |
| `Esc` | `Esc` | Close the open sheet or card; with none open, the panel |
| `F1` | `⌘,` · `F1` | Open Settings |

If you choose *Double click* in **Settings › General › Paste with**, a click opens the card, another one closes it and a double click pastes it.

## Filters

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| `#image` · `#folder` | `#image` · `#folder` | Filter by kind from the search box |
| `Backspace` | `⌫` | Remove the last tag (with the search box empty) |
| `Tab` · `Shift+Tab` | `⇥` · `⇧⇥` | Step through the filters |
| `Ctrl` + click a kind | `⌘` + click a kind | Add kinds instead of switching |
| `Ctrl+1` · `Ctrl+2` | `⌘1` · `⌘2` | Everything · pinned only |
| `Alt+G` · `Alt+T` | `⌘G` · `⌘T` | Choose the kind from the keyboard |
| `Ctrl+J` | `⌘J` | Change the view of the chosen kind |

## In a copy of several files

Open the card and choose a file with the arrows:

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| `←` `→` `↑` `↓` | `←` `→` `↑` `↓` | Choose a file |
| `Space` | `Space` | Mark it, to paste only the marked ones |
| `Ctrl+C` · `Ctrl+O` | `⌘C` · `⌘O` | Copy or open only that file |
| `Delete` | `⌘⌫` | Take only that file out of the copy |

## In the large view

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| `↑` `↓` | `↑` `↓` | Go to the previous or the next card |
| `Page Up` · `Page Down` | `fn↑` · `fn↓` | Scroll the text |
| `←` | `←` | Go back to the card |

## In the "Paste as…" sheet

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| `↑` `↓` · `Enter` | `↑` `↓` · `⏎` | Pick a form and paste it |
| `1` – `9` | `1` – `9` | Paste that form directly |
| `Esc` · `Tab` | `Esc` · `⇥` | Close the sheet |

## In the "Paste as…" card

The card that `Ctrl+Alt+P` (`⌃⌥P`) shows next to the pointer:

| Windows | macOS | What it does |
| :-- | :-- | :-- |
| `↑` `↓` · `Enter` | `↑` `↓` · `⏎` | Pick a form and paste it |
| `1` – `9` | `1` – `9` | Paste that form directly |
| `←` · `→` | `←` · `→` | Move to an older · newer item of the history |
| `Esc` · click outside | `Esc` · click outside | Close the card without pasting |

## On an open card

An open card shows buttons with their keys. You can click them:

| Button | What it does |
| :-- | :-- |
| `⏎` | Paste |
| `⇧⏎` | Paste as plain text |
| `Alt ⏎` · `⌥⏎` | Paste as… |

See also: [[The panel|The-Panel]] · [[Paste as…|Paste-As]]
