//! La ventana de configuración, la línea guía y el icono junto al reloj.

use crate::gancho::{Enganche, Gancho, Prueba};
use crate::pintura::{FONDO, Pintor};
use crate::vistas::{self, ALTO, ANCHO, Escala, Estado, Zona};
use crate::{monitores, paquete, sistema};
use nucleo::config::Config;
use nucleo::geometria::{self, DIAGONAL_MAXIMA, DIAGONAL_MINIMA, Pantalla};
use nucleo::idioma::{Idioma, Textos};
use nucleo::marca::{self, Pose};
use std::cell::RefCell;
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::WTSRegisterSessionNotification;
use windows::Win32::System::Threading::{CreateMutexW, TerminateProcess};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, Result, w};

const CLASE: PCWSTR = w!("MausiVentana");
const CLASE_GUIA: PCWSTR = w!("MausiGuia");
const ESTILO: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0);
const BANDEJA: u32 = WM_APP + 1;
const MOSTRAR: u32 = WM_APP + 2;
/// Cambió el estado del enganche.
const ENGANCHE: u32 = WM_APP + 3;
/// El Mausi nuevo ya está trabajando; `wparam` es su ventana.
const RELEVADO: u32 = WM_APP + 4;
const WM_MOUSELEAVE: u32 = 0x02A3;
const SIN_AVISO: usize = 1;
const REVISAR: usize = 2;
const ANIMAR: usize = 3;
const SIN_RELEVO: usize = 4;
const ATAJO: i32 = 1;
const M_ABRIR: usize = 1;
const M_PAUSA: usize = 2;
const M_ARRANQUE: usize = 3;
const M_SALIR: usize = 4;
const M_IDIOMA: usize = 10;

/// En el orden del menú. El primero es el de Windows.
const IDIOMAS: [Option<Idioma>; 3] = [None, Some(Idioma::Espanol), Some(Idioma::Ingles)];

struct Guia {
    ventanas: Vec<(HWND, Option<Pintor>)>,
    /// El acomodo de antes, por si se cancela.
    copia: Vec<Pantalla>,
    /// Por dónde pasan las líneas, en milímetros.
    punto: (f64, f64),
}

struct Arrastre {
    /// Del cursor a la esquina del monitor, en milímetros.
    dx: f64,
    dy: f64,
    escala: Escala,
    movido: bool,
}

enum Entrada {
    Quieta,
    /// Todavía no se vio nada: preparar el primer cuadro puede tardar más que la animación entera.
    Pendiente,
    Desde(Instant),
}

struct App {
    hwnd: HWND,
    gancho: Gancho,
    config: Config,
    pantallas: Vec<Pantalla>,
    elegida: usize,
    pintor: Option<Pintor>,
    encima: Option<Zona>,
    arrastre: Option<Arrastre>,
    /// Lo escrito en la diagonal, y si lo próximo que se escriba lo reemplaza.
    escrito: Option<(String, bool)>,
    aviso: Option<String>,
    arranque: bool,
    guia: Option<Guia>,
    /// El logo entra en movimiento al abrir la ventana.
    entrada: Entrada,
    prueba: Prueba,
    enganche: Enganche,
    /// Lo último que se cambió no llegó al disco: vive solo en este proceso.
    sin_guardar: bool,
    /// Si Windows aceptó el atajo del teclado.
    atajo: bool,
    /// El Mausi al que este viene a relevar, hasta avisarle.
    vengo_de: Option<HWND>,
    /// El proceso que va a relevar a este, y si mientras tanto pidieron abrir la ventana.
    me_releva: Option<(HANDLE, bool)>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Windows puede mandar un mensaje mientras se atiende otro. Lo que haga eso (mostrar, crear, cerrar
/// ventanas, abrir el menú) va siempre afuera de esta función.
fn con<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f))
}

impl App {
    fn textos(&self) -> &'static Textos {
        self.config.idioma.unwrap_or_else(sistema::idioma_de_windows).textos()
    }

    fn estado(&self) -> Estado<'_> {
        Estado {
            pantallas: &self.pantallas,
            elegida: self.elegida,
            escala: self
                .arrastre
                .as_ref()
                .map_or_else(|| Escala::para(&self.pantallas), |a| a.escala),
            encima: self.encima,
            pausado: self.config.pausado,
            rechazado: self.enganche == Enganche::Rechazado,
            saltar: self.config.saltar,
            arranque: self.arranque,
            escrito: self.escrito.as_ref().map(|(t, _)| t.as_str()),
            aviso: self.aviso.as_deref(),
            textos: self.textos(),
            logo: match self.entrada {
                Entrada::Quieta => Pose::QUIETO,
                Entrada::Pendiente => marca::pose(0.0),
                Entrada::Desde(t) => marca::pose(t.elapsed().as_secs_f32() * 1000.0),
            },
        }
    }

    fn repintar(&self) {
        unsafe { _ = InvalidateRect(Some(self.hwnd), None, false) };
        self.repintar_guia();
    }

    fn repintar_guia(&self) {
        unsafe {
            for (h, _) in self.guia.iter().flat_map(|g| &g.ventanas) {
                _ = InvalidateRect(Some(*h), None, false);
            }
        }
    }

    fn avisar(&mut self, t: impl Into<String>) {
        self.aviso = Some(t.into());
        unsafe { SetTimer(Some(self.hwnd), SIN_AVISO, 2500, None) };
        self.repintar();
    }

    /// Pone a trabajar el acomodo actual.
    fn aplicar(&self) {
        let ps = if self.config.pausado { Vec::new() } else { self.pantallas.clone() };
        self.gancho.usar(ps, self.config.saltar);
    }

    fn guardar(&mut self, bien: &str) {
        self.config.recordar(&self.pantallas);
        self.aplicar();
        let r = sistema::guardar_config(&self.config);
        self.sin_guardar = r.is_err();
        match r {
            Ok(()) => self.avisar(bien),
            Err(e) => self.avisar(format!("{} {e}", self.textos().sin_guardar)),
        }
    }

    /// Vuelve a mirar qué monitores hay.
    fn revisar(&mut self) {
        self.pantallas = monitores::enumerar();
        self.config.aplicar(&mut self.pantallas);
        self.elegida = self.elegida.min(self.pantallas.len().saturating_sub(1));
        (self.arrastre, self.escrito, self.encima) = (None, None, None);
        self.aplicar();
        self.repintar();
    }

    fn pausar(&mut self, si: bool) {
        self.config.pausado = si;
        self.guardar(if si { self.textos().quedo_en_pausa } else { self.textos().quedo_activo });
        self.icono(NIM_MODIFY);
    }

    fn cambiar_arranque(&mut self) {
        let si = !self.arranque;
        let r = sistema::iniciar_con_windows(si);
        self.arranque = sistema::inicia_con_windows();
        match r {
            Ok(false) => self.avisar(self.textos().arranque_apagado),
            Ok(true) if si => self.avisar(self.textos().arrancara),
            Ok(true) => self.avisar(self.textos().no_arrancara),
            Err(e) => {
                self.avisar(format!("{} {}", self.textos().sin_cambiar_arranque, e.message()))
            }
        }
    }

    fn correr(&mut self, dx: f64, dy: f64) {
        if self.pantallas.len() < 2 {
            return;
        }
        let i = self.elegida;
        self.pantallas[i].x += dx;
        self.pantallas[i].y += dy;
        geometria::asentar(&mut self.pantallas, i);
        self.guardar(self.textos().guardado);
    }

    fn diagonal(&mut self, pulgadas: f64) {
        let Some(p) = self.pantallas.get(self.elegida) else { return };
        if pulgadas != p.diagonal {
            geometria::cambiar_diagonal(&mut self.pantallas, self.elegida, pulgadas);
            self.guardar(self.textos().guardado);
        }
    }

    /// Termina de escribir la diagonal.
    fn confirmar_escrito(&mut self) {
        let Some((t, _)) = self.escrito.take() else { return };
        match t.replace(',', ".").parse::<f64>() {
            Ok(n) if (DIAGONAL_MINIMA..=DIAGONAL_MAXIMA).contains(&n) => self.diagonal(n),
            _ => self.avisar(self.textos().diagonal_imposible),
        }
        self.repintar();
    }

    fn escribir(&mut self, c: char) {
        // Enter, Tab y Esc también llegan como letras.
        if !matches!(c, '\u{8}' | '0'..='9' | ',' | '.') {
            return;
        }
        let t = self.textos();
        let Some(actual) = self.pantallas.get(self.elegida).map(|p| t.numero(p.diagonal)) else {
            return;
        };
        let (texto, reemplaza) = self.escrito.get_or_insert((actual, true));
        match c {
            '\u{8}' if *reemplaza => texto.clear(),
            '\u{8}' => _ = texto.pop(),
            _ => {
                if *reemplaza {
                    texto.clear();
                }
                t.agregar(texto, c);
            }
        }
        *reemplaza = false;
        self.repintar();
    }

    fn poner_atajo(&mut self) {
        let teclas = MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
        self.atajo =
            unsafe { RegisterHotKey(Some(self.hwnd), ATAJO, teclas, u32::from(b'M')) }.is_ok();
    }

    fn quitar_atajo(&mut self) {
        if std::mem::take(&mut self.atajo) {
            _ = unsafe { UnregisterHotKey(Some(self.hwnd), ATAJO) };
        }
    }

    /// Una notificación junto al reloj, para lo que se hace sin la ventana a la vista.
    fn notificar(&self, t: &str) {
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_INFO,
            dwInfoFlags: NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME,
            ..Default::default()
        };
        copiar(&mut d.szInfoTitle, "Mausi");
        copiar(&mut d.szInfo, t);
        _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
    }

    fn icono(&self, que: NOTIFY_ICON_MESSAGE) {
        let t = self.textos();
        let (dibujo, t) = match (self.config.pausado, self.enganche) {
            (true, _) => (2, t.icono_pausa),
            (_, Enganche::Rechazado) => (2, t.icono_sin_enganche),
            _ => (1, t.icono_activo),
        };
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: BANDEJA,
            hIcon: cargar_icono(dibujo, SM_CXSMICON),
            ..Default::default()
        };
        copiar(&mut d.szTip, t);
        unsafe {
            _ = Shell_NotifyIconW(que, &d);
            _ = DestroyIcon(d.hIcon);
        }
    }
}

/// Copia un texto en un campo de Windows, que ya viene en cero, y deja el cero del final.
fn copiar(campo: &mut [u16], t: &str) {
    let entran = campo.len() - 1;
    for (a, b) in campo[..entran].iter_mut().zip(t.encode_utf16()) {
        *a = b;
    }
}

fn cargar_icono(cual: usize, medida: SYSTEM_METRICS_INDEX) -> HICON {
    unsafe {
        let lado = GetSystemMetrics(medida);
        let modulo = GetModuleHandleW(None).ok().map(Into::into);
        let nombre = PCWSTR(cual as *const u16);
        let r = LoadImageW(modulo, nombre, IMAGE_ICON, lado, lado, LR_DEFAULTCOLOR);
        r.map(|h| HICON(h.0)).unwrap_or_default()
    }
}

pub fn ejecutar(segundo_plano: bool, relevo: Option<usize>, prueba: Prueba) {
    unsafe {
        // Uno solo a la vez: el segundo le pide al primero que muestre la ventana. Un relevo convive
        // un momento con el que lo abrió.
        let _unico = CreateMutexW(None, false, w!("Local\\MausiUnico"));
        if GetLastError() == ERROR_ALREADY_EXISTS && relevo.is_none() {
            if let Ok(h) = FindWindowW(CLASE, None)
                && !segundo_plano
            {
                let mut proceso = 0;
                if GetWindowThreadProcessId(h, Some(&mut proceso)) != 0 {
                    _ = AllowSetForegroundWindow(proceso);
                }
                _ = PostMessageW(Some(h), MOSTRAR, WPARAM(0), LPARAM(0));
            }
            return;
        }
        // Mausi se llamó Mouser. Con esto, cualquier Mouser que se abra después cree que ya hay otro y se va: con
        // los dos, la pausa de uno no frenaría al otro.
        let _tampoco_mouser = CreateMutexW(None, false, w!("Local\\MouserUnico"));
        sistema::mudarse();
        if let Err(e) = arrancar(segundo_plano, relevo, prueba) {
            let t = HSTRING::from(format!(
                "{} {}",
                sistema::idioma_de_windows().textos().sin_arrancar,
                e.message()
            ));
            MessageBoxW(None, &t, w!("Mausi"), MB_ICONERROR);
            return;
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

unsafe fn arrancar(segundo_plano: bool, relevo: Option<usize>, prueba: Prueba) -> Result<()> {
    unsafe {
        let modulo: HINSTANCE = GetModuleHandleW(None)?.into();
        let mut clase = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(atender),
            hInstance: modulo,
            hIcon: cargar_icono(1, SM_CXICON),
            hIconSm: cargar_icono(1, SM_CXSMICON),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASE,
            ..Default::default()
        };
        RegisterClassExW(&clase);
        clase.lpfnWndProc = Some(atender_guia);
        clase.lpszClassName = CLASE_GUIA;
        RegisterClassExW(&clase);
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASE,
            w!("Mausi"),
            ESTILO,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            400,
            300,
            None,
            None,
            Some(modulo),
            None,
        )?;
        sistema::barra_oscura(hwnd);
        // Sin esto, el Explorador al reiniciarse no podría avisarle a un Mausi abierto como administrador.
        _ = ChangeWindowMessageFilterEx(hwnd, bandeja_nueva(), MSGFLT_ALLOW, None);
        _ = WTSRegisterSessionNotification(hwnd, 0);

        // En un paquete, preguntarlo ocupa memoria. Se averigua recién al mostrarlo.
        let arranque = !paquete::es() && sistema::inicia_con_windows();
        if arranque {
            // Por si movieron el programa de carpeta.
            _ = sistema::iniciar_con_windows(true);
        }
        let mut app = App {
            hwnd,
            gancho: Gancho::arrancar(hwnd, ENGANCHE, prueba),
            config: sistema::leer_config(),
            pantallas: Vec::new(),
            elegida: 0,
            pintor: None,
            encima: None,
            arrastre: None,
            escrito: None,
            aviso: None,
            arranque,
            guia: None,
            entrada: Entrada::Quieta,
            prueba,
            enganche: Enganche::Quitado,
            sin_guardar: false,
            atajo: false,
            vengo_de: relevo.map(|h| HWND(h as *mut _)),
            me_releva: None,
        };
        app.revisar();
        // Un relevo recién aparece cuando ya está trabajando.
        if relevo.is_none() {
            app.icono(NIM_ADD);
            app.poner_atajo();
        }
        APP.set(Some(app));
        if !segundo_plano {
            mostrar(hwnd);
        }
        Ok(())
    }
}

/// Mensaje que manda el Explorador cuando vuelve a crear la barra de tareas.
fn bandeja_nueva() -> u32 {
    thread_local!(static M: u32 = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
    M.with(|m| *m)
}

unsafe fn mostrar(hwnd: HWND) {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            // En el monitor donde está el cursor, centrada y a su escala.
            let mut donde = POINT::default();
            _ = GetCursorPos(&mut donde);
            let mut info =
                MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            _ = GetMonitorInfoW(MonitorFromPoint(donde, MONITOR_DEFAULTTOPRIMARY), &mut info);
            let r = info.rcWork;
            let quieta = SWP_NOZORDER | SWP_NOACTIVATE;
            _ = SetWindowPos(hwnd, None, r.left, r.top, 0, 0, quieta | SWP_NOSIZE);
            let (ancho, alto) = medida(GetDpiForWindow(hwnd));
            let x = r.left + ((r.right - r.left - ancho) / 2).max(0);
            let y = r.top + ((r.bottom - r.top - alto) / 2).max(0);
            _ = SetWindowPos(hwnd, None, x, y, ancho, alto, quieta);
            let animar = con_animaciones();
            con(|a| {
                a.arranque = sistema::inicia_con_windows();
                a.entrada = if animar { Entrada::Pendiente } else { Entrada::Quieta };
                // Antes de mostrarla: así no se la ve negra mientras se prepara la gráfica.
                a.pintor = Pintor::nuevo(hwnd, GetDpiForWindow(hwnd) as f32).ok();
            });
            if animar {
                SetTimer(Some(hwnd), ANIMAR, 10, None);
            }
        }
        _ = ShowWindow(hwnd, if IsIconic(hwnd).as_bool() { SW_RESTORE } else { SW_SHOW });
        _ = SetForegroundWindow(hwnd);
    }
}

/// Si Windows tiene encendidos los efectos de animación.
fn con_animaciones() -> bool {
    let mut si = BOOL::from(true);
    let (cual, destino) = (SPI_GETCLIENTAREAANIMATION, Some((&raw mut si).cast()));
    unsafe { _ = SystemParametersInfoW(cual, 0, destino, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    si.as_bool()
}

/// Tamaño de la ventana, con sus bordes, para que adentro entre todo.
fn medida(dpi: u32) -> (i32, i32) {
    let k = dpi as f32 / 96.0;
    let mut r = RECT {
        left: 0,
        top: 0,
        right: (ANCHO * k).round() as i32,
        bottom: (ALTO * k).round() as i32,
    };
    unsafe { _ = AdjustWindowRectExForDpi(&mut r, ESTILO, false, WINDOW_EX_STYLE(0), dpi) };
    (r.right - r.left, r.bottom - r.top)
}

fn punto(l: LPARAM) -> (i32, i32) {
    (l.0 as i16 as i32, (l.0 >> 16) as i16 as i32)
}

fn apretada(t: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(t.0 as i32) < 0 }
}

unsafe extern "system" fn atender(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let hecho = LRESULT(0);
        let en_unidades = |l: LPARAM| {
            let (x, y) = punto(l);
            let k = 96.0 / GetDpiForWindow(hwnd) as f32;
            (x as f32 * k, y as f32 * k)
        };
        match m {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut ps);
                con(|a| {
                    if a.pintor.is_none() {
                        a.pintor = Pintor::nuevo(hwnd, GetDpiForWindow(hwnd) as f32).ok();
                    }
                    let e = a.estado();
                    let r = a.pintor.as_ref().map(|p| p.cuadro(FONDO, |p| vistas::ventana(p, &e)));
                    match r {
                        Some(Err(_)) => {
                            a.pintor = None;
                            a.repintar();
                        }
                        Some(Ok(())) if matches!(a.entrada, Entrada::Pendiente) => {
                            a.entrada = Entrada::Desde(Instant::now());
                        }
                        _ => {}
                    }
                });
                _ = EndPaint(hwnd, &ps);
                return hecho;
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_SIZE => {
                let (ancho, alto) = punto(l);
                con(|a| {
                    if a.pintor.as_ref().is_some_and(|p| p.medir(ancho, alto).is_err()) {
                        a.pintor = None;
                    }
                });
                _ = InvalidateRect(Some(hwnd), None, false);
            }
            WM_DPICHANGED => {
                let r = &*(l.0 as *const RECT);
                let (ancho, alto) = medida(w.0 as u32 & 0xFFFF);
                let quieta = SWP_NOZORDER | SWP_NOACTIVATE;
                _ = SetWindowPos(hwnd, None, r.left, r.top, ancho, alto, quieta);
                con(|a| a.pintor = None);
                _ = InvalidateRect(Some(hwnd), None, false);
                return hecho;
            }
            WM_MOUSEMOVE => {
                let (x, y) = en_unidades(l);
                con(|a| al_pasar(a, x, y));
                let mut t = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                _ = TrackMouseEvent(&mut t);
                return hecho;
            }
            WM_MOUSELEAVE => {
                con(|a| {
                    a.encima = None;
                    a.repintar();
                });
                return hecho;
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                let (x, y) = en_unidades(l);
                let zona = con(|a| al_apretar(a, x, y)).flatten();
                match zona {
                    Some(Zona::Pantalla(_)) => _ = SetCapture(hwnd),
                    Some(Zona::Guia) => abrir_guia(),
                    _ => {}
                }
                return hecho;
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                if con(soltar) == Some(true) && m == WM_LBUTTONUP {
                    _ = ReleaseCapture();
                }
                return hecho;
            }
            WM_SETCURSOR if l.0 as u32 & 0xFFFF == HTCLIENT => {
                let cual = match con(|a| (a.arrastre.is_some(), a.encima)) {
                    Some((true, _)) | Some((_, Some(Zona::Pantalla(_)))) => IDC_SIZEALL,
                    Some((_, Some(Zona::Diagonal))) => IDC_IBEAM,
                    Some((_, Some(_))) => IDC_HAND,
                    _ => IDC_ARROW,
                };
                SetCursor(LoadCursorW(None, cual).ok());
                return LRESULT(1);
            }
            WM_CHAR => {
                con(|a| a.escribir(char::from_u32(w.0 as u32).unwrap_or('\0')));
                return hecho;
            }
            WM_KEYDOWN => {
                let tecla = VIRTUAL_KEY(w.0 as u16);
                let paso = if apretada(VK_SHIFT) { 10.0 } else { 1.0 };
                let cerrar = con(|a| match tecla {
                    VK_LEFT => a.correr(-paso, 0.0),
                    VK_RIGHT => a.correr(paso, 0.0),
                    VK_UP => a.correr(0.0, -paso),
                    VK_DOWN => a.correr(0.0, paso),
                    VK_RETURN => a.confirmar_escrito(),
                    VK_TAB if !a.pantallas.is_empty() => {
                        a.confirmar_escrito();
                        a.elegida = (a.elegida + 1) % a.pantallas.len();
                        a.repintar();
                    }
                    _ => {}
                });
                if tecla == VK_ESCAPE && cerrar.is_some() {
                    let escribia = con(|a| {
                        a.repintar();
                        a.escrito.take().is_some()
                    });
                    if escribia == Some(false) {
                        _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
                return hecho;
            }
            WM_ACTIVATE if w.0 & 0xFFFF == 0 => _ = con(App::confirmar_escrito),
            WM_CLOSE => {
                con(App::confirmar_escrito);
                let abierta = IsWindowVisible(hwnd).as_bool();
                _ = ShowWindow(hwnd, SW_HIDE);
                con(|a| {
                    (a.pintor, a.encima, a.aviso, a.entrada) = (None, None, None, Entrada::Quieta)
                });
                // El controlador de la tarjeta gráfica queda en memoria hasta que termina el proceso
                // (unos 60 MB). Por eso lo releva uno nuevo, que no lo cargó. Este sigue corrigiendo el
                // cursor hasta que el otro avise que ya lo hace.
                if abierta {
                    con(|a| {
                        let puede = a.guia.is_none()
                            && !a.sin_guardar
                            && a.enganche != Enganche::Rechazado
                            && a.me_releva.is_none();
                        if puede && let Some(p) = sistema::relevar(hwnd, a.prueba.simulados) {
                            a.me_releva = Some((p, false));
                            a.quitar_atajo();
                            SetTimer(Some(hwnd), SIN_RELEVO, 5000, None);
                        }
                    });
                }
                return hecho;
            }
            WM_TIMER if w.0 == ANIMAR => {
                let sigue = con(|a| {
                    let fin = marca::DURACION / 1000.0;
                    if matches!(a.entrada, Entrada::Desde(t) if t.elapsed().as_secs_f32() >= fin) {
                        a.entrada = Entrada::Quieta;
                    }
                    a.repintar();
                    !matches!(a.entrada, Entrada::Quieta)
                });
                if sigue != Some(true) {
                    _ = KillTimer(Some(hwnd), ANIMAR);
                }
                return hecho;
            }
            WM_TIMER if w.0 == REVISAR => {
                _ = KillTimer(Some(hwnd), REVISAR);
                // También puede haber una guía abierta al desbloquear o al volver de suspensión.
                // Sus ventanas pertenecen al acomodo anterior.
                cerrar_guia(false);
                con(App::revisar);
                return hecho;
            }
            RELEVADO => {
                let Some(Some((proceso, abrir))) = con(|a| a.me_releva.take()) else {
                    return hecho;
                };
                _ = CloseHandle(proceso);
                if abrir {
                    let nueva = HWND(w.0 as *mut _);
                    let mut suyo = 0;
                    if GetWindowThreadProcessId(nueva, Some(&mut suyo)) != 0 {
                        _ = AllowSetForegroundWindow(suyo);
                    }
                    _ = PostMessageW(Some(nueva), MOSTRAR, WPARAM(0), LPARAM(0));
                }
                _ = DestroyWindow(hwnd);
                return hecho;
            }
            // El nuevo no arrancó, o Windows no le dejó ver el ratón: sigue este.
            WM_TIMER if w.0 == SIN_RELEVO => {
                _ = KillTimer(Some(hwnd), SIN_RELEVO);
                if let Some(Some((proceso, abrir))) = con(|a| a.me_releva.take()) {
                    _ = TerminateProcess(proceso, 1);
                    _ = CloseHandle(proceso);
                    con(App::poner_atajo);
                    if abrir {
                        mostrar(hwnd);
                    }
                }
                return hecho;
            }
            ENGANCHE => {
                let sobra = con(|a| {
                    a.enganche = Enganche::leer(w.0);
                    if let Some(viejo) = a.vengo_de {
                        if a.enganche == Enganche::Rechazado {
                            return true;
                        }
                        a.vengo_de = None;
                        _ = PostMessageW(Some(viejo), RELEVADO, WPARAM(hwnd.0 as usize), LPARAM(0));
                        a.icono(NIM_ADD);
                        a.poner_atajo();
                    } else {
                        a.icono(NIM_MODIFY);
                    }
                    a.repintar();
                    false
                });
                if sobra == Some(true) {
                    _ = DestroyWindow(hwnd);
                }
                return hecho;
            }
            WM_HOTKEY => {
                cerrar_guia(false);
                let a_la_vista = IsWindowVisible(hwnd).as_bool();
                con(|a| {
                    a.pausar(!a.config.pausado);
                    if !a_la_vista && let Some(t) = &a.aviso {
                        a.notificar(t);
                    }
                });
                return hecho;
            }
            WM_TIMER if w.0 == SIN_AVISO => {
                _ = KillTimer(Some(hwnd), w.0);
                con(|a| {
                    a.aviso = None;
                    a.repintar();
                });
                return hecho;
            }
            // Al enchufar o girar un monitor llegan varios seguidos: se espera a que termine.
            WM_DISPLAYCHANGE => {
                cerrar_guia(false);
                SetTimer(Some(hwnd), REVISAR, 600, None);
            }
            WM_POWERBROADCAST if w.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
                SetTimer(Some(hwnd), REVISAR, 1500, None);
            }
            WM_WTSSESSION_CHANGE
                if matches!(w.0 as u32, WTS_SESSION_UNLOCK | WTS_CONSOLE_CONNECT) =>
            {
                SetTimer(Some(hwnd), REVISAR, 600, None);
            }
            // Con el relevo en camino, abrir la ventana le toca al nuevo.
            MOSTRAR | BANDEJA if con(|a| a.me_releva.is_some()) == Some(true) => {
                if m == MOSTRAR || l.0 as u32 == WM_LBUTTONUP {
                    con(|a| a.me_releva = a.me_releva.map(|(p, _)| (p, true)));
                }
                return hecho;
            }
            MOSTRAR => {
                mostrar(hwnd);
                return hecho;
            }
            BANDEJA => {
                match l.0 as u32 {
                    WM_LBUTTONUP => mostrar(hwnd),
                    WM_RBUTTONUP => menu(hwnd),
                    _ => {}
                }
                return hecho;
            }
            WM_DESTROY => {
                con(|a| a.icono(NIM_DELETE));
                PostQuitMessage(0);
                return hecho;
            }
            _ if m == bandeja_nueva() => {
                con(|a| a.vengo_de.is_none().then(|| a.icono(NIM_ADD)));
            }
            _ => {}
        }
        DefWindowProcW(hwnd, m, w, l)
    }
}

unsafe fn menu(hwnd: HWND) {
    unsafe {
        let Some((pausado, arranque, idioma, t, atajo)) = con(|a| {
            a.arranque = sistema::inicia_con_windows();
            (a.config.pausado, a.arranque, a.config.idioma, a.textos(), a.atajo)
        }) else {
            return;
        };
        let Ok(menu) = CreatePopupMenu() else { return };
        let marca = |si: bool| if si { MF_CHECKED } else { MF_UNCHECKED };
        let renglon = |m: HMENU, id: usize, texto: &str, si: bool| {
            _ = AppendMenuW(m, MF_STRING | marca(si), id, &HSTRING::from(texto));
        };
        renglon(menu, M_ABRIR, t.acomodar, false);
        let tecla = if atajo { format!("\t{}", t.atajo) } else { String::new() };
        renglon(menu, M_PAUSA, &format!("{}{tecla}", t.en_pausa), pausado);
        renglon(menu, M_ARRANQUE, t.arranque, arranque);
        if let Ok(idiomas) = CreatePopupMenu() {
            // Cada idioma con su propio nombre: así lo encuentra quien no entiende el actual.
            let nombres = [t.idioma_automatico, "Español", "English"];
            for (i, nombre) in nombres.into_iter().enumerate() {
                renglon(idiomas, M_IDIOMA + i, nombre, IDIOMAS[i] == idioma);
            }
            _ = AppendMenuW(menu, MF_POPUP, idiomas.0 as usize, &HSTRING::from(t.idioma));
        }
        _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let version = HSTRING::from(concat!("Mausi ", env!("CARGO_PKG_VERSION")));
        _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, &version);
        renglon(menu, M_SALIR, t.salir, false);
        _ = SetMenuDefaultItem(menu, M_ABRIR as u32, 0);
        let mut p = POINT::default();
        _ = GetCursorPos(&mut p);
        // Sin ponerla al frente, el menú no se cierra al hacer clic en otro lado.
        _ = SetForegroundWindow(hwnd);
        let elegido =
            TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, hwnd, None);
        _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        _ = DestroyMenu(menu);
        match elegido.0 as usize {
            M_ABRIR => mostrar(hwnd),
            M_PAUSA => {
                cerrar_guia(false);
                con(|a| a.pausar(!pausado));
            }
            M_ARRANQUE => _ = con(App::cambiar_arranque),
            i @ M_IDIOMA.. if i - M_IDIOMA < IDIOMAS.len() => {
                con(|a| {
                    a.config.idioma = IDIOMAS[i - M_IDIOMA];
                    a.escrito = None;
                    a.guardar(a.textos().guardado);
                    a.icono(NIM_MODIFY);
                });
            }
            M_SALIR => {
                cerrar_guia(false);
                _ = DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

fn al_pasar(a: &mut App, x: f32, y: f32) {
    if let Some(ar) = &mut a.arrastre {
        let (mx, my) = ar.escala.a_mm(x, y);
        let (nx, ny) = (mx + ar.dx, my + ar.dy);
        let i = a.elegida;
        // Un clic con la mano temblorosa no mueve nada.
        let lejos = f64::hypot(nx - a.pantallas[i].x, ny - a.pantallas[i].y);
        if !ar.movido && lejos < ar.escala.mm(4.0) {
            return;
        }
        ar.movido = true;
        (a.pantallas[i].x, a.pantallas[i].y) = (nx, ny);
        geometria::imantar(&mut a.pantallas, i, ar.escala.mm(7.0));
        a.repintar();
        return;
    }
    let encima = vistas::zona(&a.estado(), x, y);
    if encima != a.encima {
        a.encima = encima;
        a.repintar();
    }
}

fn al_apretar(a: &mut App, x: f32, y: f32) -> Option<Zona> {
    let zona = vistas::zona(&a.estado(), x, y);
    if zona != Some(Zona::Diagonal) {
        a.confirmar_escrito();
    }
    let diagonal = a.pantallas.get(a.elegida).map_or(0.0, |p| p.diagonal);
    match zona? {
        Zona::Activo if a.config.pausado => a.pausar(false),
        Zona::Pausa if !a.config.pausado => a.pausar(true),
        Zona::Activo | Zona::Pausa => {}
        Zona::Menos => a.diagonal(((diagonal - 0.1) * 10.0).round() / 10.0),
        Zona::Mas => a.diagonal(((diagonal + 0.1) * 10.0).round() / 10.0),
        Zona::Diagonal => {
            let actual = a.textos().numero(diagonal);
            a.escrito.get_or_insert((actual, true));
        }
        Zona::Correr(dx, dy) => a.correr(dx as f64, dy as f64),
        Zona::Arranque => a.cambiar_arranque(),
        Zona::Saltar => {
            a.config.saltar = !a.config.saltar;
            a.guardar(a.textos().guardado);
        }
        Zona::Pantalla(i) => {
            a.elegida = i;
            let escala = Escala::para(&a.pantallas);
            let (mx, my) = escala.a_mm(x, y);
            let p = &a.pantallas[i];
            a.arrastre = Some(Arrastre { dx: p.x - mx, dy: p.y - my, escala, movido: false });
        }
        Zona::Guia if a.pantallas.len() < 2 => {
            a.avisar(a.textos().falta_monitor);
            return None;
        }
        Zona::Guia => {}
    }
    a.repintar();
    zona
}

/// Devuelve si se estaba arrastrando.
fn soltar(a: &mut App) -> bool {
    let Some(ar) = a.arrastre.take() else { return false };
    if ar.movido {
        geometria::asentar(&mut a.pantallas, a.elegida);
        a.guardar(a.textos().guardado);
    }
    a.repintar();
    true
}

unsafe fn abrir_guia() {
    unsafe {
        let Some((ps, t)) = con(|a| (a.pantallas.clone(), a.textos())) else { return };
        let titulo = HSTRING::from(t.guia_titulo);
        let modulo = GetModuleHandleW(None).ok().map(Into::into);
        let mut ventanas = Vec::new();
        for p in &ps {
            let r = p.px;
            let h = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                CLASE_GUIA,
                &titulo,
                WS_POPUP,
                r.x,
                r.y,
                r.ancho,
                r.alto,
                None,
                None,
                modulo,
                None,
            );
            let Ok(h) = h else {
                for (h, _) in ventanas {
                    _ = DestroyWindow(h);
                }
                con(|a| a.avisar(a.textos().sin_guia));
                return;
            };
            ventanas.push((h, None));
        }
        let manijas: Vec<HWND> = ventanas.iter().map(|(h, _)| *h).collect();
        let mut c = POINT::default();
        _ = GetCursorPos(&mut c);
        let punto = ps
            .iter()
            .find(|p| p.px.contiene((c.x, c.y)))
            .map_or((ps[0].x, ps[0].y), |p| p.a_mm((c.x, c.y)));
        con(|a| a.guia = Some(Guia { ventanas, copia: ps, punto }));
        for h in &manijas {
            _ = ShowWindow(*h, SW_SHOWNOACTIVATE);
        }
        _ = SetForegroundWindow(manijas[0]);
        _ = SetFocus(Some(manijas[0]));
    }
}

unsafe fn cerrar_guia(guardar: bool) {
    unsafe {
        let Some(Some(g)) = con(|a| a.guia.take()) else { return };
        for (h, _) in &g.ventanas {
            _ = DestroyWindow(*h);
        }
        con(|a| {
            if guardar {
                let i = a.elegida;
                geometria::asentar(&mut a.pantallas, i);
                a.guardar(a.textos().guardado);
            } else {
                a.pantallas = g.copia;
                a.aplicar();
                a.repintar();
            }
        });
    }
}

unsafe extern "system" fn atender_guia(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        /// Corre la línea de la pantalla elegida. Las del resto quedan donde están.
        fn correr(dx: f64, dy: f64) {
            let paso = if apretada(VK_SHIFT) { 0.2 } else { 1.0 };
            con(|a| {
                let i = a.elegida;
                a.pantallas[i].x -= dx * paso;
                a.pantallas[i].y -= dy * paso;
                a.aplicar();
                a.repintar();
            });
        }
        let cual = |a: &App| a.guia.as_ref()?.ventanas.iter().position(|(h, _)| *h == hwnd);
        match m {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut ps);
                con(|a| {
                    let i = cual(a)?;
                    let textos = a.textos();
                    let g = a.guia.as_mut()?;
                    let punto = g.punto;
                    let pintor = &mut g.ventanas[i].1;
                    if pintor.is_none() {
                        *pintor = Pintor::nuevo(hwnd, 96.0).ok();
                    }
                    let (todas, elegida) = (&a.pantallas, a.elegida);
                    let dibujar = |p: &Pintor| vistas::guia(p, todas, i, elegida, punto, textos);
                    if pintor.as_ref()?.cuadro(FONDO, dibujar).is_err() {
                        *pintor = None;
                        a.repintar();
                    }
                    Some(())
                });
                _ = EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_MOUSEMOVE => {
                let (x, y) = punto(l);
                con(|a| {
                    let p = &a.pantallas[cual(a)?];
                    let nuevo = p.a_mm((p.px.x + x, p.px.y + y));
                    let g = a.guia.as_mut()?;
                    if g.punto != nuevo {
                        g.punto = nuevo;
                        a.repintar_guia();
                    }
                    Some(())
                });
            }
            WM_MOUSEWHEEL => correr(0.0, if (w.0 >> 16) as i16 > 0 { -1.0 } else { 1.0 }),
            WM_KEYDOWN => match VIRTUAL_KEY(w.0 as u16) {
                VK_UP => correr(0.0, -1.0),
                VK_DOWN => correr(0.0, 1.0),
                VK_LEFT => correr(-1.0, 0.0),
                VK_RIGHT => correr(1.0, 0.0),
                VK_TAB => {
                    con(|a| {
                        a.elegida = (a.elegida + 1) % a.pantallas.len();
                        a.repintar();
                    });
                }
                VK_RETURN => cerrar_guia(true),
                VK_ESCAPE => cerrar_guia(false),
                _ => {}
            },
            WM_CLOSE => {
                cerrar_guia(false);
                return LRESULT(0);
            }
            // No cambia de tamaño: cada una ocupa justo su monitor.
            WM_DPICHANGED => return LRESULT(0),
            _ => {}
        }
        DefWindowProcW(hwnd, m, w, l)
    }
}
