//! Mira cada movimiento del ratón antes que Windows y corrige los que cruzan de un monitor a otro.
//!
//! Vive en un hilo propio: Windows espera la respuesta para mover el cursor, así que acá no puede
//! haber nada que lo demore, ni siquiera la ventana de configuración dibujándose.

use nucleo::geometria::{Pantalla, Paso, mover};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex, mpsc};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Default)]
struct Mapa {
    pantallas: Vec<Pantalla>,
    saltar: bool,
    simulados: bool,
}

thread_local! {
    static MAPA: RefCell<Mapa> = RefCell::default();
    static MOVIENDO: Cell<bool> = const { Cell::new(false) };
    /// Cuántas veces llamó Windows al gancho.
    static LLAMADAS: Cell<u32> = const { Cell::new(0) };
}

const CAMBIO: u32 = WM_APP + 1;
/// Cada cuánto se comprueba que el gancho siga vivo, y cada cuánto se insiste si Windows lo rechazó.
const VIGILAR: u32 = 10_000;
const INSISTIR: u32 = 2_000;

/// Si Windows le está mostrando el ratón a Mouser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Enganche {
    /// En pausa, o con un solo monitor.
    Quitado,
    Puesto,
    Rechazado,
}

impl Enganche {
    pub fn leer(n: usize) -> Self {
        match n {
            0 => Self::Quitado,
            1 => Self::Puesto,
            _ => Self::Rechazado,
        }
    }
}

/// Fallas simuladas, para probar que se recupera.
#[derive(Clone, Copy, Default)]
pub struct Prueba {
    /// Atender también los movimientos que genera otro programa.
    pub simulados: bool,
    /// Cuántos enganches dar por rechazados antes de aceptar uno.
    pub rechazos: u32,
    /// Perder el primer enganche sin que nadie avise, como hace Windows con los que tardan.
    pub sordo: bool,
}

/// El gancho puesto, con lo que hace falta para saber si sigue vivo. Es del hilo del gancho.
struct Puesto {
    gancho: Option<HHOOK>,
    estado: Enganche,
    prueba: Prueba,
    /// Dónde estaba el cursor y cuántas llamadas iban en la última comprobación.
    antes: (POINT, u32),
}

impl Puesto {
    fn poner(&mut self) {
        let nuevo = if self.prueba.rechazos > 0 {
            self.prueba.rechazos -= 1;
            None
        } else {
            unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(al_mover), None, 0) }.ok()
        };
        // Primero el nuevo y después se quita el viejo: así no se escapa ningún movimiento.
        self.quitar();
        self.estado = if nuevo.is_some() { Enganche::Puesto } else { Enganche::Rechazado };
        self.gancho = nuevo;
        self.antes = (donde(), LLAMADAS.get());
        if std::mem::take(&mut self.prueba.sordo) {
            self.quitar();
            self.estado = Enganche::Puesto;
        }
    }

    fn quitar(&mut self) {
        if let Some(h) = self.gancho.take() {
            _ = unsafe { UnhookWindowsHookEx(h) };
        }
        self.estado = Enganche::Quitado;
    }

    /// Windows quita sin avisar un gancho que alguna vez tardó. Se nota porque el cursor cambia de lugar
    /// y nadie llamó. También pasa si lo movió un programa; ponerlo de nuevo no molesta.
    fn revisar(&mut self) {
        let ahora = (donde(), LLAMADAS.get());
        if self.estado == Enganche::Rechazado
            || (ahora.0 != self.antes.0 && ahora.1 == self.antes.1)
        {
            self.poner();
        }
        self.antes = ahora;
    }
}

fn donde() -> POINT {
    let mut p = POINT::default();
    _ = unsafe { GetCursorPos(&mut p) };
    p
}

pub struct Gancho {
    hilo: u32,
    pendiente: Arc<Mutex<Option<Mapa>>>,
    simulados: bool,
}

impl Gancho {
    /// Le avisa a `ventana`, con el mensaje `aviso`, cada vez que cambia el estado del enganche.
    pub fn arrancar(ventana: HWND, aviso: u32, prueba: Prueba) -> Self {
        let ventana = ventana.0 as usize;
        let (avisar, esperar) = mpsc::channel();
        let pendiente = Arc::new(Mutex::new(None::<Mapa>));
        let cambios = Arc::clone(&pendiente);
        std::thread::spawn(move || unsafe {
            let mut m = MSG::default();
            // Crea la cola de mensajes antes de que alguien escriba en ella.
            _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
            _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            _ = avisar.send(GetCurrentThreadId());
            let mut puesto = Puesto {
                gancho: None,
                estado: Enganche::Quitado,
                prueba,
                antes: Default::default(),
            };
            let mut contado = None;
            let mut reloj = 0;
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                match m.message {
                    CAMBIO => {
                        // El mensaje solo despierta al hilo. El mapa pertenece a Rust y el gancho
                        // consulta su copia local sin tomar el bloqueo en cada movimiento.
                        let Some(mapa) = cambios.lock().unwrap().take() else { continue };
                        let hace_falta = mapa.pantallas.len() > 1;
                        MAPA.set(mapa);
                        if hace_falta { puesto.poner() } else { puesto.quitar() }
                    }
                    WM_TIMER => puesto.revisar(),
                    _ => continue,
                }
                if contado != Some(puesto.estado) {
                    contado = Some(puesto.estado);
                    if reloj != 0 {
                        _ = KillTimer(None, reloj);
                    }
                    reloj = match puesto.estado {
                        Enganche::Quitado => 0,
                        Enganche::Puesto => SetTimer(None, 0, VIGILAR, None),
                        Enganche::Rechazado => SetTimer(None, 0, INSISTIR, None),
                    };
                    let (ventana, estado) =
                        (HWND(ventana as *mut _), WPARAM(puesto.estado as usize));
                    _ = PostMessageW(Some(ventana), aviso, estado, LPARAM(0));
                }
            }
            puesto.quitar();
        });
        Self { hilo: esperar.recv().unwrap_or(0), pendiente, simulados: prueba.simulados }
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
    LLAMADAS.set(LLAMADAS.get().wrapping_add(1));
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
