//! Dibuja la ventana de Mausi y la línea guía con dos monitores de ejemplo, y las guarda en BMP. Es para las capturas
//! del README y de la Microsoft Store: `fotos CARPETA`. Usa el mismo código que las dibuja en el programa.

#[cfg(windows)]
#[path = "../src/paquete.rs"]
#[allow(dead_code)]
mod paquete;
#[cfg(windows)]
#[path = "../src/pintura.rs"]
#[allow(dead_code)]
mod pintura;
#[cfg(windows)]
#[path = "../src/sistema.rs"]
#[allow(dead_code)]
mod sistema;
#[cfg(windows)]
#[path = "../src/vistas.rs"]
#[allow(dead_code)]
mod vistas;

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
use {
    nucleo::geometria::{Pantalla, Px},
    pintura::Pintor,
    windows::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*},
    windows::core::{Result, w},
};

#[cfg(windows)]
fn monitor(nombre: &str, px: (i32, i32, i32, i32), diagonal: f64, x: f64, y: f64) -> Pantalla {
    let (izquierda, arriba, ancho, alto) = px;
    let px = Px { x: izquierda, y: arriba, ancho, alto };
    Pantalla { id: nombre.into(), nombre: nombre.into(), px, diagonal, x, y }
}

/// Pinta en una ventana de ese tamaño, que tiene que entrar en la pantalla, y la guarda.
#[cfg(windows)]
fn foto(archivo: &str, ancho: i32, alto: i32, dpi: f32, pintar: impl Fn(&Pintor)) -> Result<()> {
    unsafe {
        let estilo = WS_POPUP | WS_VISIBLE;
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            w!("Static"),
            None,
            estilo,
            0,
            0,
            ancho,
            alto,
            None,
            None,
            None,
            None,
        )?;
        let pintor = Pintor::nuevo(hwnd, dpi)?;
        for _ in 0..3 {
            pintor.cuadro(pintura::FONDO, &pintar)?;
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        let pantalla = GetDC(None);
        let memoria = CreateCompatibleDC(Some(pantalla));
        let mapa = CreateCompatibleBitmap(pantalla, ancho, alto);
        SelectObject(memoria, mapa.into());
        BitBlt(memoria, 0, 0, ancho, alto, Some(pantalla), 0, 0, SRCCOPY)?;
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: ancho,
                biHeight: alto,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut puntos = vec![0u8; (ancho * alto * 4) as usize];
        let donde = Some(puntos.as_mut_ptr().cast());
        GetDIBits(memoria, mapa, 0, alto as u32, donde, &mut info, DIB_RGB_COLORS);
        let mut bmp = b"BM".to_vec();
        for n in [54 + puntos.len() as u32, 0, 54, 40, ancho as u32, alto as u32] {
            bmp.extend(n.to_le_bytes());
        }
        bmp.extend([1, 0, 32, 0]);
        bmp.extend([0; 24]);
        bmp.extend(puntos);
        std::fs::write(archivo, bmp)?;
        DestroyWindow(hwnd)
    }
}

#[cfg(windows)]
fn main() -> Result<()> {
    use nucleo::idioma::Idioma;
    let carpeta = std::env::args().nth(1).expect("falta la carpeta");
    // El vertical se vende como de 27 pulgadas y el horizontal, como de 32.
    let mut dos = vec![
        monitor("Monitor 27", (0, 0, 2160, 3840), 26.7, 0.0, 0.0),
        monitor("Monitor 32", (2160, 1230, 3840, 2160), 31.6, 0.0, 149.0),
    ];
    dos[1].x = dos[0].derecha();
    let mut tres = vec![
        monitor("Notebook", (0, 900, 1920, 1200), 14.0, 0.0, 330.0),
        monitor("Monitor 32", (1920, 0, 3840, 2160), 31.6, 0.0, 60.0),
        monitor("Monitor 24", (5760, 0, 1080, 1920), 23.8, 0.0, 0.0),
    ];
    tres[1].x = tres[0].derecha();
    tres[2].x = tres[1].derecha();
    for (idioma, i) in [(Idioma::Espanol, "es"), (Idioma::Ingles, "en")] {
        let textos = idioma.textos();
        for (nombre, ps, elegida) in [("ventana", &dos, 0), ("tres", &tres, 1)] {
            let e = vistas::Estado {
                pantallas: ps,
                elegida,
                escala: vistas::Escala::para(ps),
                encima: None,
                pausado: false,
                rechazado: false,
                saltar: false,
                arranque: true,
                escrito: None,
                aviso: None,
                logo: nucleo::marca::Pose::QUIETO,
                textos,
            };
            let (ancho, alto) = (vistas::ANCHO * 1.5, vistas::ALTO * 1.5);
            foto(&format!("{carpeta}/{i}-{nombre}.bmp"), ancho as i32, alto as i32, 144.0, |p| {
                vistas::ventana(p, &e)
            })?;
        }
        // La guía, a un cuarto de su tamaño: cada monitor entero no entra en la pantalla.
        for (n, m) in dos.iter().enumerate() {
            let archivo = format!("{carpeta}/{i}-guia-{}.bmp", n + 1);
            foto(&archivo, m.px.ancho / 4, m.px.alto / 4, 24.0, |p| {
                vistas::guia(p, &dos, n, 1, (500.0, 215.0), textos)
            })?;
        }
    }
    Ok(())
}
