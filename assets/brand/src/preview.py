import os, sys, io, cairosvg
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from marks import primary, backup, INK, WHITE, ACC
import build_text as bt
from PIL import Image

def png(svg, w, h=None):
    return Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg.encode(), output_width=w, output_height=h or w))).convert('RGBA')
def tile(fn, dark, small, edge=None):
    bg, ink, paper = (INK, WHITE, INK) if dark else (WHITE, INK, WHITE)
    # edge: preview-only hairline so the tile bounds are visible on a same-color page
    e = f'<rect x="1.5" y="1.5" width="253" height="253" rx="55" fill="none" stroke="{edge}" stroke-width="3"/>' if edge else ''
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><rect width="256" height="256" rx="56" fill="{bg}"/>{fn(ink, paper, small=small)}{e}</svg>'
def label(txt, size, color, weight='Inter-Medium'):
    d, w, cap = bt.text_path(txt, size, weight)
    h = int(size * 1.3)
    return png(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w+4:.0f} {h}"><path transform="translate(2 {size:.0f})" d="{d}" fill="{color}"/></svg>', int(w+4), h)

SIZES = (16, 32, 88, 256); GAP = 40; M = 48
panel_w = sum(SIZES) + GAP * (len(SIZES) - 1) + M * 2
row_h = 256 + 100
W = panel_w * 2
HEAD = 70
FAV_H = 300
H = HEAD + 90 + row_h * 2 + 400 + FAV_H
img = Image.new('RGBA', (W, H), '#FFFFFF')
img.alpha_composite(Image.new('RGBA', (panel_w, H - HEAD), '#0B0B0E'), (panel_w, HEAD))
img.alpha_composite(Image.new('RGBA', (W, HEAD), '#F2F2F4'), (0, 0))
img.alpha_composite(label('Magpie-Rust brand mark. Primary and alternate at 16 / 32 / 88 / 256 px, README-top mock, favicon line-up.', 22, INK, 'Inter-SemiBold'), (M, 20))
for col, dark in enumerate((False, True)):
    fg = WHITE if dark else INK; sub = '#8A8A93' if dark else '#6B6B72'
    x0 = col * panel_w + M
    img.alpha_composite(label('On dark  #0B0B0E' if dark else 'On light  #FFFFFF', 18, sub), (x0, HEAD + 24))
    for r, (name, fn) in enumerate((('Primary: faceted magpie, three-strand tail', primary), ('Alternate: soft-geometry magpie, same tail', backup))):
        y0 = HEAD + 70 + r * row_h
        img.alpha_composite(label(name, 20, fg, 'Inter-SemiBold'), (x0, y0))
        x = x0
        for s in SIZES:
            im = png(tile(fn, dark, s <= 32, '#2A2A31' if dark else '#DCDCE0'), s)
            img.alpha_composite(im, (x, y0 + 40 + 256 - s))
            img.alpha_composite(label(f'{s}px', 16, sub), (x, y0 + 40 + 262))
            x += s + GAP

# README-top mockup, light and dark, using the primary mark
y0 = HEAD + 70 + row_h * 2 + 10
for col, dark in enumerate((False, True)):
    fg = WHITE if dark else INK; sub = '#8A8A93' if dark else '#57606A'; link = '#4493F8' if dark else '#0969DA'
    rule = '#30363D' if dark else '#D0D7DE'
    cx = col * panel_w + panel_w // 2
    img.alpha_composite(Image.new('RGBA', (panel_w, H - FAV_H - y0), '#0D1117' if dark else '#FFFFFF'), (col * panel_w, y0))
    img.alpha_composite(label('README top on GitHub ' + ('dark #0D1117' if dark else 'light #FFFFFF') + ' (mock)', 16, sub), (col * panel_w + M, y0))
    y = y0 + 50
    bar_parts = [('English', fg, 'Inter-SemiBold')] + [(t, link, 'Inter-Medium') for t in ('简体中文', '繁體中文', '日本語', '한국어', 'Español', 'Deutsch', 'Français')]
    ims = []
    for t, c, wgt in bar_parts:
        ims.append(label(t, 15, c, wgt) if all(ord(ch) < 0x2000 for ch in t) else bt.cjk_label(t, 15, c))
    dot = label('·', 15, sub)
    tot = sum(i.width for i in ims) + dot.width * (len(ims) - 1)
    x = cx - tot // 2
    for i, im in enumerate(ims):
        img.alpha_composite(im, (x, y)); x += im.width
        if i < len(ims) - 1: img.alpha_composite(dot, (x, y)); x += dot.width
    y += 44
    logo = png(tile(primary, dark, False, '#30363D' if dark else '#D0D7DE'), 88)
    img.alpha_composite(logo, (cx - 44, y)); y += 88 + 18
    h1 = label('Magpie-Rust', 40, fg, 'Inter-SemiBold')
    img.alpha_composite(h1, (cx - h1.width // 2, y)); y += h1.height + 4
    img.alpha_composite(Image.new('RGBA', (panel_w - 2 * M, 1), rule), (col * panel_w + M, y)); y += 18
    tag = label('The 4.7 MiB seatbelt for API-key coding agents.', 18, fg, 'Inter-Bold')
    img.alpha_composite(tag, (cx - tag.width // 2, y)); y += tag.height + 4
    tag2 = label('429 auto-failover, anti-loop budgets, phone kill-switch.', 16, sub)
    img.alpha_composite(tag2, (cx - tag2.width // 2, y))

# Favicon line-up: our 16/32 px marks next to favicons of well-known projects, in a
# browser-tab strip at 1x and the same strip at 2x (32 px). Reference favicons are read
# from FAVICON_DIR at build time and are not committed.
FAV_DIR = os.environ.get('FAVICON_DIR', 'favicons')
REFS = [('GitHub', 'github.com.ico'), ('Rust', 'rust.png'), ('Node.js', 'nodejs.org.ico'), ('Python', 'www.python.org.ico'),
        ('Deno', 'deno.com.ico'), ('Vite', 'vite.svg'), ('Tauri', 'tauri.app.ico'), ('React', 'react.dev.ico')]
def ref_icon(path, s):
    if path.endswith('.svg'):
        return png(open(path).read(), s)
    im = Image.open(path)
    if path.endswith('.ico') and hasattr(im, 'ico'):
        best = min(im.ico.sizes(), key=lambda z: (z[0] < s, abs(z[0] - s)))
        im = im.ico.getimage(best)
    return im.convert('RGBA').resize((s, s), Image.LANCZOS)
def own_icon(fn, s, dark=False): return png(tile(fn, dark, True), s)
y0 = H - FAV_H
img.alpha_composite(Image.new('RGBA', (W, FAV_H), '#F2F2F4'), (0, y0))
img.alpha_composite(label('Favicon line-up: ours (first two) next to common project favicons, browser-tab strip at 16 px (top) and 32 px (bottom)', 16, '#57606A'), (M, y0 + 14))
items = [('Magpie-Rust', lambda s: own_icon(primary, s)), ('Alt', lambda s: own_icon(backup, s))]
for name, f in REFS:
    p = os.path.join(FAV_DIR, f)
    if os.path.exists(p): items.append((name, lambda s, p=p: ref_icon(p, s)))
y = y0 + 50
for s, fs, tab_h in ((16, 12, 30), (32, 18, 50)):
    x = M
    for name, f in items:
        t = label(name, fs, '#1F2328', 'Inter-Medium')
        tw = s + 8 + t.width + 22
        if x + tw > W - M:
            x = M; y += tab_h + 8
        img.alpha_composite(Image.new('RGBA', (tw, tab_h), '#FFFFFF'), (x, y))
        img.alpha_composite(f(s), (x + 10, y + (tab_h - s) // 2))
        img.alpha_composite(t, (x + 10 + s + 6, y + (tab_h - t.height) // 2 + 1))
        x += tw + 6
    y += tab_h + 24
out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'preview.png')
img.convert('RGB').save(out, optimize=True)
print(img.size)
