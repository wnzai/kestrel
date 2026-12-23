"""Magpie-Rust mark geometry.

The magpie is drawn facing left on a free canvas, then rotated (rot) and auto-fitted
into the 256 x 256 tile. Shared traits: round compact head, short strong beak,
black head and breast, white belly and shoulder patch as negative space, and a
long two-layer tail that splits into three thin fanned strands. Only the middle
strand is rust orange. The small variant (16-32 px) keeps only the silhouette,
the white belly and the single orange strand.
"""
import math, io
INK="#0B0B0E"; ACC="#F74C00"; WHITE="#FFFFFF"
def P(pts): return 'M'+' L'.join(f'{x:.1f} {y:.1f}' for x,y in pts)+' Z'
def pt(o, ang, d): a=math.radians(ang); return (o[0]+d*math.cos(a), o[1]+d*math.sin(a))
def wedge(a, ang, L, w0, w1):
    b=pt(a,ang,L); n=ang+90
    return P([pt(a,n,w0),pt(b,n,w1),pt(b,n,-w1),pt(a,n,-w0)]), b
def strands(o, ang, lens, spread, ink, acc, w, only_mid=False):
    s=''
    for d,L in zip((-spread,0,spread),lens):
        if only_mid and d: continue
        e=pt(o,ang+d,L)
        s+=f'<path d="M{o[0]:.1f} {o[1]:.1f} L{e[0]:.1f} {e[1]:.1f}" stroke="{acc if d==0 else ink}" stroke-width="{w}" stroke-linecap="round" fill="none"/>'
    return s
ROOT=(146,112); TA=30   # tail root and angle (deg, down-right)
def tail(ink, paper, acc, small):
    if small:
        d,b=wedge(ROOT,TA,104,18,11)
        return f'<path d="{d}" fill="{ink}"/>'+strands(pt(b,TA,-4),TA,(0,40,0),0,ink,acc,20,True)
    up,b=wedge(ROOT,TA,128,13,4)
    lo,_=wedge(pt(ROOT,TA+90,9),TA,84,11,5)
    seam_a=pt(pt(ROOT,TA,16),TA+90,5); seam_b=pt(pt(ROOT,TA,92),TA+90,4)
    return (f'<path d="{lo}" fill="{ink}"/><path d="{up}" fill="{ink}"/>'
            f'<path d="M{seam_a[0]:.1f} {seam_a[1]:.1f} L{seam_b[0]:.1f} {seam_b[1]:.1f}" stroke="{paper}" stroke-width="3" stroke-linecap="round"/>'
            + strands(pt(b,TA,-2),TA,(34,48,34),28,ink,acc,6.5))
def soft(ink, paper, acc, small):
    body=f'<path d="M78 50 C112 52 138 74 154 100 L156 124 C128 146 86 150 62 134 C44 122 38 104 42 90 Z" fill="{ink}"/>'
    head=f'<circle cx="62" cy="70" r="{28 if small else 25}" fill="{ink}"/>'
    beak=(f'<path d="M40 58 L14 72 L42 86 Z" fill="{ink}"/>' if small else f'<path d="M42 61 L20 72 L43 82 Z" fill="{ink}"/>')
    belly=f'<path d="M60 112 C84 136 124 136 150 116 L148 102 C124 116 92 116 64 102 Z" fill="{paper}"/>' if not small else \
          f'<path d="M64 114 C90 134 126 132 150 112 L146 98 C120 114 92 116 70 104 Z" fill="{paper}"/>'
    if small: return tail(ink,paper,acc,True)+body+head+beak+belly, 14
    shoulder=f'<path d="M94 74 C116 76 134 88 146 104 C124 100 106 92 94 74 Z" fill="{paper}"/>'
    eye=f'<circle cx="58" cy="65" r="4.5" fill="{paper}"/>'
    return tail(ink,paper,acc,False)+body+head+beak+belly+shoulder+eye, 14
def facet(ink, paper, acc, small):
    body=f'<path d="{P([(74,48),(116,58),(154,98),(156,124),(116,146),(70,140),(40,108),(44,80)])}" fill="{ink}"/>'
    head=(f'<path d="{P([(50,40),(76,38),(94,54),(96,80),(84,98),(58,100),(38,86),(34,62)])}" fill="{ink}"/>' if small else
          f'<path d="{P([(52,46),(72,44),(88,56),(92,76),(82,92),(60,96),(42,84),(38,64)])}" fill="{ink}"/>')
    beak=(f'<path d="{P([(38,58),(12,72),(40,86)])}" fill="{ink}"/>' if small else f'<path d="{P([(41,61),(19,72),(42,82)])}" fill="{ink}"/>')
    belly=(f'<path d="{P([(56,104),(100,110),(152,100),(152,118),(118,138),(76,134)])}" fill="{paper}"/>' if small else
           f'<path d="{P([(60,108),(100,112),(148,104),(146,118),(116,134),(80,132)])}" fill="{paper}"/>')
    if small: return tail(ink,paper,acc,True)+body+head+beak+belly, 14
    shoulder=f'<path d="{P([(94,72),(124,82),(146,104),(110,94)])}" fill="{paper}"/>'
    eye=f'<path d="{P([(54,62),(62,62),(60,70),(52,70)])}" fill="{paper}"/>'
    return tail(ink,paper,acc,False)+body+head+beak+belly+shoulder+eye, 14
# ---- 16-32 px variants: drawn on a 16 x 16 pixel grid (x16 = 256 tile) so edges land on pixels ----
K=16
def PG(pts, k=K): return 'M'+' L'.join(f'{x*k:.1f} {y*k:.1f}' for x,y in pts)+' Z'
def _tail(ink, acc, cap):
    # long tail on the pixel diagonal: black shaft, then one orange strand at the tip
    return (f'<path d="{PG([(7.6,7.0),(9.0,5.6),(12.6,9.2),(11.2,10.6)])}" fill="{ink}"/>'
            f'<path d="M{11.4*K} {9.2*K} L{14.4*K} {12.2*K}" stroke="{acc}" stroke-width="{1.9*K}" stroke-linecap="{cap}"/>')
def tiny_facet(ink, paper, acc):
    body=f'<path d="{PG([(3.6,2.4),(6.4,3.0),(9.0,5.6),(9.4,8.4),(7.4,10.0),(4.2,9.8),(2.0,7.8),(1.8,4.6)])}" fill="{ink}"/>'
    head=f'<path d="{PG([(2.8,1.0),(5.0,0.8),(6.4,2.2),(6.4,4.4),(5.0,5.8),(2.8,5.8),(1.6,4.4),(1.6,2.2)])}" fill="{ink}"/>'
    beak=f'<path d="{PG([(1.8,2.4),(0.0,3.4),(1.8,4.4)])}" fill="{ink}"/>'
    belly=f'<path d="{PG([(3,7),(9,7),(9,8),(8,9),(4,9),(3,8)])}" fill="{paper}"/>'
    return _tail(ink,acc,'butt')+body+head+beak+belly
def tiny_soft(ink, paper, acc):
    body=(f'<path d="M{3.8*K} {2.2*K} C{6.8*K} {2.2*K} {9.4*K} {4.6*K} {9.6*K} {7.8*K} '
          f'C{9.2*K} {9.6*K} {7.6*K} {10.2*K} {5.6*K} {10*K} C{3.2*K} {9.8*K} {1.8*K} {7.8*K} {1.9*K} {5.4*K} Z" fill="{ink}"/>')
    head=f'<circle cx="{4.0*K}" cy="{3.4*K}" r="{2.5*K}" fill="{ink}"/>'
    beak=f'<path d="{PG([(2.0,2.4),(0.0,3.5),(2.0,4.6)])}" fill="{ink}"/>'
    belly=(f'<path d="M{3*K} {7*K} L{9.2*K} {7*K} C{9.0*K} {8.6*K} {7.8*K} {9.2*K} {6*K} {9.2*K} '
           f'C{4.4*K} {9.2*K} {3.2*K} {8.4*K} {3*K} {7*K} Z" fill="{paper}"/>')
    return _tail(ink,acc,'round')+body+head+beak+belly

_bb={}
def placed(fn, ink, paper, acc, small, margin=None):
    art, rot = fn(ink, paper, acc, small)
    k=(fn.__name__,small)
    if k not in _bb:
        import cairosvg; from PIL import Image
        g=f'<g transform="translate(500 500) rotate({rot})">{fn("#000","#000","#000",small)[0]}</g>'
        im=Image.open(io.BytesIO(cairosvg.svg2png(bytestring=f'<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="1000">{g}</svg>'.encode()))).getchannel('A')
        x0,y0,x1,y1=im.getbbox(); _bb[k]=(x0-500,y0-500,x1-500,y1-500)
    x0,y0,x1,y1=_bb[k]; m = margin if margin is not None else (16 if small else 26)
    s=min((256-2*m)/(x1-x0),(256-2*m)/(y1-y0)); tx=128-(x0+x1)/2*s; ty=128-(y0+y1)/2*s
    return f'<g transform="translate({tx:.2f} {ty:.2f}) scale({s:.4f}) rotate({rot})">{art}</g>'
def primary(ink, paper, acc=ACC, small=False, margin=None):
    """Faceted magpie (straight-edge geometry)."""
    return tiny_facet(ink, paper, acc) if small else placed(facet, ink, paper, acc, False, margin)

def backup(ink, paper, acc=ACC, small=False, margin=None):
    """Soft magpie (circle head, smooth arcs)."""
    return tiny_soft(ink, paper, acc) if small else placed(soft, ink, paper, acc, False, margin)
