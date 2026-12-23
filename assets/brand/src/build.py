import sys, io, os, cairosvg
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import primary, backup, INK, ACC, WHITE
from PIL import Image
import build_text

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__))); os.makedirs(OUT, exist_ok=True)

def svg_doc(inner, vb, title, w=None, h=None):
    size = f' width="{w}" height="{h}"' if w else ''
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}"{size} role="img" aria-labelledby="t">\n'
            f'  <title id="t">{title}</title>\n  {inner}\n</svg>\n')

def png(svg, w, h=None):
    return Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg.encode(), output_width=w, output_height=h or w))).convert('RGBA')

TITLE = 'Magpie-Rust'
def tile(fn, dark, small=False, rx=56):
    bg, ink, paper = (INK, WHITE, INK) if dark else (WHITE, INK, WHITE)
    return f'<rect width="256" height="256" rx="{rx}" fill="{bg}"/>' + fn(ink, paper, small=small)

# --- square marks ---
for name, fn, dir_ in (('primary', primary, OUT), ('alt', backup, os.path.join(OUT, 'alt'))):
    os.makedirs(dir_, exist_ok=True)
    for dark in (False, True):
        sfx = '-dark' if dark else ''
        open(f'{dir_}/mark{sfx}.svg', 'w').write(svg_doc(tile(fn, dark), '0 0 256 256', TITLE, 256, 256))
        open(f'{dir_}/mark-small{sfx}.svg', 'w').write(svg_doc(tile(fn, dark, small=True), '0 0 256 256', TITLE + ' (16-32 px)', 256, 256))

# --- raster sizes (primary) ---
for s in (16, 32, 48, 180, 192, 256, 512, 1024):
    small = s <= 32
    rx = 0 if s == 180 else 56   # apple-touch-icon: iOS applies its own mask
    for dark in (False, True):
        sfx = '-dark' if dark else ''
        png(svg_doc(tile(primary, dark, small, rx), '0 0 256 256', TITLE), s).save(f'{OUT}/mark-{s}{sfx}.png', optimize=True)

# favicon.ico with 16/32/48
ico = [png(svg_doc(tile(primary, False, s <= 32), '0 0 256 256', TITLE), s) for s in (16, 32, 48)]
ico[2].save(f'{OUT}/favicon.ico', format='ICO', sizes=[(16, 16), (32, 32), (48, 48)], append_images=ico[:2])

# --- macOS menu-bar template: black + alpha, belly knocked out ---
def template(px):
    art = primary('#000000', '#FFFFFF', acc='#000000', small=True, margin=4)
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">{art}</svg>'
    im = png(svg, px)
    out = Image.new('RGBA', im.size, (0, 0, 0, 0))
    pix = []
    for r, g, b, a in im.get_flattened_data():
        lum = (r + g + b) / 765
        pix.append((0, 0, 0, round(a * (1 - lum))))
    out.putdata(pix)
    return out
template(22).save(f'{OUT}/tray-template.png', optimize=True)
template(44).save(f'{OUT}/tray-template@2x.png', optimize=True)

# --- Android adaptive icon (432 px = 108 dp @ xxxhdpi, safe zone = 66 dp circle) ---
# Scale the art so its farthest drawn pixel sits on the 66 dp safe-zone circle
# (radius 33 dp around the 54 dp center), measured from a test render.
fg_art = primary(INK, WHITE)
def _fg(scale):
    off = 54 - 128 * scale
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 108 108">'
            f'<g transform="translate({off:.3f} {off:.3f}) scale({scale:.5f})">{fg_art}</g></svg>')
import math
probe = png(_fg(60 / 256), 432).getchannel('A')
rmax = max(math.hypot(x - 216, y - 216) for y in range(0, 432, 2) for x in range(0, 432, 2) if probe.getpixel((x, y)) > 0)
fg = _fg(60 / 256 * 130 / rmax)   # 130 px of the 132 px safe radius, small cushion
png(fg, 432).save(f'{OUT}/android-foreground.png', optimize=True)
Image.new('RGBA', (432, 432), WHITE).save(f'{OUT}/android-background.png', optimize=True)
open(f'{OUT}/android-foreground.svg', 'w').write(svg_doc(fg[fg.index('<g'):fg.rindex('</svg>')], '0 0 108 108', TITLE + ' adaptive foreground', 108, 108))

# --- wordmark as outlined paths (no font dependency) ---
def lockup(dark, fn=primary):
    ink, paper = (WHITE, INK) if dark else (INK, WHITE)
    fs = 52
    d, tw, cap = build_text.text_path('Magpie-Rust', fs, 'InterDisplay-SemiBold')
    desc = 0.24 * fs                           # Inter descender depth for g/p
    s = 0.34                                   # 256-unit art square -> 87 px
    art_w = art_h = 256 * s
    pad = 6; gap = 16
    base = pad + art_h / 2 + cap / 2           # cap-height centered on the bird
    H = round(max(pad + art_h + pad, base + desc + pad)); W = round(pad + art_w + gap + tw + pad)
    inner = (f'<g transform="translate({pad} {pad}) scale({s})">{fn(ink, paper, margin=0)}</g>\n'
             f'  <path transform="translate({pad + art_w + gap:.2f} {base:.2f})" d="{d}" fill="{ink}"/>')
    return svg_doc(inner, f'0 0 {W} {H}', TITLE, W, H), W, H
for dark in (False, True):
    svg, W, H = lockup(dark)
    open(f'{OUT}/wordmark{"-dark" if dark else ""}.svg', 'w').write(svg)
print('built')
