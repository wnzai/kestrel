import sys, io, os, cairosvg
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import primary, INK, ACC, WHITE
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
for name, fn, dir_ in (('primary', primary, OUT),):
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

# --- derived assets wired into the product (only when building into the repo) ---
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
if os.path.abspath(OUT) == os.path.join(REPO, 'assets', 'brand'):
    import shutil, subprocess, tempfile

    def light(s, rx=56):
        return png(svg_doc(tile(primary, False, s <= 32, rx), '0 0 256 256', TITLE), s)

    # Desktop (Tauri): app icons use the light tile; macOS gets a squircle-friendly inset tile.
    icons = os.path.join(REPO, 'app', 'src-tauri', 'icons')
    for name, s in (('32x32.png', 32), ('64x64.png', 64), ('128x128.png', 128), ('128x128@2x.png', 256), ('icon.png', 512),
                    ('Square30x30Logo.png', 30), ('Square44x44Logo.png', 44), ('Square71x71Logo.png', 71),
                    ('Square89x89Logo.png', 89), ('Square107x107Logo.png', 107), ('Square142x142Logo.png', 142),
                    ('Square150x150Logo.png', 150), ('Square284x284Logo.png', 284), ('Square310x310Logo.png', 310),
                    ('StoreLogo.png', 50)):
        light(s).save(os.path.join(icons, name), optimize=True)
    win = [light(s) for s in (16, 24, 32, 48, 64, 128, 256)]
    win[-1].save(os.path.join(icons, 'icon.ico'), format='ICO', sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)], append_images=win[:-1])
    if shutil.which('iconutil'):
        # macOS app icon: Apple grid puts the tile at 824/1024 with transparent padding.
        def mac(s):
            inner = round(s * 824 / 1024); im = Image.new('RGBA', (s, s), (0, 0, 0, 0))
            im.alpha_composite(light(inner, rx=56), ((s - inner) // 2, (s - inner) // 2)); return im
        with tempfile.TemporaryDirectory() as tmp:
            iset = os.path.join(tmp, 'icon.iconset'); os.makedirs(iset)
            for s in (16, 32, 128, 256, 512):
                mac(s).save(os.path.join(iset, f'icon_{s}x{s}.png')); mac(s * 2).save(os.path.join(iset, f'icon_{s}x{s}@2x.png'))
            subprocess.run(['iconutil', '-c', 'icns', iset, '-o', os.path.join(icons, 'icon.icns')], check=True)
    for n in ('tray-template.png', 'tray-template@2x.png'):
        shutil.copyfile(os.path.join(OUT, n), os.path.join(icons, n))

    # Desktop UI header mark (light and dark).
    ui = os.path.join(REPO, 'app', 'ui', 'public')
    shutil.copyfile(os.path.join(OUT, 'mark.svg'), os.path.join(ui, 'mark.svg'))
    shutil.copyfile(os.path.join(OUT, 'mark-dark.svg'), os.path.join(ui, 'mark-dark.svg'))
    light(64).save(os.path.join(ui, 'icon.png'), optimize=True)

    # Android launcher: adaptive icon (API 26+, matches minSdk) with legacy fallbacks.
    res = os.path.join(REPO, 'mobile', 'android', 'res')
    for dpi, k in (('mdpi', 1), ('hdpi', 1.5), ('xhdpi', 2), ('xxhdpi', 3), ('xxxhdpi', 4)):
        d = os.path.join(res, f'mipmap-{dpi}'); os.makedirs(d, exist_ok=True)
        s = round(108 * k)
        Image.open(os.path.join(OUT, 'android-foreground.png')).resize((s, s), Image.LANCZOS).save(os.path.join(d, 'ic_launcher_foreground.png'), optimize=True)
        Image.new('RGBA', (s, s), WHITE).save(os.path.join(d, 'ic_launcher_background.png'), optimize=True)
        light(round(48 * k), rx=56).save(os.path.join(d, 'ic_launcher.png'), optimize=True)
    d = os.path.join(res, 'mipmap-anydpi-v26'); os.makedirs(d, exist_ok=True)
    open(os.path.join(d, 'ic_launcher.xml'), 'w').write(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '  <background android:drawable="@mipmap/ic_launcher_background"/>\n'
        '  <foreground android:drawable="@mipmap/ic_launcher_foreground"/>\n'
        '</adaptive-icon>\n')

    # Companion PWA icons.
    web = os.path.join(REPO, 'mobile', 'web')
    for s in (192, 512):
        light(s).save(os.path.join(web, f'icon-{s}.png'), optimize=True)

    # Social preview 1280x640: centred mark + wordmark lockup on white, tagline below.
    def social():
        d, tw, cap = build_text.text_path('Magpie-Rust', 96, 'InterDisplay-SemiBold')
        t1, w1, _ = build_text.text_path('The 4.7 MiB seatbelt for API-key coding agents.', 34, 'Inter-SemiBold')
        t2, w2, _ = build_text.text_path('429 auto-failover · OpenAI ↔ Anthropic bridge · anti-loop budgets · phone kill-switch', 22, 'Inter-Medium')
        t3, w3, _ = build_text.text_path('github.com/wnzai/magpie-rust', 20, 'Inter-Medium')
        mark_px = 176; gap = 36; total = mark_px + gap + tw; x0 = (1280 - total) / 2; my = 150
        base = my + mark_px / 2 + cap / 2
        inner = (f'<rect width="1280" height="640" fill="#FFFFFF"/>'
                 f'<g transform="translate({x0:.1f} {my}) scale({mark_px / 256:.4f})">{primary(INK, WHITE, margin=0)}</g>'
                 f'<path transform="translate({x0 + mark_px + gap:.1f} {base:.1f})" d="{d}" fill="{INK}"/>'
                 f'<path transform="translate({(1280 - w1) / 2:.1f} 432)" d="{t1}" fill="{INK}"/>'
                 f'<path transform="translate({(1280 - w2) / 2:.1f} 478)" d="{t2}" fill="#5B5B66"/>'
                 f'<rect x="{(1280 - 40) / 2}" y="528" width="40" height="4" rx="2" fill="{ACC}"/>'
                 f'<path transform="translate({(1280 - w3) / 2:.1f} 580)" d="{t3}" fill="#5B5B66"/>')
        return svg_doc(inner, '0 0 1280 640', 'Magpie-Rust — the 4.7 MiB seatbelt for API-key coding agents', 1280, 640)
    sp = social()
    open(os.path.join(REPO, 'assets', 'social-preview.svg'), 'w').write(sp)
    png(sp, 1280, 640).convert('RGB').save(os.path.join(REPO, 'assets', 'social-preview.png'), optimize=True)

    # Root-level shortcuts used by the site and README.
    shutil.copyfile(os.path.join(OUT, 'favicon.ico'), os.path.join(REPO, 'assets', 'favicon.ico'))
    print('wired product assets')
