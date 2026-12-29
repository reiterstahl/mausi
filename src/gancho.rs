//! Mira cada movimiento del ratón antes que Windows y corrige los que cruzan de un monitor a otro.
//!
//! Vive en un hilo propio: Windows espera la respuesta para mover el cursor, así que acá no puede
//! haber nada que lo demore, ni siquiera la ventana de configuración dibujándose.

use nucleo::geometria::{Pantalla, Paso, mover};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex, mpsc};
use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Default)]
struct Mapa {
    pantallas: Vec<Pantalla>,
    saltar: bool,
    /// Atender también los movimientos que genera otro programa. Solo para las pruebas.
    simulados: bool,
}

thread_local! {
    static MAPA: RefCell<Mapa> = RefCell::default();
    static MOVIENDO: Cell<bool> = const { Cell::new(false) };
}

const CAMBIO: u32 = WM_APP + 1;

pub struct Gancho {
    hilo: u32,
    pendiente: Arc<Mutex<Option<Mapa>>>,
    simulados: bool,
}

impl Gancho {
    pub fn arrancar(simulados: bool) -> Self {
        let (avisar, esperar) = mpsc::channel();
        let pendiente = Arc::new(Mutex::new(None::<Mapa>));
        let cambios = Arc::clone(&pendiente);
        std::thread::spawn(move || unsafe {
            let mut m = MSG::default();
            // Crea la cola de mensajes antes de que alguien escriba en ella.
            _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
            _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            _ = avisar.send(GetCurrentThreadId());
            let mut puesto: Option<HHOOK> = None;
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                if m.message != CAMBIO {
                    continue;
                }
                // El mensaje solo despierta al hilo. El mapa pertenece a Rust y el gancho
                // consulta su copia local sin tomar el bloqueo en cada movimiento.
                let Some(mapa) = cambios.lock().unwrap().take() else { continue };
                // Se pone de nuevo cada vez: Windows quita sin avisar los que alguna vez tardaron.
                if let Some(h) = puesto.take() {
                    _ = UnhookWindowsHookEx(h);
                }
                if mapa.pantallas.len() > 1 {
                    puesto = SetWindowsHookExW(WH_MOUSE_LL, Some(al_mover), None, 0).ok();
                }
                MAPA.set(mapa);
            }
            if let Some(h) = puesto {
                _ = UnhookWindowsHookEx(h);
            }
        });
        Self { hilo: esperar.recv().unwrap_or(0), pendiente, simulados }
    }

    /// Cambia el acomodo. Sin pantallas, o con una sola, deja de mirar el ratón.
    pub fn usar(&self, pantallas: Vec<Pantalla>, saltar: bool) {
        let mapa = Mapa { pantallas, saltar, simulados: self.simulados };
        let mut pendiente = self.pendiente.lock().unwrap();
        // Si ya hay un aviso en la cola, alcanza con reemplazar el acomodo pendiente.
        if pendiente.replace(mapa).is_none()
            && unsafe { PostThreadMessageW(self.hilo, CAMBIO, WPARAM(0), LPARAM(0)) }.is_err()
        {
            *pendiente = None;
        }
    }
}

unsafe extern "system" fn al_mover(codigo: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if codigo == HC_ACTION as i32
            && w.0 as u32 == WM_MOUSEMOVE
            && corregir(&*(l.0 as *const MSLLHOOKSTRUCT))
        {
            return LRESULT(1);
        }
        CallNextHookEx(None, codigo, w, l)
    }
}

/// Devuelve `true` si el movimiento ya quedó hecho y Windows no tiene que hacer nada más.
fn corregir(e: &MSLLHOOKSTRUCT) -> bool {
    // El dedo y el lápiz tocan un punto exacto: ahí no hay nada que corregir.
    const DEDO_O_LAPIZ: usize = 0xFF51_5700;
    if MOVIENDO.get() || e.dwExtraInfo & 0xFFFF_FF00 == DEDO_O_LAPIZ {
        return false;
    }
    // Un programa que mueve el cursor (escritorio remoto, automatización) sabe adónde lo lleva.
    if e.flags & LLMHF_INJECTED != 0 && !MAPA.with_borrow(|m| m.simulados) {
        return false;
    }
    let mut antes = POINT::default();
    if unsafe { GetCursorPos(&mut antes) }.is_err() {
        return false;
    }
    let paso =
        MAPA.with_borrow(|m| mover(&m.pantallas, (antes.x, antes.y), (e.pt.x, e.pt.y), m.saltar));
    let Paso::A(x, y) = paso else { return false };
    if !esta_suelto(x, y) {
        return false;
    }
    MOVIENDO.set(true);
    // Entre monitores con distinta escala, Windows a veces lo deja corrido la primera vez.
    let movido = unsafe { SetCursorPos(x, y) }.is_ok();
    if movido {
        let mut quedo = POINT::default();
        if unsafe { GetCursorPos(&mut quedo) }.is_ok() && (quedo.x, quedo.y) != (x, y) {
            _ = unsafe { SetCursorPos(x, y) };
        }
    }
    MOVIENDO.set(false);
    movido
}

/// Los juegos encierran el cursor en su ventana o lo esconden. En los dos casos, no se toca.
fn esta_suelto(x: i32, y: i32) -> bool {
    let mut jaula = RECT::default();
    let mut cursor = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    unsafe {
        GetClipCursor(&mut jaula).is_ok()
            && x >= jaula.left
            && x < jaula.right
            && y >= jaula.top
            && y < jaula.bottom
            && GetCursorInfo(&mut cursor).is_ok()
            && cursor.flags == CURSOR_SHOWING
    }
}
