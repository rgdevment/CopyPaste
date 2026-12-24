# Paste as…

The same card can be pasted in another form without changing what is stored. You copied text with bold and need it clean; you copied a colour in hex and your CSS wants `rgb()`; you copied a one-line JSON and want to read it laid out. That's what *Paste as…* is for.

![The Paste as menu on a token](https://raw.githubusercontent.com/rgment-dev/CopyPaste/main/resources/screens/3.2/en-3-paste-as.png)

## The three ways to paste

| Key (Windows · Mac) | What it pastes |
| :-- | :-- |
| `Enter` · `⏎` | The card exactly as you copied it |
| `Shift+Enter` · `⇧⏎` | Just the text, without formatting |
| `Alt+Enter` or `Ctrl+Enter` · `⌥⏎` or `⌘⏎` | Opens the *Paste as…* sheet with the other forms |

In the *Paste as…* sheet:

- move with `↑` `↓` and paste with `Enter`;
- or press a form's **number** (`1` to `9`) to paste it directly;
- `Esc` or `Tab` close the sheet without pasting.

With a large card the sheet opens at once. If a form's preview isn't ready yet, its row says how long it will take (*≈ 3 s · made when you pick it*). If it takes a while once you pick it, you see how much is left, and `Esc` cancels it; the clipboard stays as it was.

## Without opening the panel

Two global shortcuts paste the latest item of your history (the one at the top of the panel) from any app:

- `Alt+Shift+V` (`⌃⇧V` on a Mac) pastes it **as plain text**: text with formatting arrives as just the text, an image as the text CoPanda read in it (nothing, if it has none), and files as their paths.
- `Ctrl+Alt+P` (`⌃⌥P` on a Mac) shows a small **Paste as…** card next to the pointer with the same forms as the sheet. Press a form's number (`1` to `9`), or move with `↑` `↓` and paste with `Enter`; `←` `→` move to an older or newer item of the history; `Esc` or a click outside close it without pasting.

What you choose lands where you were typing. You can change or remove both shortcuts in [[Settings|Settings#keyboard-shortcuts]].

## The forms each kind offers

| Kind | Forms |
| :-- | :-- |
| Formatted text | As plain text · As Markdown |
| Text | As a quote · ALL CAPS · all lowercase |
| JSON | Formatted · Minified · Keys only · As a table |
| Colour | In hex · In `rgb()` · In `hsl()` · By its name |
| Link | In Markdown · Domain only · With its title |
| Code | Without line breaks · Markdown block · Without indentation |
| Token | As a header · Its contents · As curl |
| Image | As JPEG · The text it read |
| File or folder | Its path · Its name |

A form only appears when it makes sense for that card: a colour with no well-known name offers no *By its name*, and an image with no text in it offers no *The text it read*.

## A few examples

**A colour.** You copied `#1E90FF` from a design:

- *In `rgb()`* → `rgb(30, 144, 255)`
- *In `hsl()`* → `hsl(210, 100%, 56%)`
- *By its name* → `dodgerblue`, the colour's CSS name, or the closest one if it's near enough

**A link.** You copied `https://github.com/rgment-dev/CopyPaste`:

- *In Markdown* → `[page title](https://github.com/rgment-dev/CopyPaste)`, if the link came with its title; otherwise the address itself is used as the text
- *With its title* → `page title — https://github.com/rgment-dev/CopyPaste`
- *Domain only* → `github.com`

**A token.** You copied an access token:

- *As a header* → `Authorization: Bearer <token>`
- *As curl* → `curl -H 'Authorization: Bearer <token>' "$URL"`
- *Its contents* → what a JWT carries inside, decoded

**Code.** *Without indentation* removes the indentation shared by every line, ideal when you copied a chunk from the middle of a function. *Markdown block* wraps it in ```` ``` ```` so you can paste it into an issue or a chat.

## Copy without pasting

Sometimes you don't want to paste now: you want something ready on the clipboard to paste yourself later. The card's **copy without pasting** action does exactly that: it puts it on the clipboard and types nothing.

It also helps when the target app won't let another app paste into it.

See also: [[The panel|The-Panel]] · [[Content kinds|Content-Kinds]]
