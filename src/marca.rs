//! La marca: los trazos y la animación de `arte/mouser-animado-fondo-oscuro.svg`.

/// Color de lo activo y del cursor del logo.
pub const ROJO: u32 = 0xFF4F2E;
pub const TINTA: u32 = 0x16181D;

pub const LETRAS: &str = "M0 17H21V28C27 19 35 15 45 15C56 15 65 20 70 29C76 20 85 15 96 15C114 15 125 28 125 48V100H103V52C103 41 99 36 90 36C81 36 74 43 74 53V100H52V52C52 41 47 36 38 36C28 36 22 43 22 54V100H0Z\
    M174 15H208C229 15 241 27 241 48V69C241 90 229 102 208 102H174C153 102 141 90 141 69V48C141 27 153 15 174 15ZM174 34C165 34 160 39 160 48V69C160 78 165 83 174 83H208C217 83 222 78 222 69V48C222 39 217 34 208 34Z\
    M258 17H280V65C280 76 285 82 295 82C307 82 315 74 315 63V17H337V100H315V90C309 98 300 102 289 102C270 102 258 89 258 69Z\
    M353 88L365 73C372 79 382 84 393 84C400 84 404 82 404 77C404 73 400 71 389 69C369 65 356 59 356 42C356 26 370 15 390 15C403 15 415 19 424 27L413 42C406 37 398 33 390 33C382 33 378 35 378 40C378 44 383 46 393 48C414 52 426 58 426 75C426 92 413 102 392 102C377 102 362 97 353 88Z\
    M521 66H459C462 77 470 83 482 83C491 83 498 80 503 73L518 86C510 96 497 102 481 102C455 102 437 84 437 59C437 34 455 15 480 15C506 15 521 34 521 58ZM459 51H500C498 40 491 34 480 34C469 34 462 40 459 51Z\
    M538 17H560V29C566 20 575 16 586 16H590V38H584C570 38 560 46 560 61V100H538Z";
pub const CURSOR: &str = "M-14-16L17-2 4 2 10 13 3 17-3 6-14 11Z";
pub const ESTELA: &str = "M15 9L23 13M11 16L16 19";
pub const CHISPA: &str = "M166 46L170 44M169 38L172 40M178 36L177 39";
/// Ancho y alto de las letras.
pub const MEDIDA: (f32, f32) = (590.0, 102.0);
/// Centro de la «o», donde descansa el cursor.
pub const SITIO: (f32, f32) = (192.0, 58.0);
/// Alrededor de qué punto gira: el centro del cursor con su estela.
pub const EJE: (f32, f32) = (4.5, 1.5);

/// Milisegundos desde que se abre la ventana hasta que el cursor queda quieto.
pub const DURACION: f32 = DEMORA + LARGO;
const DEMORA: f32 = 90.0;
const LARGO: f32 = 540.0;

type Punto = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trazo {
    Empezar(Punto),
    Linea(Punto),
    Curva(Punto, Punto, Punto),
    Cerrar,
}

/// Lee un camino de SVG. Solo lo que usa el logo: M, L, H, V, C y Z en coordenadas absolutas.
pub fn trazos(d: &str) -> Vec<Trazo> {
    let mut r = Vec::new();
    let mut p = (0.0, 0.0);
    let mut resto = d.trim_start();
    while let Some(orden) = resto.chars().next() {
        let fin = resto[1..].find(|c: char| c.is_ascii_alphabetic()).map_or(resto.len(), |i| i + 1);
        let n = numeros(&resto[1..fin]);
        resto = &resto[fin..];
        match orden {
            'Z' => r.push(Trazo::Cerrar),
            'H' => n.iter().for_each(|&x| {
                p.0 = x;
                r.push(Trazo::Linea(p));
            }),
            'V' => n.iter().for_each(|&y| {
                p.1 = y;
                r.push(Trazo::Linea(p));
            }),
            'C' => n.as_chunks::<6>().0.iter().for_each(|&[a, b, c, d, x, y]| {
                p = (x, y);
                r.push(Trazo::Curva((a, b), (c, d), p));
            }),
            'M' | 'L' => n.as_chunks::<2>().0.iter().enumerate().for_each(|(i, &[x, y])| {
                p = (x, y);
                r.push(if orden == 'M' && i == 0 { Trazo::Empezar(p) } else { Trazo::Linea(p) });
            }),
            _ => {}
        }
    }
    r
}

/// Separados por espacios, por comas o por el signo del siguiente.
fn numeros(t: &str) -> Vec<f32> {
    let mut r = Vec::new();
    for parte in t.split([' ', ',']) {
        let mut desde = 0;
        for (i, _) in parte.match_indices('-').filter(|(i, _)| *i > 0) {
            r.extend(parte[desde..i].parse::<f32>());
            desde = i;
        }
        r.extend(parte[desde..].parse::<f32>());
    }
    r
}

/// Cómo está el cursor en un instante de la animación.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    /// En grados.
    pub giro: f32,
    pub escala: f32,
    /// Opacidad de la estela y de las chispas del clic.
    pub estela: f32,
    pub chispa: f32,
}

impl Pose {
    pub const QUIETO: Self =
        Self { x: 0.0, y: 0.0, giro: 0.0, escala: 1.0, estela: 1.0, chispa: 0.0 };
}

type Curva = [f32; 4];
const SUAVE: Curva = [0.25, 0.1, 0.25, 1.0];
const LLEGA: Curva = [0.0, 0.0, 0.58, 1.0];
const VAIVEN: Curva = [0.42, 0.0, 0.58, 1.0];

/// `cubic-bezier` de CSS.
fn curva([x1, y1, x2, y2]: Curva, x: f32) -> f32 {
    let b = |a: f32, c: f32, t: f32| {
        let s = 1.0 - t;
        3.0 * s * s * t * a + 3.0 * s * t * t * c + t * t * t
    };
    let (mut a, mut c) = (0.0, 1.0);
    for _ in 0..20 {
        let t = (a + c) / 2.0;
        if b(x1, x2, t) < x { a = t } else { c = t }
    }
    b(y1, y2, (a + c) / 2.0)
}

fn entre<const N: usize>(cuadros: &[(f32, [f32; N], Curva)], t: f32) -> [f32; N] {
    let i = cuadros.iter().rposition(|c| c.0 <= t).unwrap_or(0);
    let (t0, a, suavidad) = cuadros[i];
    let Some(&(t1, b, _)) = cuadros.get(i + 1) else { return a };
    let k = curva(suavidad, (t - t0) / (t1 - t0));
    std::array::from_fn(|n| a[n] + (b[n] - a[n]) * k)
}

pub fn pose(ms: f32) -> Pose {
    let t = ((ms - DEMORA) / LARGO).clamp(0.0, 1.0);
    let vuelo = [
        (0.0, [472.0, 24.0, -25.0, 1.0], [0.33, 0.19, 0.7, 0.75]),
        (0.31, [135.0, 12.0, -18.0, 1.0], [0.2, 0.42, 0.35, 1.0]),
        (0.55, [-6.0, -3.0, 7.0, 0.92], LLEGA),
        (0.71, [5.0, 2.0, -4.0, 1.04], VAIVEN),
        (0.85, [-1.5, -0.6, 1.0, 1.0], LLEGA),
        (1.0, [0.0, 0.0, 0.0, 1.0], SUAVE),
    ];
    let estela = [
        (0.0, [1.0], SUAVE),
        (0.43, [1.0], SUAVE),
        (0.55, [0.0], SUAVE),
        (0.64, [0.0], SUAVE),
        (0.84, [1.0], SUAVE),
    ];
    let chispa =
        [(0.0, [0.0], SUAVE), (0.49, [0.0], SUAVE), (0.56, [1.0], SUAVE), (0.75, [0.0], SUAVE)];
    let [x, y, giro, escala] = entre(&vuelo, t);
    let ([estela], [chispa]) = (entre(&estela, t), entre(&chispa, t));
    Pose { x, y, giro, escala, estela, chispa }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn son_los_trazos_del_original() {
        for svg in
            ["mouser", "mouser-fondo-oscuro", "mouser-animado", "mouser-animado-fondo-oscuro"]
        {
            let svg = std::fs::read_to_string(format!("arte/{svg}.svg")).unwrap();
            assert!(
                svg.contains(CURSOR) && svg.contains(ESTELA) && svg.contains("translate(192 58)")
            );
            let letras: Vec<&str> =
                svg.split(" d=\"").skip(1).take(6).map(|p| p.split('"').next().unwrap()).collect();
            assert_eq!(letras.concat(), LETRAS);
        }
    }

    #[test]
    fn camino() {
        use Trazo::*;
        assert_eq!(
            trazos("M-14-16L17-2 4 2ZM1,2H5V7C1 2 3 4 5 6"),
            [
                Empezar((-14.0, -16.0)),
                Linea((17.0, -2.0)),
                Linea((4.0, 2.0)),
                Cerrar,
                Empezar((1.0, 2.0)),
                Linea((5.0, 2.0)),
                Linea((5.0, 7.0)),
                Curva((1.0, 2.0), (3.0, 4.0), (5.0, 6.0)),
            ]
        );
        // Seis letras; la «o» y la «e» llevan un hueco.
        assert_eq!(trazos(LETRAS).iter().filter(|t| **t == Cerrar).count(), 8);
    }

    #[test]
    fn la_animacion_entra_y_se_queda_quieta() {
        assert!((pose(0.0).x - 472.0).abs() < 0.01 && (pose(0.0).giro + 25.0).abs() < 0.01);
        assert_eq!(pose(DURACION), Pose::QUIETO);
        assert_eq!(pose(99999.0), Pose::QUIETO);
        assert!((pose(90.0 + 540.0 * 0.55).x + 6.0).abs() < 0.1);
        assert!(pose(90.0 + 540.0 * 0.56).chispa > 0.95);
        let xs: Vec<f32> =
            (0..=20).map(|i| pose(90.0 + 540.0 * 0.55 * i as f32 / 20.0).x).collect();
        assert!(xs.windows(2).all(|w| w[1] < w[0]), "avanza siempre hacia la «o»: {xs:?}");
    }
}
