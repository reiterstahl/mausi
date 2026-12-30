//! Mueve el ratón como lo haría una mano y mide dónde aparece al cruzar. Necesita `mouser --prueba`
//! funcionando, dos monitores de costado y un acomodo ya guardado.
//!
//! A propósito no usa nada del código de Mouser: si compartieran las cuentas, un error en ellas no se vería.
//!
//! `probar` mide 50 cruces. `probar jaula` encierra el cursor en un monitor, como hacen los juegos, y
//! comprueba que Mouser lo respete. `probar menu` abre el menú del icono y `probar desbloqueo` avisa que se
//! desbloqueó la sesión. `probar reabrir` cierra la ventana y la pide enseguida. `probar boton` cruza con el botón apretado, como al arrastrar.

#[cfg(not(windows))]
fn main() {}

/// Un monitor visto de costado: qué filas de píxeles tiene y a qué altura de la mesa están.
#[cfg(windows)]
struct Monitor {
    r: windows::Win32::Foundation::RECT,
    arriba: f64,
    abajo: f64,
}

#[cfg(windows)]
impl Monitor {
    fn nuevo(r: windows::Win32::Foundation::RECT, pulgadas: f64, arriba: f64) -> Self {
        // El alto, por semejanza de triángulos con la diagonal.
        let (ancho, alto) = ((r.right - r.left) as f64, (r.bottom - r.top) as f64);
        let proporcion = ancho / alto;
        let alto_mm = pulgadas * 25.4 / (1.0 + proporcion * proporcion).sqrt();
        Self { r, arriba, abajo: arriba + alto_mm }
    }
    fn contiene(&self, (x, y): (i32, i32)) -> bool {
        (self.r.left..self.r.right).contains(&x) && (self.r.top..self.r.bottom).contains(&y)
    }
    /// En milímetros, al medio de la fila.
    fn altura(&self, y: i32) -> f64 {
        let parte = ((y - self.r.top) as f64 + 0.5) / (self.r.bottom - self.r.top) as f64;
        self.arriba + (self.abajo - self.arriba) * parte
    }
}

#[cfg(windows)]
fn main() {
    use std::time::Duration;
    use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::HiDpi::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{BOOL, w};

    unsafe extern "system" fn anotar(_: HMONITOR, _: HDC, r: *mut RECT, l: LPARAM) -> BOOL {
        unsafe { (*(l.0 as *mut Vec<RECT>)).push(*r) };
        true.into()
    }
    let donde = || unsafe {
        let mut p = POINT::default();
        _ = GetCursorPos(&mut p);
        (p.x, p.y)
    };
    let poner = |x, y| unsafe {
        _ = SetCursorPos(x, y);
        std::thread::sleep(Duration::from_millis(15));
    };
    let mover = |dx, dy| unsafe {
        let mi = MOUSEINPUT { dx, dy, dwFlags: MOUSEEVENTF_MOVE, ..Default::default() };
        let i = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } };
        SendInput(&[i], size_of::<INPUT>() as i32);
        std::thread::sleep(Duration::from_millis(4));
    };

    let modo = std::env::args().nth(1).unwrap_or_default();
    let aviso = match modo.as_str() {
        "menu" => Some((WM_APP + 1, 0, WM_RBUTTONUP as isize)),
        "reabrir" => Some((WM_CLOSE, 0, 0)),
        "desbloqueo" => Some((WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK as usize, 1)),
        _ => None,
    };
    if let Some((mensaje, w, l)) = aviso {
        unsafe {
            let h = FindWindowW(w!("MouserVentana"), None).expect("Mouser no está abierto");
            PostMessageW(Some(h), mensaje, WPARAM(w), LPARAM(l)).unwrap();
            if modo == "reabrir" {
                // Como un segundo Mouser que se abre justo en medio del relevo.
                std::thread::sleep(Duration::from_millis(5));
                PostMessageW(Some(h), WM_APP + 2, WPARAM(0), LPARAM(0)).unwrap();
            }
        }
        return;
    }

    let mut rs: Vec<RECT> = Vec::new();
    unsafe {
        _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut rs as isize));
    }
    rs.sort_by_key(|r| r.left);
    println!(
        "monitores: {:?}",
        rs.iter().map(|r| (r.left, r.top, r.right, r.bottom)).collect::<Vec<_>>()
    );
    let archivo = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap())
        .join("Centeran/Mouser/mouser.ini");
    let texto = std::fs::read_to_string(archivo).unwrap_or_default();
    println!("{texto}");
    let saltar = texto.contains("saltar = si");
    let mut lugares: Vec<(&str, Vec<f64>)> = texto
        .lines()
        .skip_while(|l| !l.starts_with('['))
        .filter_map(|l| l.split_once('='))
        .map(|(id, v)| (id, v.split_whitespace().map(|n| n.parse().unwrap()).collect()))
        .collect();
    // De izquierda a derecha, igual que los monitores.
    lugares.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    let ps: Vec<Monitor> =
        lugares.into_iter().zip(&rs).map(|((_, n), r)| Monitor::nuevo(*r, n[0], n[2])).collect();
    let [izq, der] = &ps[..] else { panic!("hacen falta dos monitores acomodados") };

    if modo == "jaula" {
        let r = RECT { left: 0, top: 0, right: der.r.right, bottom: der.r.bottom };
        poner(30, 900);
        unsafe { _ = ClipCursor(Some(&r)) };
        (0..30).for_each(|_| mover(-9, 0));
        let quedo = donde();
        unsafe { _ = ClipCursor(None) };
        println!("encerrado: quedó en {quedo:?}");
        std::process::exit(!der.contiene(quedo) as i32);
    }
    if modo == "esquina" {
        // A la equis del de la izquierda, de un tirón; después, bajar empujando hacia la derecha.
        let equis = (izq.r.right - 1, izq.r.top);
        let mut bien = true;
        for (dx, dy) in [(12, -12), (60, -40), (150, -200)] {
            poner(izq.r.right - 400, izq.r.top + 500);
            (0..150).for_each(|_| mover(dx, dy));
            let quedo = donde();
            (0..100).for_each(|_| mover(3, 9));
            let bajo = donde();
            println!("({dx}, {dy}): quedó en {quedo:?}, la equis es {equis:?}; al bajar, {bajo:?}");
            bien &= quedo == equis && der.contiene(bajo);
        }
        std::process::exit(!bien as i32);
    }
    let boton = |que| unsafe {
        let mi = MOUSEINPUT { dwFlags: que, ..Default::default() };
        SendInput(
            &[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }],
            size_of::<INPUT>() as i32,
        );
    };
    if modo == "boton" {
        poner(der.r.left + 20, der.r.top + 20);
        boton(MOUSEEVENTF_LEFTDOWN);
    }
    let mut fallas = 0;
    let mut peor: f64 = 0.0;
    let n = 24;
    for i in 0..=n {
        for (de, a, dx) in [(der, izq, -3), (izq, der, 3)] {
            let y = de.r.top + (de.r.bottom - de.r.top - 1) * i / n;
            let x = if dx < 0 { de.r.left + 20 } else { de.r.right - 21 };
            poner(x, y);
            let mut pasos = 0;
            while de.contiene(donde()) && pasos < 40 {
                mover(dx, 0);
                pasos += 1;
            }
            let llego = donde();
            let altura = de.altura(y);
            // Con el salto, a menos de 15 mm de una esquina se queda.
            let esquina = altura - de.arriba < 15.0 || de.abajo - altura < 15.0;
            let hay = saltar && !esquina || altura >= a.arriba - 3.0 && altura <= a.abajo + 3.0;
            let cruzo = a.contiene(llego);
            let bien = if hay {
                let error = (a.altura(llego.1) - altura.clamp(a.arriba, a.abajo)).abs();
                if cruzo {
                    peor = peor.max(error);
                }
                cruzo && error < 0.5
            } else {
                !cruzo && llego.1 == y
            };
            if !bien {
                fallas += 1;
                println!("FALLA: de ({x}, {y}) llegó a {llego:?}; había pantalla: {hay}");
            }
        }
    }
    if modo == "boton" {
        boton(MOUSEEVENTF_LEFTUP);
    }
    println!("{} cruces, {fallas} fallas, peor diferencia de altura {peor:.2} mm", 2 * (n + 1));
    std::process::exit((fallas > 0) as i32);
}
