# Magpie-Rust brand mark (draft)

The mark is a left-facing magpie in soft geometry, with its body tilted slightly up. It has a round, compact head, a short strong beak, and a black head and breast. The white belly and a small white shoulder patch at the wing root are negative space. The body narrows smoothly into a two-layer tail with no gap at the join. The upper layer is longer and narrower, and the lower layer is shorter and wider. The tail ends in three equal-length thin strands fanned 30 degrees apart, and only the middle strand is rust orange `#F74C00`. The art sits inside a 31/256 (about 12%) safe margin so macOS and Android corner masks do not clip it.

On the dark tile the bird is white. The belly and shoulder patch stay white, and a thin `#0B0B0E` outline separates them from the body.

The 16 to 32 px variant (`mark-small*.svg`) is drawn on a 16 x 16 pixel grid. It keeps the round head, the body, a white belly band on whole pixel rows and one orange tail strand, with no shoulder patch. At 16 px the bird covers 64% of the tile.

`src/history/r2/` holds the round-2 soft mark. It is used only for the before/after row in `preview.png`.

Tile backgrounds: light `#FFFFFF`, dark `#0B0B0E`. Ink is `#0B0B0E` on light and `#FFFFFF` on dark.

| File | Use |
| --- | --- |
| `mark.svg`, `mark-dark.svg` | Square icon, full detail (48 px and up) |
| `mark-small.svg`, `mark-small-dark.svg` | Pixel-grid variant for 16 to 32 px: silhouette, white belly, one orange strand |
| `wordmark.svg`, `wordmark-dark.svg` | Horizontal lockup. The text is outlined Inter Display SemiBold, so no font is needed at runtime |
| `mark-{16,32,48,180,192,256,512,1024}[-dark].png` | Raster sizes. 16 and 32 come from the small variant. 180 is square-cornered because iOS applies its own mask |
| `favicon.ico` | 16, 32 and 48 px |
| `tray-template.png`, `tray-template@2x.png` | macOS menu bar template, 22 and 44 px, black plus alpha only |
| `android-foreground.png/.svg`, `android-background.png` | Adaptive icon layers, 432 px (108 dp at xxxhdpi). The art fits inside the 66 dp safe zone |
| `preview.png` | Review sheet: the mark on light and dark at 16, 32, 88 and 256 px, a before/after comparison with round 2, a README-top mock, and a browser-tab line-up next to common project favicons |

## Rebuild

```sh
python3 -m venv /tmp/brand-venv && /tmp/brand-venv/bin/pip install -r src/requirements.txt
# Inter 4.1 (SIL OFL 1.1): https://github.com/rsms/inter/releases/tag/v4.1
export INTER_DIR=/path/to/Inter-4.1/extras/ttf
# macOS with Homebrew cairo: export DYLD_FALLBACK_LIBRARY_PATH=/opt/homebrew/lib
# Optional, for the favicon line-up in preview.png (reference icons are not committed):
export FAVICON_DIR=/path/to/favicons
/tmp/brand-venv/bin/python src/build.py && /tmp/brand-venv/bin/python src/preview.py
```

The geometry lives in `src/marks.py`.
