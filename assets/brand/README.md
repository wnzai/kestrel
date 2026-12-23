# Magpie-Rust brand mark (draft)

**Primary: router-tail magpie.** A flat, geometric magpie in black and white whose tail is three routing traces fanning out from one node, standing for the account pool and failover. The middle trace is the only part in rust orange `#F74C00`.
**Alternate (`alt/`): perched magpie.** It faces left, and its long tail splits into three prongs at the tip. One prong is rust orange.

Tile backgrounds: light `#FFFFFF`, dark `#0B0B0E`. Ink is `#0B0B0E` on light and `#FFFFFF` on dark.

| File | Use |
| --- | --- |
| `mark.svg`, `mark-dark.svg` | Square icon, full detail (48 px and up) |
| `mark-small.svg`, `mark-small-dark.svg` | Pixel-tuned variant for 16 to 32 px (thicker traces, no eye or wing) |
| `wordmark.svg`, `wordmark-dark.svg` | Horizontal lockup. The text is outlined Inter Display SemiBold, so no font is needed at runtime |
| `mark-{16,32,48,180,192,256,512,1024}[-dark].png` | Raster sizes. 16 and 32 come from the small variant. 180 is square-cornered because iOS applies its own mask |
| `favicon.ico` | 16, 32 and 48 px |
| `tray-template.png`, `tray-template@2x.png` | macOS menu bar template, 22 and 44 px, black plus alpha only |
| `android-foreground.png/.svg`, `android-background.png` | Adaptive icon layers, 432 px (108 dp at xxxhdpi). The art fits inside the 66 dp safe zone |
| `preview.png` | Review sheet: both marks on light and dark at 16, 32, 88 and 256 px, plus a README-top mock |

## Rebuild

```sh
python3 -m venv /tmp/brand-venv && /tmp/brand-venv/bin/pip install -r src/requirements.txt
# Inter 4.1 (SIL OFL 1.1): https://github.com/rsms/inter/releases/tag/v4.1
export INTER_DIR=/path/to/Inter-4.1/extras/ttf
# macOS with Homebrew cairo: export DYLD_FALLBACK_LIBRARY_PATH=/opt/homebrew/lib
/tmp/brand-venv/bin/python src/build.py && /tmp/brand-venv/bin/python src/preview.py
```

The geometry lives in `src/marks.py`.
