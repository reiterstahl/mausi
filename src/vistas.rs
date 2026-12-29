//! Cómo se ven la ventana de configuración y la línea guía. Acá no se decide nada: solo se dibuja.

use crate::pintura::*;
use nucleo::geometria::Pantalla;
use nucleo::marca::Pose;

pub const ANCHO: f32 = 880.0;
pub const ALTO: f32 = 648.0;
pub const MESA: Caja = caja(24.0, 96.0, 832.0, 336.0);
const FICHA: Caja = caja(24.0, 448.0, 832.0, 100.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zona {
    Activo,
    Pausa,
    Menos,
    Diagonal,
    Mas,
    /// Mover el monitor elegido un paso en x o en y.
    Correr(i8, i8),
    Guia,
    Arranque,
    Saltar,
    Pantalla(usize),
}

const FIJAS: [(Zona, Caja); 12] = [
    (Zona::Activo, caja(640.0, 28.0, 106.0, 36.0)),
    (Zona::Pausa, caja(746.0, 28.0, 110.0, 36.0)),
    (Zona::Menos, caja(448.0, 490.0, 40.0, 40.0)),
    (Zona::Diagonal, caja(494.0, 490.0, 84.0, 40.0)),
    (Zona::Mas, caja(584.0, 490.0, 40.0, 40.0)),
    (Zona::Correr(-1, 0), caja(656.0, 490.0, 40.0, 40.0)),
    (Zona::Correr(0, -1), caja(702.0, 490.0, 40.0, 40.0)),
    (Zona::Correr(0, 1), caja(748.0, 490.0, 40.0, 40.0)),
    (Zona::Correr(1, 0), caja(794.0, 490.0, 40.0, 40.0)),
    (Zona::Guia, caja(24.0, 564.0, 232.0, 40.0)),
    (Zona::Arranque, caja(288.0, 564.0, 180.0, 40.0)),
    (Zona::Saltar, caja(492.0, 564.0, 364.0, 40.0)),
];

/// Pasa de milímetros a la mesa dibujada.
#[derive(Clone, Copy)]
pub struct Escala {
    k: f64,
    x: f64,
    y: f64,
}

impl Escala {
    pub fn para(ps: &[Pantalla]) -> Self {
        let min = |f: fn(&Pantalla) -> f64| ps.iter().map(f).fold(f64::INFINITY, f64::min);
        let max = |f: fn(&Pantalla) -> f64| ps.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
        let (x0, x1) = (min(|p| p.x), max(|p| p.derecha()));
        let (y0, y1) = (min(|p| p.y), max(|p| p.abajo()));
        let util = MESA.adentro(28.0);
        let k = (util.w as f64 / (x1 - x0)).min(util.h as f64 / (y1 - y0));
        let k = if k.is_finite() { k } else { 1.0 };
        let (cx, cy) = MESA.centro();
        Self { k, x: cx as f64 - (x0 + x1) / 2.0 * k, y: cy as f64 - (y0 + y1) / 2.0 * k }
    }
    pub fn a_mm(&self, x: f32, y: f32) -> (f64, f64) {
        ((x as f64 - self.x) / self.k, (y as f64 - self.y) / self.k)
    }
    pub fn mm(&self, unidades: f64) -> f64 {
        unidades / self.k
    }
    fn caja(&self, p: &Pantalla) -> Caja {
        let k = self.k;
        caja(
            (self.x + p.x * k) as f32,
            (self.y + p.y * k) as f32,
            (p.ancho() * k) as f32,
            (p.alto() * k) as f32,
        )
    }
}

pub struct Estado<'a> {
    pub pantallas: &'a [Pantalla],
    pub elegida: usize,
    pub escala: Escala,
    pub encima: Option<Zona>,
    pub pausado: bool,
    pub saltar: bool,
    pub arranque: bool,
    /// Lo que se está escribiendo en la diagonal.
    pub escrito: Option<&'a str>,
    pub aviso: Option<&'a str>,
    pub logo: Pose,
}

pub fn zona(e: &Estado, x: f32, y: f32) -> Option<Zona> {
    let fija = FIJAS.iter().find(|(_, c)| c.contiene(x, y)).map(|(z, _)| *z);
    fija.or_else(|| {
        // El elegido se dibuja arriba de los demás.
        let toca = |i: usize| e.escala.caja(&e.pantallas[i]).contiene(x, y);
        let n = e.pantallas.len();
        let orden = std::iter::once(e.elegida).chain(0..n).filter(|&i| i < n);
        orden.into_iter().find(|&i| toca(i)).map(Zona::Pantalla)
    })
}

pub fn numero(n: f64) -> String {
    let t = format!("{n:.1}");
    t.strip_suffix(".0").unwrap_or(&t).replace('.', ",")
}

fn letra(tam: f32, color: Color) -> Letra {
    Letra { tam, fuerte: false, color, centrada: false }
}

fn titulo(tam: f32, color: Color) -> Letra {
    Letra { tam, fuerte: true, color, centrada: true }
}

pub fn ventana(p: &Pintor, e: &Estado) {
    let texto = |t: &str, x: f32, y: f32, w: f32, h: f32, l: Letra| p.texto(t, caja(x, y, w, h), l);
    p.logo(24.0, 16.0, 34.0, e.logo);
    let lema =
        "Acomodá las pantallas como están en tu mesa: el cursor va a cruzar a la misma altura.";
    texto(lema, 24.0, 61.0, 600.0, 24.0, letra(13.5, SUAVE));

    p.placa(MESA, 14.0, HUNDIDO);
    let orden = (0..e.pantallas.len()).filter(|&i| i != e.elegida).chain([e.elegida]);
    for i in orden.filter(|&i| i < e.pantallas.len()) {
        pantalla(p, e, i);
    }
    cruces(p, e);

    p.placa(FICHA, 14.0, PANEL);
    if let Some(m) = e.pantallas.get(e.elegida) {
        let nombre = format!("{} · {}", e.elegida + 1, m.nombre);
        texto(&nombre, 44.0, 464.0, 380.0, 26.0, Letra { fuerte: true, ..letra(17.0, TEXTO) });
        let posicion = if m.vertical() { "vertical" } else { "horizontal" };
        let px = format!("{} × {} píxeles, {posicion}", m.px.ancho, m.px.alto);
        texto(&px, 44.0, 490.0, 380.0, 20.0, letra(13.5, SUAVE));
        let cm = format!("{} × {} cm", numero(m.ancho() / 10.0), numero(m.alto() / 10.0));
        texto(&cm, 44.0, 511.0, 380.0, 20.0, letra(13.5, SUAVE));
        texto("Diagonal en pulgadas", 448.0, 462.0, 180.0, 22.0, letra(13.0, SUAVE));
        texto("Mover de a 1 mm", 656.0, 462.0, 180.0, 22.0, letra(13.0, SUAVE));
        for (z, c) in FIJAS {
            match z {
                Zona::Menos | Zona::Mas | Zona::Correr(..) => {
                    boton(p, e, z, c);
                    dibujo(p, z, c);
                }
                Zona::Diagonal => {
                    p.placa(c, 9.0, HUNDIDO);
                    let editando = e.escrito.is_some();
                    let trazo = if editando || e.encima == Some(z) { ACTIVO } else { BORDE };
                    p.contorno(c, 9.0, trazo, if editando { 2.0 } else { 1.0 });
                    let t = e.escrito.map_or_else(|| numero(m.diagonal), |t| format!("{t}|"));
                    p.texto(&t, c, titulo(16.0, TEXTO));
                }
                _ => {}
            }
        }
    }

    for (z, c) in FIJAS {
        match z {
            Zona::Activo => {
                p.placa(caja(c.x, c.y, 216.0, c.h), 18.0, PIEZA);
                opcion(p, e, z, c, "Activo", !e.pausado);
            }
            Zona::Pausa => opcion(p, e, z, c, "En pausa", e.pausado),
            Zona::Guia => {
                boton(p, e, z, c);
                p.texto("Ajustar con la línea guía", c, titulo(14.0, TEXTO));
            }
            Zona::Arranque => casilla(p, e, z, c, "Iniciar con Windows", e.arranque),
            Zona::Saltar => {
                casilla(
                    p,
                    e,
                    z,
                    c,
                    "Si al lado no hay pantalla, saltar a la más cercana",
                    e.saltar,
                );
            }
            _ => {}
        }
    }
    let (pie, color) = match e.aviso {
        Some(t) => (t, ACTIVO),
        None => ("Al cerrar esta ventana, Mouser sigue funcionando junto al reloj.", SUAVE),
    };
    texto(pie, 24.0, 612.0, 832.0, 24.0, letra(13.0, color));
}

fn pantalla(p: &Pintor, e: &Estado, i: usize) {
    let m = &e.pantallas[i];
    let c = e.escala.caja(m).adentro(1.0);
    let elegida = i == e.elegida;
    let encima = e.encima == Some(Zona::Pantalla(i));
    let (relleno, fuerte, suave) = match (elegida, encima) {
        (true, _) => (ACTIVO, TINTA, 0x4A1A10),
        (_, true) => (PIEZA_CLARA, TEXTO, SUAVE),
        _ => (PIEZA, TEXTO, SUAVE),
    };
    p.placa(c, 10.0, relleno);
    if !elegida {
        p.contorno(c, 10.0, BORDE, 1.0);
    }
    let alto = (c.h * 0.3).clamp(14.0, 44.0);
    let (_, cy) = c.centro();
    let fila = |y: f32, h: f32| caja(c.x + 4.0, y, c.w - 8.0, h);
    p.texto(&(i + 1).to_string(), fila(cy - alto, alto), titulo(alto * 0.85, fuerte));
    if c.h > 90.0 && c.w > 70.0 {
        let renglon = |color| Letra { centrada: true, ..letra(12.5, color) };
        p.texto(&m.nombre, fila(cy + 4.0, 18.0), renglon(fuerte));
        p.texto(&format!("{}″", numero(m.diagonal)), fila(cy + 22.0, 18.0), renglon(suave));
    }
}

/// Marca los tramos por donde el cursor puede cruzar.
fn cruces(p: &Pintor, e: &Estado) {
    for (i, a) in e.pantallas.iter().enumerate() {
        for b in e.pantallas.iter().skip(i + 1) {
            let (ca, cb) = (e.escala.caja(a), e.escala.caja(b));
            let junto = |p: f64, q: f64| (p - q).abs() < 0.5;
            let (y0, y1) = (ca.y.max(cb.y) + 4.0, (ca.y + ca.h).min(cb.y + cb.h) - 4.0);
            let (x0, x1) = (ca.x.max(cb.x) + 4.0, (ca.x + ca.w).min(cb.x + cb.w) - 4.0);
            if y1 > y0 && (junto(a.derecha(), b.x) || junto(b.derecha(), a.x)) {
                let x = ca.x.max(cb.x);
                p.linea((x, y0), (x, y1), TEXTO, 3.0);
            } else if x1 > x0 && (junto(a.abajo(), b.y) || junto(b.abajo(), a.y)) {
                let y = ca.y.max(cb.y);
                p.linea((x0, y), (x1, y), TEXTO, 3.0);
            }
        }
    }
}

fn boton(p: &Pintor, e: &Estado, z: Zona, c: Caja) {
    p.placa(c, 9.0, if e.encima == Some(z) { PIEZA_CLARA } else { PIEZA });
}

fn opcion(p: &Pintor, e: &Estado, z: Zona, c: Caja, t: &str, elegida: bool) {
    let color = if elegida {
        p.placa(c.adentro(3.0), 15.0, ACTIVO);
        TINTA
    } else if e.encima == Some(z) {
        TEXTO
    } else {
        SUAVE
    };
    p.texto(t, c, titulo(13.5, color));
}

fn casilla(p: &Pintor, e: &Estado, z: Zona, c: Caja, t: &str, si: bool) {
    let cuadro = caja(c.x, c.y + 10.0, 20.0, 20.0);
    if si {
        p.placa(cuadro, 5.0, ACTIVO);
        let (x, y) = (cuadro.x, cuadro.y);
        p.linea((x + 4.5, y + 10.5), (x + 8.5, y + 14.5), TINTA, 2.0);
        p.linea((x + 8.0, y + 14.5), (x + 15.5, y + 6.0), TINTA, 2.0);
    } else {
        p.contorno(cuadro, 5.0, if e.encima == Some(z) { TEXTO } else { BORDE }, 1.5);
    }
    p.texto(t, caja(c.x + 30.0, c.y, c.w - 30.0, c.h), letra(13.5, TEXTO));
}

fn dibujo(p: &Pintor, z: Zona, c: Caja) {
    let (x, y) = c.centro();
    let linea = |a: (f32, f32), b: (f32, f32)| {
        p.linea((x + a.0, y + a.1), (x + b.0, y + b.1), TEXTO, 2.0);
    };
    match z {
        Zona::Correr(dx, dy) => {
            let (dx, dy) = (dx as f32, dy as f32);
            let punta = (dx * 7.0, dy * 7.0);
            linea((-punta.0, -punta.1), punta);
            linea((dx + dy * 6.0, dy + dx * 6.0), punta);
            linea((dx - dy * 6.0, dy - dx * 6.0), punta);
        }
        _ => {
            linea((-7.0, 0.0), (7.0, 0.0));
            if z == Zona::Mas {
                linea((0.0, -7.0), (0.0, 7.0));
            }
        }
    }
}

/// Una de las pantallas completas de la línea guía. Se dibuja en píxeles, pero con las medidas en
/// milímetros: así se ve igual de grande en todos los monitores.
pub fn guia(p: &Pintor, ps: &[Pantalla], i: usize, elegida: usize, punto: (f64, f64)) {
    let m = &ps[i];
    let k = m.mm_por_px();
    let px = |mm: f64| (mm / k) as f32;
    let (w, h) = (m.px.ancho as f32, m.px.alto as f32);
    // Una regla cada 5 cm: si los tamaños están bien, coinciden arriba y abajo a la vez.
    const REGLA: f64 = 50.0;
    let mut y = (m.y / REGLA).ceil() * REGLA;
    while y < m.abajo() {
        p.linea((0.0, px(y - m.y)), (w, px(y - m.y)), PIEZA_CLARA, px(0.3).max(1.0));
        y += REGLA;
    }
    let apilados =
        ps.iter().any(|o| o.derecha() > m.x + 1.0 && o.x < m.derecha() - 1.0 && o.y != m.y);
    if apilados {
        let mut x = (m.x / REGLA).ceil() * REGLA;
        while x < m.derecha() {
            p.linea((px(x - m.x), 0.0), (px(x - m.x), h), PIEZA_CLARA, px(0.3).max(1.0));
            x += REGLA;
        }
        p.linea((px(punto.0 - m.x), 0.0), (px(punto.0 - m.x), h), ACTIVO, px(0.8));
    }

    let es = i == elegida;
    let ancho = px(150.0).min(w * 0.9);
    let u = (ancho / 150.0).min(h / 90.0);
    let c = caja((w - ancho) / 2.0, h / 2.0 - 30.0 * u, ancho, 60.0 * u);
    p.placa(c, 4.0 * u, if es { ACTIVO } else { PIEZA });
    let (fuerte, suave) = if es { (TINTA, 0x4A1A10) } else { (TEXTO, SUAVE) };
    let fila = |y: f32, alto: f32| caja(c.x + 3.0 * u, c.y + y * u, c.w - 6.0 * u, alto * u);
    let nombre = format!("{} · {} · {}″", i + 1, m.nombre, numero(m.diagonal));
    p.texto(&nombre, fila(4.0, 10.0), titulo(6.5 * u, fuerte));
    let que =
        if es { "Estás moviendo la línea de esta pantalla" } else { "Tab: mover la de esta" };
    p.texto(que, fila(15.0, 8.0), titulo(4.6 * u, fuerte));
    let renglones = [
        "Llevá el mouse al borde entre las dos pantallas y mirá las líneas:",
        "si quedan cortadas, usá ↑ y ↓ o la rueda hasta que sigan derecho.",
        "Con Mayús, de a poquito.  Enter guarda.  Esc cancela.",
    ];
    for (n, t) in renglones.iter().enumerate() {
        let l = Letra { centrada: true, ..letra(4.1 * u, suave) };
        p.texto(t, fila(27.0 + 8.5 * n as f32, 8.0), l);
    }
    // Encima de todo, para que se pueda seguir de lado a lado.
    p.linea((0.0, px(punto.1 - m.y)), (w, px(punto.1 - m.y)), ACTIVO, px(0.8));
}
