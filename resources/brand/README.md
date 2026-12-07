# CoPanda brand

The icon is a stack of cards with the CP mark on top. Every PNG comes from the SVGs here.

| Folder | What it holds |
| :-- | :-- |
| `svg/` | `copanda.svg` (mark without a base, for the web and the README), `copanda-animated.svg` (the cards open; honours `prefers-reduced-motion`), `copanda-mac.svg` (macOS icon with its rounded base), `copanda-menubar.svg` (18×18 single-ink template), `favicon.svg` (small-size variant: two cards, larger CP) |
| `svg/small/` | `copanda-{16,20,24,30,32,36,40,48}.svg`: the CP alone on one card, drawn on the pixel grid for each size; packed into `app/src-tauri/icons/small.ico`, which the Windows taskbar buttons and the tray use when the icon is small. The same frames are the Store package's `Square44x44Logo.targetsize-{16…48}` in `app/src-tauri/icons/msix/`, since a packaged app's taskbar button takes those and not the window's icon; 64, 96 and 256 there are the full logo |
| `png/` | `copanda-{16…1024}.png` without a base (48 px and below use the small variant) and `copanda-mac-{16…1024}.png` with the base |
| `favicon/` | `favicon.ico` (16, 32, 48), `favicon.svg`, 16 and 32 px PNGs, `apple-touch-icon.png` (180 px, opaque) |
| `copanda-*.svg` | The panda guardian mascot, which the app shows in Welcome and About and the site syncs from here |

The app's own icons (bundle, taskbar, Dock, tray and menu bar) live in `app/src-tauri/icons/`, built from the same SVGs.
Earlier icons are kept in `resources/legacy/` by version: `v1`, `v2` and `v3` (the 3D stack the app used before).

## Colours

The SVGs in `svg/` and `favicon/` can be recoloured with CSS variables when inlined or loaded with `<object>` (not with `<img>`).

| Variable | Paints | Default |
| :-- | :-- | :-- |
| `--cp-a` | gradient start | `#19a3dc` |
| `--cp-mid` | gradient middle | `#4a46d4` |
| `--cp-b` | gradient end | `#8a2be2` |
| `--cp-glyph` | the CP (only `copanda.svg` and `favicon.svg`) | `#ffffff` |

## Named layers

`#stack` > `#card-3`, `#card-2`, `#card-1` (back to front) and `#mark` > `#p`, `#c`.
