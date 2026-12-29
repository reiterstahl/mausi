//! Qué monitores hay enchufados, cuánto miden y dónde los puso Windows.

use crate::sistema;
use nucleo::edid;
use nucleo::geometria::{Pantalla, Px};
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::EDD_GET_DEVICE_INTERFACE_NAME;
use windows::core::{BOOL, PCWSTR, w};

/// Si el monitor no dice cuánto mide.
const DIAGONAL_SUPUESTA: f64 = 24.0;

unsafe extern "system" fn anotar(m: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
    unsafe { (*(lista.0 as *mut Vec<HMONITOR>)).push(m) };
    true.into()
}

fn texto(t: &[u16]) -> String {
    String::from_utf16_lossy(t.split(|&c| c == 0).next().unwrap_or_default())
}

fn ficha(adaptador: &[u16; 32]) -> Option<edid::Ficha> {
    let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    let hay = unsafe {
        EnumDisplayDevicesW(PCWSTR(adaptador.as_ptr()), 0, &mut d, EDD_GET_DEVICE_INTERFACE_NAME)
    };
    if !hay.as_bool() {
        return None;
    }
    // \\?\DISPLAY#AUS27A5#5&1234&0&UID4353#{guid}
    let camino = texto(&d.DeviceID);
    let mut partes = camino.split('#').skip(1);
    let (modelo, conector) = (partes.next()?, partes.next()?);
    let clave = format!(
        "SYSTEM\\CurrentControlSet\\Enum\\DISPLAY\\{modelo}\\{conector}\\Device Parameters"
    );
    sistema::binario(&clave, w!("EDID")).and_then(|d| edid::leer(&d)).or_else(|| {
        let id = modelo.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        Some(edid::Ficha { id, nombre: None, diagonal: None })
    })
}

/// De izquierda a derecha, sin acomodar todavía.
pub fn enumerar() -> Vec<Pantalla> {
    let mut lista: Vec<HMONITOR> = Vec::new();
    unsafe {
        _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut lista as isize));
    }
    let mut ps: Vec<Pantalla> = Vec::new();
    for m in lista {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !unsafe { GetMonitorInfoW(m, (&raw mut info).cast()) }.as_bool() {
            continue;
        }
        let r = info.monitorInfo.rcMonitor;
        let px = Px { x: r.left, y: r.top, ancho: r.right - r.left, alto: r.bottom - r.top };
        if px.ancho <= 0 || px.alto <= 0 {
            continue;
        }
        let f = ficha(&info.szDevice);
        let (id, nombre, diagonal) = match f {
            Some(f) => (f.id, f.nombre, f.diagonal),
            None => ("desconocido".into(), None, None),
        };
        ps.push(Pantalla {
            id,
            nombre: nombre.unwrap_or_else(|| "Monitor".into()),
            px,
            diagonal: diagonal.unwrap_or(DIAGONAL_SUPUESTA),
            x: 0.0,
            y: 0.0,
        });
    }
    ps.sort_by_key(|p| (p.px.x, p.px.y));
    // Dos monitores iguales sin número de serie: se distinguen por el orden.
    for i in 0..ps.len() {
        let id = ps[i].id.clone();
        let iguales = ps[..i].iter().filter(|p| p.id.split('~').next() == Some(&id)).count();
        if iguales > 0 {
            ps[i].id = format!("{id}~{}", iguales + 1);
        }
    }
    ps
}
