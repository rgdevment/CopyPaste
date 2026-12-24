# The panel

The panel is CoPanda. It appears with `Ctrl+Alt+V` (Windows) or `⌃⌥V` (Mac) over whatever you were doing, and what you choose is pasted into that same app, not into a window you then have to close.

![The CoPanda panel with the clipboard history](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/en-1-hero.png)

## Searching

The search box has the focus the moment the panel opens: **just type**. No need to click.

Search:

- ignores accents and case: `cancion` finds "Canción";
- looks through what you copied, the **name** you gave a card, and the **text read inside your images** (more in [[Content kinds|Content-Kinds]]);
- shows the thumbnail of a matching image right in the results.

What a word finds:

- **The start of a word**, even half typed: `fact` finds "facts" and "factory".
- **Other forms of the word**, in English and Spanish: `copying` finds "copied", `facturar` finds "facturas" and "Facturación". Each clip is read in the language it is written in.
- **Four or more letters inside a word**: `paste` finds "Copypaste", `config` finds "reconfigure". With three letters or fewer, only the start of a word counts, so a short search does not fill the list.
- **A small typo**, in a word of four letters or more, as long as its first letter is right: `pasword` finds "password".
- **Chinese, Japanese and Korean** anywhere in a phrase: a single character or a fragment finds the phrase that holds it, not only from its start.

Results come closest first: the exact word, then a word that starts the same, then other forms and typos, and last a fragment inside a word. Within each, the newest comes first. Only what was found is highlighted: the fragment, not the whole word.

If nothing turns up, the panel suggests trying fewer letters.

## Filtering by kind

Three ways to narrow the list to one kind of thing:

- **With `#` in the search box.** Type `#image`, `#link`, `#folder`, `#color`… and a space: the word becomes a tag and filters instead of searching. Spanish names work too (`#imagen`, `#enlace`), with or without accents. Combine it with text: `#link github`. The full list of tags is in [[Content kinds|Content-Kinds]].
- **With the strip of kinds** above the list. A click switches kind; turn on the layers button, or hold `Ctrl` (`⌘` on a Mac) while clicking, and clicks **add** kinds instead of swapping them.
- **With the keyboard.** `Tab` and `Shift+Tab` step through the filters. `Alt+G` or `Alt+T` (`⌘G` or `⌘T` on a Mac) open the picker to choose the kind.

With the search box empty, **Backspace** removes the last tag.

And two quick views: `Ctrl+1` shows everything and `Ctrl+2` only what's pinned (`⌘1` and `⌘2` on a Mac).

## Your tags

Besides the kinds CoPanda recognises, you can put your own tags on any card. The **Tags** action (`Ctrl+T` · `⌘3`) opens a sheet: type to search your tags, tick or untick the ones you want, or press `Enter` on *Create* to make a new one. Below it you see the kind CoPanda set, which doesn't change.

Each tag shows on the card and gets its own filter, after the kinds. You can also filter with `#work` in the search box, as long as it isn't the name of a kind or a colour, or with `tag:work`, which always reaches the tag. Several tags together add up, just like kinds. A name that already belongs to a kind or a colour isn't accepted as a tag.

In [[Settings|Settings#filters]] you choose the order of the filters, hide the ones you don't use and give a tag a rule so it is added on its own.

## The list

The newest item is on top, grouped into **Now**, **Today**, **Yesterday** and **Earlier**, and each card shows how long ago you copied it.

Copy the same thing twice and it isn't duplicated: the existing card moves back to the top. The same text is one card whether it comes with formatting or not: a plain copy keeps the card's formatting, and a copy with other styles brings its own.

Each kind is shown the way that suits it, and you can switch the view for each one with the arrow on its filter or with `Ctrl+J` (`⌘J` on a Mac):

| Kind | Views |
| :-- | :-- |
| Images | Grid or rows |
| Video | By its cover or compact |
| Audio | As a waveform or compact |
| JSON | By its keys or raw |
| Files, links and folders | Grouped or newest first |

The panel remembers which view you chose for each kind.

## Opening a card

Press **→** on a card and it unfolds in place with a preview of what it holds: the full text, the image at a larger size, the JSON laid out. **←** folds it back.

An open card shows buttons with their keys: **⏎** to paste, **⇧⏎** to paste as plain text and **Alt ⏎** (`⌥⏎` on a Mac) for [[paste as…|Paste-As]]. You can click them.

A **click** pastes the card straight away. If you prefer a click to open it and a double click to paste it, choose *Double click* in **Settings › General › Paste with**.

## A card's actions

Hover over a card, or select it with the arrow keys, and its actions appear:

| Action | Shortcut (Windows · Mac) | What it does |
| :-- | :-- | :-- |
| **Open** | `Ctrl+O` · `⌘O` | Opens the file, image, link, email or phone number with the app your system already uses |
| **Give it a name** | `F2` or `Ctrl+E` · `⌘E` | A name you can find it by later |
| **Tags** | `Ctrl+T` · `⌘3` | Puts [[your tags|The-Panel#your-tags]] on it or takes them off |
| **Copy without pasting** | `Ctrl+C` · `⌘C` | Puts it on the clipboard for you to paste yourself, later, wherever you like |
| **Paste as** | `Alt+Enter` · `⌥⏎` | Offers other ways to paste it. It's the highlighted action |
| **Pin** | `Ctrl+P` · `⌘P` | Keeps it safe from every automatic cleanup |
| **Delete** | `Delete` · `⌘⌫` | Removes it from the history. If it is pinned, it asks first |

Links open through [TaBear](https://www.tabear.app/) if you have it installed, so it can pick the browser; otherwise in your default browser.

If the file behind a card no longer exists (you deleted or moved it), the card says **Not found** and only lets you name, pin or delete it.

## Naming a card

That terminal command you use every day, your shipping address, your email signature: name them with `F2` and search for them by that name. No more scrolling down the list to find them.

## Pinning

What you pin keeps its place in the list and **nothing removes it on its own**: not your retention period, not the size limit, not *Clear the history*. It only goes if you delete it, and before deleting a pinned item the panel asks if you are sure.

## Dragging into another app

Drag an image, file, folder, audio or video card straight into another app: a web page's upload zone, a chat, an editor or a folder.

An image arrives with the name you gave its card, or a unique one, so an upload form never rejects a second image for having the same name as the first (`image.png`).

## Images in the terminal

Paste an image into a terminal and it arrives as **the path to its file**, which is what a terminal knows how to take. Editors with their own terminal, like VS Code, keep receiving the image.

On Windows, an image pasted into a browser arrives with its own name, the same as when you drag it.

## Closing the panel

**Esc**, or click another window. If you'd rather it didn't close when you click elsewhere, turn off **Settings › General › Hide when you click elsewhere**.

See also: [[Keyboard shortcuts|Keyboard-Shortcuts]] · [[Paste as…|Paste-As]]
