INK="#0B0B0E"; ACC="#F74C00"; WHITE="#FFFFFF"
# 256 grid. At 16px one pixel = 16 units, so small variants snap key edges to multiples of 16.
def primary(ink, paper, acc=ACC, small=False):
    if small:
        # chunky: three 32-unit traces with 16-unit gaps, oversized white belly
        t = f'''<g fill="none" stroke-width="32" stroke-linecap="butt" stroke-linejoin="miter">
 <path d="M112 128 L80 80 L16 80" stroke="{ink}"/>
 <path d="M112 128 L80 176 L16 176" stroke="{ink}"/>
 <path d="M120 128 L16 128" stroke="{acc}"/></g>'''
        body = f'<path d="M96 136 C96 92 128 64 168 64 C200 64 220 84 222 112 L248 128 L220 140 C212 176 184 200 148 200 C116 200 96 172 96 136 Z" fill="{ink}"/>'
        belly = f'<path d="M128 152 L208 140 C200 168 180 184 152 184 C140 184 132 172 128 152 Z" fill="{paper}"/>'
        return t+body+belly
    t = f'''<g fill="none" stroke-width="18" stroke-linecap="round" stroke-linejoin="round">
 <path d="M112 138 L86 112 L34 112" stroke="{ink}"/>
 <path d="M112 138 L86 164 L34 164" stroke="{ink}"/>
 <path d="M112 138 L34 138" stroke="{acc}"/></g>'''
    body = f'<path d="M100 140 C100 104 132 78 170 78 C196 78 214 96 214 118 L238 126 L212 134 C206 164 178 182 146 182 C118 182 100 164 100 140 Z" fill="{ink}"/>'
    belly = f'<path d="M126 160 C150 152 176 146 202 142 C194 160 174 170 150 170 C140 170 131 166 126 160 Z" fill="{paper}"/>'
    wing = f'<path d="M128 126 C138 112 156 104 178 104 C168 116 150 126 128 126 Z" fill="{paper}"/>'
    eye = f'<circle cx="190" cy="106" r="7" fill="{paper}"/>'
    return t+body+belly+wing+eye

def backup(ink, paper, acc=ACC, small=False):
    if small:
        tail = f'<path d="M140 140 L192 192" stroke="{ink}" stroke-width="40" stroke-linecap="butt"/>'
        prongs = f'''<g fill="none" stroke-width="24" stroke-linecap="butt">
<path d="M186 186 L196 244" stroke="{ink}"/><path d="M186 186 L244 196" stroke="{ink}"/><path d="M186 186 L236 236" stroke="{acc}"/></g>'''
        head = f'<circle cx="92" cy="80" r="44" fill="{ink}"/><path d="M56 64 L12 80 L56 96 Z" fill="{ink}"/>'
        body = f'<path d="M60 112 C68 96 96 92 120 96 C168 104 184 144 168 176 C140 192 96 188 76 166 C60 150 56 128 60 112 Z" fill="{ink}"/>'
        belly = f'<path d="M64 136 C80 160 112 176 160 176 C140 196 100 196 80 176 C70 166 64 152 64 136 Z" fill="{paper}"/>'
        return tail+prongs+head+body+belly
    tail = f'<path d="M150 150 L196 196" stroke="{ink}" stroke-width="22" stroke-linecap="round"/>'
    prongs = f'''<g fill="none" stroke-width="13" stroke-linecap="round">
<path d="M196 196 L202 228" stroke="{ink}"/><path d="M196 196 L228 202" stroke="{ink}"/><path d="M196 196 L222 222" stroke="{acc}"/></g>'''
    head = f'<circle cx="96" cy="84" r="34" fill="{ink}"/><path d="M66 72 L28 84 L66 96 Z" fill="{ink}"/>'
    body = f'<path d="M74 110 C80 100 100 96 120 100 C160 108 176 140 164 168 C140 180 104 176 84 158 C72 146 70 124 74 110 Z" fill="{ink}"/>'
    belly = f'<path d="M80 132 C92 152 116 166 150 168 C136 182 104 182 88 166 C80 158 78 144 80 132 Z" fill="{paper}"/>'
    wing = f'<path d="M110 114 C134 116 150 128 156 146 C138 140 122 130 110 114 Z" fill="{paper}"/>'
    eye = f'<circle cx="90" cy="80" r="7" fill="{paper}"/>'
    return tail+prongs+head+body+belly+wing+eye

def tile(body, bg, size=256, rx=56):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="{size}" height="{size}"><rect width="256" height="256" rx="{rx}" fill="{bg}"/>{body}</svg>'
