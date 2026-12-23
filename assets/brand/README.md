# Magpie-Rust brand mark (draft)

Both marks show a left-facing magpie whose body tilts up and whose tail sweeps toward the lower right. Each has a round, compact head, a short strong beak, and a black head and breast. The white belly and the white shoulder patch are negative space. The tail is longer than the body, drawn in two layers, and ends in three thin strands fanned like a routing fork. Only the middle strand is rust orange `#F74C00`.

**Primary: faceted magpie.** Every edge is straight, giving geometric facets.
**Alternate (`alt/`): soft-geometry magpie.** The same pose and tail, built from a circular head and smooth arcs.

The 16 to 32 px variants (`mark-small*.svg`) are redrawn on a 16 x 16 pixel grid. They keep only the silhouette, the white belly and one orange tail strand.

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
| `preview.png` | Review sheet: both marks on light and dark at 16, 32, 88 and 256 px, a README-top mock, and a browser-tab line-up next to common project favicons |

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
