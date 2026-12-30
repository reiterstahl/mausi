"""Hace los iconos de Mouser y la imagen del instalador con los trazos de arte/mouser-fondo-oscuro.svg: `python3 tools/iconos.py`.

De 32 píxeles para arriba, la «o» con el cursor. En la bandeja, donde no se distinguiría, solo el cursor.
"""
import re
from pathlib import Path
from PIL import Image, ImageDraw

raiz = Path(__file__).parent.parent
caminos = re.findall(r'\bd="([^"]+)"', (raiz / "arte/mouser-fondo-oscuro.svg").read_text())
LETRA_O, ESTELA, CURSOR = caminos[1], caminos[6], caminos[7]
TINTA, ROJO, GRIS = "#16181D", "#FF4F2E", "#9AA0AB"


def figuras(d):
    """Los contornos de un camino de SVG, con las curvas partidas en segmentos."""
    r, p = [], (0, 0)
    for orden, resto in re.findall(r"([MLHVCZ])([^MLHVCZ]*)", d):
        n = [float(v) for v in re.findall(r"-?[\d.]+", resto)]
        if orden == "M":
            r.append([])
        if orden in "ML":
            nuevos = list(zip(n[::2], n[1::2]))
        elif orden == "H":
            nuevos = [(x, p[1]) for x in n]
        elif orden == "V":
            nuevos = [(p[0], y) for y in n]
        elif orden == "C":
            nuevos, q = [], p
            for i in range(0, len(n), 6):
                a, b, c = (n[i], n[i + 1]), (n[i + 2], n[i + 3]), (n[i + 4], n[i + 5])
                for s in range(1, 25):
                    t = s / 24
                    u = 1 - t
                    nuevos.append(tuple(u**3 * q[k] + 3 * u * u * t * a[k] + 3 * u * t * t * b[k] + t**3 * c[k] for k in (0, 1)))
                q = c
        else:
            continue
        r[-1] += nuevos
        p = nuevos[-1]
    return r


def icono(lado, pausa):
    n = 8 * lado
    im = Image.new("RGBA", (n, n))
    d = ImageDraw.Draw(im)
    rojo, chico = GRIS if pausa else ROJO, lado < 32

    def cursor(x, y, k, borde, estela):
        punto = lambda q: ((x + q[0] * k) * n, (y + q[1] * k) * n)
        redondo = lambda q, g: d.ellipse([q[0] - g, q[1] - g, q[0] + g, q[1] + g], rojo)
        trazos = [(figuras(CURSOR)[0] + figuras(CURSOR)[0][:1], borde)]
        trazos += [(f, estela) for f in figuras(ESTELA)] if estela else []
        d.polygon([punto(q) for q in figuras(CURSOR)[0]], rojo)
        for f, grosor in trazos:
            q = [punto(v) for v in f]
            d.line(q, rojo, int(grosor * k * n))
            for v in q:
                redondo(v, grosor * k * n / 2)

    if chico:
        cursor(0.455, 0.555, 0.0268, 2, 0)
    else:
        d.rounded_rectangle([0, 0, n - 1, n - 1], 0.22 * n, TINTA)
        k, (cx, cy) = 0.0074, (191, 58.5)  # la «o» ocupa casi tres cuartos del ancho
        for i, f in enumerate(figuras(LETRA_O)):
            q = [((0.5 + (x - cx) * k) * n, (0.5 + (y - cy) * k) * n) for x, y in f]
            d.polygon(q, TINTA if i else (GRIS if pausa else "#FFFFFF"))
        cursor(0.5 + (192 - cx) * k, 0.5 + (58 - cy) * k, k, 2, 3)
    return im.resize((lado, lado), Image.LANCZOS)


for nombre, pausa in (("mouser", False), ("pausa", True)):
    fotos = [icono(l, pausa) for l in (256, 128, 64, 48, 40, 32, 24, 20, 16)]
    fotos[0].save(raiz / f"recursos/{nombre}.ico", append_images=fotos[1:], sizes=[f.size for f in fotos])
    muestra = Image.new("RGB", (620, 270), "#777777")
    x = 5
    for f in fotos:
        muestra.paste(f, (x, 5), f)
        x += f.width + 8
    grande = fotos[-1].resize((128, 128), Image.NEAREST)
    muestra.paste(grande, (280, 137), grande)
    (raiz / ".cache/humo").mkdir(parents=True, exist_ok=True)
    muestra.save(raiz / f".cache/humo/iconos-{nombre}.png")

costado = Image.new("RGB", (328, 628), TINTA)
logo = icono(208, False)
costado.paste(logo, (60, 210), logo)
costado.save(raiz / "instalador/costado.bmp")
