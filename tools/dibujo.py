"""Hace docs/img/cruce.svg, el dibujo del README: `python3 tools/dibujo.py`.

Todo está a escala: un monitor de 27" en vertical y uno de 31,5" en horizontal, los dos 4K, emparejados
por la esquina de abajo.
"""
from math import hypot
from pathlib import Path

TINTA, ROJO, GRIS, BORDE, SUAVE = "#16181D", "#FF4F2E", "#343840", "#5A606B", "#A9AEB8"
CURSOR = "M-14-16L17-2 4 2 10 13 3 17-3 6-14 11Z"
E = 0.43  # píxeles del dibujo por milímetro
k27, k32 = (d * 25.4 / hypot(3840, 2160) for d in (27, 31.5))
A, B = (2160 * k27, 3840 * k27), (3840 * k32, 2160 * k32)
SUBE = 110  # cuánto más arriba está el borde de abajo del horizontal, en mm
ARRIBA = 30  # a qué distancia del borde de arriba cruza el cursor, en mm


def panel(x0, nombre, color, corregido):
    y0 = 62
    p = lambda x, y: (round(x0 + x * E, 1), round(y0 + y * E, 1))
    caja = lambda x, y, m: '<rect x="{}" y="{}" width="{:.1f}" height="{:.1f}" rx="7" fill="%s" stroke="%s"/>' % (GRIS, BORDE)
    abajo = A[1] - SUBE
    arriba = abajo - B[1]
    sale = arriba + ARRIBA
    # Windows conserva los píxeles que hay hasta la esquina emparejada; Mouser, los milímetros.
    llega = sale if corregido else abajo - (abajo - sale) / k32 * k27
    r = [f'<text x="{x0}" y="38" fill="{color}" font-size="21" font-weight="600">{nombre}</text>']
    r.append(caja(0, 0, A).format(*p(0, 0), A[0] * E - 2, A[1] * E))
    r.append(caja(A[0], arriba, B).format(*p(A[0], arriba), B[0] * E, B[1] * E))
    (x1, y1), (xm, _), (x2, y2) = p(A[0] + 420, sale), p(A[0], 0), p(150, llega)
    linea = f'fill="none" stroke="{color}" stroke-width="2.5" stroke-linecap="round"'
    r.append(f'<path d="M{x1} {y1}H{xm}" {linea}/><path d="M{xm} {y2}H{x2 + 22}" {linea}/>')
    if not corregido:
        r.append(f'<path d="M{xm} {y1}V{y2}" {linea} stroke-dasharray="1 5"/>')
        mm = round(llega - sale)
        r.append(f'<text x="{xm + 12}" y="{(y1 + y2) / 2 + 12}" fill="{SUAVE}" font-size="15">{mm} mm</text>')
    r.append(f'<path transform="translate({x2 + 14} {y2 + 2}) scale(.95)" d="{CURSOR}" fill="{color}" '
             f'stroke="{color}" stroke-width="2" stroke-linejoin="round"/>')
    return "".join(r)


ancho = 1000
svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {ancho} 345" role="img" '
       'font-family="Segoe UI, system-ui, sans-serif"><title>Windows / Mouser</title>'
       f'<rect width="{ancho}" height="345" rx="18" fill="{TINTA}"/>'
       + panel(32, "Windows", SUAVE, False) + panel(524, "Mouser", ROJO, True) + "</svg>\n")
(Path(__file__).parent.parent / "docs/img/cruce.svg").write_text(svg)
