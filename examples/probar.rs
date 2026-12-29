//! Mueve el ratón como lo haría una mano y mide dónde aparece al cruzar. Necesita `mouser --prueba`
//! funcionando, dos monitores de costado y un acomodo ya guardado.
//!
//! `probar` mide 50 cruces. `probar jaula` encierra el cursor en un monitor, como hacen los juegos, y
//! comprueba que Mouser lo respete. `probar menu` abre el menú del icono y `probar desbloqueo` avisa que se
//! desbloqueó la sesión. `probar reabrir` cierra la ventana y la pide enseguida. `probar boton` cruza con el botón apretado, como al arrastrar.

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use nucleo::geometria::{Pantalla, Px};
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
    let archivo =
        std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap()).join("Mouser/mouser.ini");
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
    let ps: Vec<Pantalla> = lugares
        .into_iter()
        .zip(&rs)
        .map(|((id, n), r)| {
            let px = Px { x: r.left, y: r.top, ancho: r.right - r.left, alto: r.bottom - r.top };
            Pantalla { id: id.into(), nombre: "".into(), px, diagonal: n[0], x: n[1], y: n[2] }
        })
        .collect();
    let [izq, der] = &ps[..] else { panic!("hacen falta dos monitores acomodados") };

    if modo == "jaula" {
        let r = RECT { left: 0, top: 0, right: der.px.derecha(), bottom: der.px.abajo() };
        poner(30, 900);
        unsafe { _ = ClipCursor(Some(&r)) };
        (0..30).for_each(|_| mover(-9, 0));
        let quedo = donde();
        unsafe { _ = ClipCursor(None) };
        println!("encerrado: quedó en {quedo:?}");
        std::process::exit(!der.px.contiene(quedo) as i32);
    }
    let boton = |que| unsafe {
        let mi = MOUSEINPUT { dwFlags: que, ..Default::default() };
        SendInput(
            &[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }],
            size_of::<INPUT>() as i32,
        );
    };
    if modo == "boton" {
        poner(der.px.x + 20, der.px.y + 20);
        boton(MOUSEEVENTF_LEFTDOWN);
    }
    let mut fallas = 0;
    let mut peor: f64 = 0.0;
    let n = 24;
    for i in 0..=n {
        for (de, a, dx) in [(der, izq, -3), (izq, der, 3)] {
            let y = de.px.y + (de.px.alto - 1) * i / n;
            let x = if dx < 0 { de.px.x + 20 } else { de.px.derecha() - 21 };
            poner(x, y);
            let mut pasos = 0;
            while de.px.contiene(donde()) && pasos < 40 {
                mover(dx, 0);
                pasos += 1;
            }
            let llego = donde();
            let altura = de.a_mm((x, y)).1;
            let hay = saltar || altura >= a.y - 3.0 && altura <= a.abajo() + 3.0;
            let cruzo = a.px.contiene(llego);
            let bien = if hay {
                let error = (a.a_mm(llego).1 - altura.clamp(a.y, a.abajo())).abs();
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
