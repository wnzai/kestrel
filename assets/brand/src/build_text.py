import os, uharfbuzz as hb
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from PIL import Image, ImageDraw, ImageFont
# Inter 4.1 (SIL OFL 1.1): https://github.com/rsms/inter/releases/tag/v4.1
# Point INTER_DIR at the unzipped extras/ttf folder. Weight names look like 'Inter-SemiBold'.
INTER_DIR = os.environ.get('INTER_DIR', 'Inter-4.1/extras/ttf')
_c = {}
def text_path(txt, size, weight='Inter-SemiBold', path=None):
    path = path or os.path.join(INTER_DIR, f'{weight}.ttf')
    if path not in _c:
        _c[path] = (hb.Font(hb.Face(hb.Blob.from_file_path(path))), TTFont(path))
    font, tt = _c[path]
    buf = hb.Buffer(); buf.add_str(txt); buf.guess_segment_properties(); hb.shape(font, buf, {'kern': True})
    gs = tt.getGlyphSet(); k = size / tt['head'].unitsPerEm; order = tt.getGlyphOrder(); x = 0; ds = []
    for info, pos in zip(buf.glyph_infos, buf.glyph_positions):
        pen = SVGPathPen(gs); gs[order[info.codepoint]].draw(TransformPen(pen, (k, 0, 0, -k, (x + pos.x_offset) * k, 0)))
        ds.append(pen.getCommands()); x += pos.x_advance
    return ' '.join(ds), x * k, tt['OS/2'].sCapHeight * k
def cjk_label(txt, size, color):
    f = ImageFont.truetype('/System/Library/Fonts/Hiragino Sans GB.ttc', size) if not any('가' <= ch <= '힣' for ch in txt) else ImageFont.truetype('/System/Library/Fonts/AppleSDGothicNeo.ttc', size)
    w = int(f.getlength(txt)) + 4; h = int(size * 1.3)
    im = Image.new('RGBA', (w, h), (0, 0, 0, 0)); ImageDraw.Draw(im).text((2, size), txt, font=f, fill=color, anchor='ls')
    return im
