//! Dibujo con Direct2D.

use crate::sistema;
use nucleo::marca::{self, Pose, Trazo};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{Result, w};
use windows_numerics::{Matrix3x2, Vector2};

pub type Color = u32;
pub const FONDO: Color = marca::TINTA;
pub const HUNDIDO: Color = 0x0C0E11;
pub const PANEL: Color = 0x202329;
pub const PIEZA: Color = 0x343840;
pub const PIEZA_CLARA: Color = 0x454A54;
pub const BORDE: Color = 0x5A606B;
pub const TEXTO: Color = 0xFFFFFF;
pub const SUAVE: Color = 0xA9AEB8;
pub const ACTIVO: Color = marca::ROJO;
/// Lo que se escribe encima de lo activo.
pub const TINTA: Color = marca::TINTA;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caja {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn caja(x: f32, y: f32, w: f32, h: f32) -> Caja {
    Caja { x, y, w, h }
}

impl Caja {
    pub fn contiene(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn adentro(&self, m: f32) -> Self {
        caja(self.x + m, self.y + m, self.w - 2.0 * m, self.h - 2.0 * m)
    }
    pub fn centro(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    fn d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h }
    }
}

fn v((x, y): (f32, f32)) -> Vector2 {
    Vector2 { x, y }
}

fn color(c: Color) -> D2D1_COLOR_F {
    let canal = |n: u32| ((c >> n) & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: canal(16), g: canal(8), b: canal(0), a: 1.0 }
}

pub struct Letra {
    pub tam: f32,
    pub fuerte: bool,
    pub color: Color,
    pub centrada: bool,
}

/// Los trazos del logo, ya preparados para dibujarlos a cualquier tamaño.
struct Logo {
    letras: ID2D1PathGeometry,
    cursor: ID2D1PathGeometry,
    estela: ID2D1PathGeometry,
    chispa: ID2D1PathGeometry,
    redondo: ID2D1StrokeStyle,
}

fn figura(f: &ID2D1Factory, d: &str) -> Result<ID2D1PathGeometry> {
    unsafe {
        let g = f.CreatePathGeometry()?;
        let s = g.Open()?;
        s.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
        let mut abierta = false;
        for t in marca::trazos(d) {
            match t {
                Trazo::Empezar(p) => {
                    if abierta {
                        s.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    s.BeginFigure(v(p), D2D1_FIGURE_BEGIN_FILLED);
                    abierta = true;
                }
                Trazo::Linea(p) => s.AddLine(v(p)),
                Trazo::Curva(a, b, c) => {
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(a), point2: v(b), point3: v(c) });
                }
                Trazo::Cerrar => {
                    s.EndFigure(D2D1_FIGURE_END_CLOSED);
                    abierta = false;
                }
            }
        }
        if abierta {
            s.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        s.Close()?;
        Ok(g)
    }
}

impl Logo {
    fn nuevo(f: &ID2D1Factory) -> Result<Self> {
        let trazo = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            ..Default::default()
        };
        Ok(Self {
            letras: figura(f, marca::LETRAS)?,
            cursor: figura(f, marca::CURSOR)?,
            estela: figura(f, marca::ESTELA)?,
            chispa: figura(f, marca::CHISPA)?,
            redondo: unsafe { f.CreateStrokeStyle(&trazo, None)? },
        })
    }
}

/// Primero agranda, después gira y al final corre.
fn matriz(escala: f32, giro: f32, (x, y): (f32, f32)) -> Matrix3x2 {
    let (s, c) = giro.to_radians().sin_cos();
    Matrix3x2 {
        m11: escala * c,
        m12: escala * s,
        m21: -escala * s,
        m22: escala * c,
        m31: x,
        m32: y,
    }
}

pub struct Pintor {
    logo: Logo,
    lienzo: ID2D1HwndRenderTarget,
    pincel: ID2D1SolidColorBrush,
    textos: IDWriteFactory,
}

impl Pintor {
    /// `dpi` dice cuántos píxeles mide una unidad de dibujo: con 96, una unidad es un píxel.
    pub fn nuevo(hwnd: HWND, dpi: f32) -> Result<Self> {
        let mut r = RECT::default();
        unsafe {
            GetClientRect(hwnd, &mut r)?;
            let comun =
                D2D1_RENDER_TARGET_PROPERTIES { dpiX: dpi, dpiY: dpi, ..Default::default() };
            let ventana = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U { width: r.right as u32, height: r.bottom as u32 },
                presentOptions: D2D1_PRESENT_OPTIONS_IMMEDIATELY,
            };
            let fabrica = sistema::fabrica_d2d()?;
            let logo = Logo::nuevo(&fabrica)?;
            let lienzo = fabrica.CreateHwndRenderTarget(&comun, &ventana)?;
            let pincel = lienzo.CreateSolidColorBrush(&color(TEXTO), None)?;
            Ok(Self { logo, lienzo, pincel, textos: sistema::fabrica_de_texto()? })
        }
    }

    /// La ventana cambió de tamaño, en píxeles.
    pub fn medir(&self, ancho: i32, alto: i32) -> Result<()> {
        let nuevo = D2D_SIZE_U { width: ancho.max(1) as u32, height: alto.max(1) as u32 };
        unsafe { self.lienzo.Resize(&nuevo) }
    }

    /// Un error significa que hay que crear otro pintor: se perdió la tarjeta gráfica.
    pub fn cuadro(&self, fondo: Color, dibujar: impl FnOnce(&Self)) -> Result<()> {
        unsafe {
            self.lienzo.BeginDraw();
            self.lienzo.Clear(Some(&color(fondo)));
            dibujar(self);
            self.lienzo.EndDraw(None, None)
        }
    }

    fn con(&self, c: Color) -> &ID2D1SolidColorBrush {
        unsafe { self.pincel.SetColor(&color(c)) };
        &self.pincel
    }

    pub fn placa(&self, c: Caja, radio: f32, relleno: Color) {
        let r = D2D1_ROUNDED_RECT { rect: c.d2d(), radiusX: radio, radiusY: radio };
        unsafe { self.lienzo.FillRoundedRectangle(&r, self.con(relleno)) };
    }

    pub fn contorno(&self, c: Caja, radio: f32, trazo: Color, grosor: f32) {
        let r = D2D1_ROUNDED_RECT {
            rect: c.adentro(grosor / 2.0).d2d(),
            radiusX: radio,
            radiusY: radio,
        };
        unsafe { self.lienzo.DrawRoundedRectangle(&r, self.con(trazo), grosor, None) };
    }

    pub fn linea(&self, a: (f32, f32), b: (f32, f32), trazo: Color, grosor: f32) {
        unsafe { self.lienzo.DrawLine(v(a), v(b), self.con(trazo), grosor, None) };
    }

    /// El logo con la esquina en `(x, y)` y las letras de `alto`.
    pub fn logo(&self, x: f32, y: f32, alto: f32, pose: Pose) {
        let k = alto / marca::MEDIDA.1;
        let (l, r, g) = (&self.lienzo, ACTIVO, &self.logo);
        let en = |(px, py): (f32, f32)| (x + px * k, y + py * k);
        let tenue = |opacidad: f32| {
            let c = D2D1_COLOR_F { a: opacidad, ..color(r) };
            unsafe { self.pincel.SetColor(&c) };
            &self.pincel
        };
        unsafe {
            l.SetTransform(&matriz(k, 0.0, (x, y)));
            l.FillGeometry(&g.letras, self.con(TEXTO), None);
            l.DrawGeometry(&g.chispa, tenue(pose.chispa), 2.5, &g.redondo);
            // Gira y se achica alrededor de su centro, no de la punta.
            let giro = matriz(k * pose.escala, pose.giro, (0.0, 0.0));
            let (ex, ey) = marca::EJE;
            let eje = (giro.m11 * ex + giro.m21 * ey, giro.m12 * ex + giro.m22 * ey);
            let (cx, cy) = en((marca::SITIO.0 + ex + pose.x, marca::SITIO.1 + ey + pose.y));
            l.SetTransform(&Matrix3x2 { m31: cx - eje.0, m32: cy - eje.1, ..giro });
            l.DrawGeometry(&g.estela, tenue(pose.estela), 3.0, &g.redondo);
            l.FillGeometry(&g.cursor, self.con(r), None);
            l.DrawGeometry(&g.cursor, self.con(r), 2.0, &g.redondo);
            l.SetTransform(&matriz(1.0, 0.0, (0.0, 0.0)));
        }
    }

    /// En una sola línea, centrado a lo alto. Lo que no entra se corta.
    pub fn texto(&self, t: &str, c: Caja, l: Letra) {
        let peso = if l.fuerte { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
        let letras: Vec<u16> = t.encode_utf16().collect();
        unsafe {
            let Ok(f) = self.textos.CreateTextFormat(
                w!("Segoe UI"),
                None,
                peso,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                l.tam,
                w!("es"),
            ) else {
                return;
            };
            _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            if l.centrada {
                _ = f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            }
            self.lienzo.DrawText(
                &letras,
                &f,
                &c.d2d(),
                self.con(l.color),
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}
