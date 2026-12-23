"""Magpie-Rust mark geometry (round 3, soft geometry).

A left-facing magpie with its body tilted slightly up: round compact head, short strong
beak, black head and breast. The white belly and the white shoulder patch at the wing
root are negative space. The body narrows smoothly into a two-layer tail (upper layer
longer and narrower, lower layer shorter and wider) that ends in three equal-length
thin strands fanned 30 degrees apart. Only the middle strand is rust orange.

On the dark tile the bird is white, so the belly and shoulder patch stay white and a
#0B0B0E ring separates them from the body.

The 16-32 px variant is drawn on a 16 x 16 pixel grid: head, body, a white belly band
on whole pixel rows and one orange tail strand; no shoulder patch.
"""
import math
INK="#0B0B0E"; ACC="#F74C00"; WHITE="#FFFFFF"
def f(v): return f'{v:.1f}'
def pt(o, ang, d): a=math.radians(ang); return (o[0]+d*math.cos(a), o[1]+d*math.sin(a))
def path(pts): return 'M'+' L'.join(f(x)+' '+f(y) for x,y in pts)+' Z'

TA = 36            # tail angle, degrees below horizontal
ROOT = (150, 126)  # tail root (center line), inside the body taper
def layer(off, L, w0, w1):
    a = pt(ROOT, TA + 90, off); b = pt(a, TA, L); n = TA + 90
    return path([pt(a, n, -w0), pt(b, n, -w1), pt(b, n, w1), pt(a, n, w0)]), b

ROT = 10   # whole bird rotated clockwise: head lifts, tail drops (slight upward body tilt)
def big(ink, paper, acc, dark):
    up, tip = layer(-2, 124, 13, 7)     # upper layer: longer, narrower
    lo, lo_end = layer(10, 88, 18, 7)     # lower layer: shorter, wider, tapers to a feather tip
    n = TA + 90
    # points where the body outline hands off to the tail edges (inside the layers, so no gap)
    top_join = pt(pt(pt(ROOT, n, -2), TA, 14), n, -12)
    bot_join = pt(pt(pt(ROOT, n, 10), TA, 14), n, 16.5)
    s = ''
    for d, L in ((-30, 36), (0, 40), (30, 36)):
        e = pt(tip, TA + d, L)
        s += f'<path d="M{f(tip[0])} {f(tip[1])} L{f(e[0])} {f(e[1])}" stroke="{acc if d == 0 else ink}" stroke-width="8" stroke-linecap="round"/>'
    # seam between the two tail layers, only outside the body
    s1 = pt(pt(ROOT, n, 6), TA, 40); s2 = pt(pt(ROOT, n, 6), TA, 84)
    seam = f'<path d="M{f(s1[0])} {f(s1[1])} L{f(s2[0])} {f(s2[1])}" stroke="{paper}" stroke-width="3.2" stroke-linecap="round"/>'
    # body: nape -> back -> smooth taper into tail root -> belly -> breast
    body = (f'<path d="M76 56 C104 56 128 72 142 94 C146 101 150 106 {f(top_join[0])} {f(top_join[1])} '
            f'L{f(bot_join[0])} {f(bot_join[1])} C146 150 128 156 108 156 C82 156 60 142 50 120 C44 106 46 90 52 80 Z" fill="{ink}"/>')
    head = f'<circle cx="70" cy="80" r="26" fill="{ink}"/>'
    beak = f'<path d="M47 70 L24 83 L48 94 Z" fill="{ink}"/>'
    belly_d = 'M60 122 C84 130 118 132 152 124 C144 140 128 148 106 148 C84 148 68 138 60 122 Z'
    shoulder_d = 'M98 86 C114 86 128 96 136 110 C120 108 106 100 98 86 Z'
    eye = f'<circle cx="64" cy="75" r="4.5" fill="{paper}"/>'
    if dark:
        # White bird on #0B0B0E: the belly and shoulder patch stay white (true magpie
        # colouring) and a thin #0B0B0E outline separates them from the white body.
        belly = f'<path d="{belly_d}" fill="{ink}" stroke="{paper}" stroke-width="4" stroke-linejoin="round"/>'
        shoulder = f'<path d="{shoulder_d}" fill="{ink}" stroke="{paper}" stroke-width="3.5" stroke-linejoin="round"/>'
    else:
        belly = f'<path d="{belly_d}" fill="{paper}"/>'
        shoulder = f'<path d="{shoulder_d}" fill="{paper}"/>'
    art = f'<path d="{lo}" fill="{ink}"/><path d="{up}" fill="{ink}"/>' + seam + s + body + head + beak + belly + shoulder + eye
    return f'<g transform="rotate({ROT} 128 128)">{art}</g>'

K = 16
def G(pts): return path([(x*K, y*K) for x, y in pts])
def tiny(ink, paper, acc, dark):
    # 16 x 16 pixel grid. Round head at upper left, plump body, short black tail with one
    # orange strand, white belly band on whole pixel rows (rows 10-12) so it stays crisp.
    head = f'<circle cx="{4.6*K}" cy="{4.8*K}" r="{2.8*K}" fill="{ink}"/>'
    beak = f'<path d="{G([(2.2,3.6),(0.2,5.0),(2.2,6.4)])}" fill="{ink}"/>'
    body = f'<ellipse cx="{7.2*K}" cy="{9.2*K}" rx="{4.6*K}" ry="{3.2*K}" fill="{ink}"/>'
    tail = f'<path d="{G([(10.2,8.0),(11.6,6.8),(13.4,9.0),(12.0,10.4)])}" fill="{ink}"/>'
    strand = f'<path d="M{12.6*K} {9.6*K} L{14.8*K} {12.0*K}" stroke="{acc}" stroke-width="{2*K}" stroke-linecap="square"/>'
    belly_d = G([(3.4,9),(11,9),(10.4,10.4),(9,11),(5.4,11),(4,10.4)])
    if dark:
        belly = (f'<path d="{belly_d}" fill="{ink}"/>'
                 f'<path d="M{3*K} {8.5*K} L{11.6*K} {8.5*K}" stroke="{paper}" stroke-width="{1*K}"/>')
    else:
        belly = f'<path d="{belly_d}" fill="{paper}"/>'
    return tail + strand + body + head + beak + belly

def fit_box(inner_fn, margin):
    import io, cairosvg
    from PIL import Image
    probe = inner_fn('#000', '#000', '#000', False)
    im = Image.open(io.BytesIO(cairosvg.svg2png(bytestring=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-100 -100 500 500" width="1000" height="1000">{probe}</svg>'.encode()))).getchannel('A')
    x0, y0, x1, y1 = im.getbbox()
    x0, x1, y0, y1 = x0/2-100, x1/2-100, y0/2-100, y1/2-100
    s = (256 - 2*margin) / max(x1 - x0, y1 - y0)
    return s, 128 - (x0 + x1)/2*s, 128 - (y0 + y1)/2*s
_fit = {}
def mark(ink, paper, acc=ACC, small=False, margin=31, dark=None):
    dark = (ink == WHITE) if dark is None else dark
    if small:
        return tiny(ink, paper, acc, dark)
    if margin not in _fit:
        _fit[margin] = fit_box(big, margin)
    s, tx, ty = _fit[margin]
    return f'<g transform="translate({tx:.2f} {ty:.2f}) scale({s:.4f})">{big(ink, paper, acc, dark)}</g>'

def primary(ink, paper, acc=ACC, small=False, margin=31):
    """margin 31 of 256 is the ~12% safe inset for macOS and Android corner masks."""
    return mark(ink, paper, acc, small=small, margin=margin)
