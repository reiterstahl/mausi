//! Archivos, registro y bibliotecas de Windows.

use nucleo::config::Config;
use nucleo::idioma::Idioma;
use std::ffi::c_void;
use std::io;
use std::path::PathBuf;
use std::sync::LazyLock;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::core::{
    BOOL, Error, GUID, HRESULT, HSTRING, Interface, PCSTR, PCWSTR, PWSTR, Result, s, w,
};

type Funcion = unsafe extern "system" fn() -> isize;

/// Carga una función recién al usarla, y solo desde System32: una DLL plantada junto a Mouser no se
/// carga nunca. De paso, mientras está en segundo plano no ocupa memoria con lo de dibujar.
fn funcion(dll: PCWSTR, nombre: PCSTR) -> Result<Funcion> {
    unsafe {
        let dll = LoadLibraryExW(dll, None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        GetProcAddress(dll, nombre).ok_or_else(Error::from_thread)
    }
}

pub fn fabrica_d2d() -> Result<ID2D1Factory> {
    type F = unsafe extern "system" fn(
        D2D1_FACTORY_TYPE,
        *const GUID,
        *const c_void,
        *mut Option<ID2D1Factory>,
    ) -> HRESULT;
    // La DLL debe seguir cargada mientras existan objetos de dibujo. Basta una referencia
    // por proceso, incluso al abrir una guía con varios monitores.
    static CREAR: LazyLock<Result<Funcion>> =
        LazyLock::new(|| funcion(w!("d2d1.dll"), s!("D2D1CreateFactory")));
    unsafe {
        let f: F = std::mem::transmute(CREAR.clone()?);
        let mut r = None;
        f(D2D1_FACTORY_TYPE_SINGLE_THREADED, &ID2D1Factory::IID, std::ptr::null(), &mut r).ok()?;
        r.ok_or_else(Error::empty)
    }
}

pub fn fabrica_de_texto() -> Result<IDWriteFactory> {
    type F = unsafe extern "system" fn(
        DWRITE_FACTORY_TYPE,
        *const GUID,
        *mut Option<IDWriteFactory>,
    ) -> HRESULT;
    static CREAR: LazyLock<Result<Funcion>> =
        LazyLock::new(|| funcion(w!("dwrite.dll"), s!("DWriteCreateFactory")));
    unsafe {
        let f: F = std::mem::transmute(CREAR.clone()?);
        let mut r = None;
        f(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::IID, &mut r).ok()?;
        r.ok_or_else(Error::empty)
    }
}

pub fn barra_oscura(hwnd: HWND) {
    type F = unsafe extern "system" fn(HWND, u32, *const c_void, u32) -> HRESULT;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    if let Ok(f) = funcion(w!("dwmapi.dll"), s!("DwmSetWindowAttribute")) {
        let si = BOOL::from(true);
        unsafe {
            let f: F = std::mem::transmute(f);
            _ = f(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, (&raw const si).cast(), 4);
        }
    }
}

pub fn idioma_de_windows() -> Idioma {
    Idioma::de_windows(unsafe { GetUserDefaultUILanguage() })
}

fn archivo_en(carpeta: &str) -> io::Result<PathBuf> {
    let base = std::env::var_os("APPDATA").ok_or(io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(base).join(carpeta).join("mouser.ini"))
}

fn archivo() -> io::Result<PathBuf> {
    archivo_en("Centeran\\Mouser")
}

/// Donde estaba hasta la 0.4. Otro programa que también se llama Mouser usa esa misma carpeta.
fn archivo_viejo() -> io::Result<PathBuf> {
    archivo_en("Mouser")
}

/// Trae lo que dejó la 0.4 o anterior, sin tocar nada del otro Mouser: el acomodo y el inicio con Windows.
pub fn mudarse() {
    if let (Ok(nuevo), Ok(viejo)) = (archivo(), archivo_viejo())
        && !nuevo.exists()
        && viejo.exists()
    {
        let (a, de) = (nuevo.parent().expect("tiene carpeta"), viejo.parent());
        if std::fs::create_dir_all(a).and_then(|_| std::fs::rename(&viejo, &nuevo)).is_ok() {
            // Solo se va si quedó vacía.
            _ = std::fs::remove_dir(de.expect("tiene carpeta"));
        }
    }
    // El otro Mouser se anota con el mismo nombre, pero sin este parámetro.
    if inicio(NOMBRE_VIEJO).is_some_and(|orden| orden.ends_with(EN_SEGUNDO_PLANO))
        && iniciar_con_windows(true).is_ok()
    {
        _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NOMBRE_VIEJO) };
    }
}

pub fn leer_config() -> Config {
    let leer = |a: io::Result<PathBuf>| a.and_then(std::fs::read);
    let texto = leer(archivo()).or_else(|_| leer(archivo_viejo())).unwrap_or_default();
    Config::leer(&String::from_utf8_lossy(&texto))
}

pub fn guardar_config(c: &Config) -> io::Result<()> {
    let destino = archivo()?;
    std::fs::create_dir_all(destino.parent().expect("tiene carpeta"))?;
    c.guardar(&destino)
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NOMBRE: PCWSTR = w!("Centeran.Mouser");
const NOMBRE_VIEJO: PCWSTR = w!("Mouser");
const EN_SEGUNDO_PLANO: &str = "\" --segundo-plano";

/// La orden anotada para iniciar con Windows.
fn inicio(nombre: PCWSTR) -> Option<String> {
    let mut texto = vec![0u16; 1024];
    let mut bytes = (texto.len() * 2) as u32;
    let destino = Some(texto.as_mut_ptr().cast());
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN, nombre, RRF_RT_REG_SZ, None, destino, Some(&mut bytes))
    };
    let largo = (bytes as usize / 2).saturating_sub(1);
    r.is_ok().then(|| String::from_utf16_lossy(&texto[..largo]))
}

fn orden_de_inicio() -> Option<HSTRING> {
    let exe = std::env::current_exe().ok()?;
    let mut orden = std::ffi::OsString::from("\"");
    orden.push(exe);
    orden.push(EN_SEGUNDO_PLANO);
    Some(HSTRING::from(orden))
}

/// Abre otro Mouser en segundo plano, que le avisa a `ventana` cuando ya está trabajando.
pub fn relevar(ventana: HWND, prueba: bool) -> Option<HANDLE> {
    let prueba = if prueba { " --prueba" } else { "" };
    let mut orden: Vec<u16> = orden_de_inicio()?.to_vec();
    orden.extend(format!(" --relevo={}{prueba}\0", ventana.0 as usize).encode_utf16());
    let como = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut nuevo = PROCESS_INFORMATION::default();
    unsafe {
        let orden = Some(PWSTR(orden.as_mut_ptr()));
        let nada = PROCESS_CREATION_FLAGS(0);
        CreateProcessW(None, orden, None, None, false, nada, None, None, &como, &mut nuevo).ok()?;
        _ = CloseHandle(nuevo.hThread);
    }
    Some(nuevo.hProcess)
}

pub fn inicia_con_windows() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NOMBRE, RRF_RT_REG_SZ, None, None, None).is_ok() }
}

pub fn iniciar_con_windows(si: bool) -> Result<()> {
    unsafe {
        if !si {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NOMBRE).ok();
        }
        let orden = orden_de_inicio().ok_or_else(Error::empty)?;
        let bytes = (orden.len() as u32 + 1) * 2;
        let datos = Some(orden.as_ptr().cast());
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NOMBRE, REG_SZ.0, datos, bytes).ok()
    }
}

/// Lee un valor binario de `HKEY_LOCAL_MACHINE`.
pub fn binario(clave: &str, valor: PCWSTR) -> Option<Vec<u8>> {
    let mut datos = vec![0u8; 1024];
    let mut largo = datos.len() as u32;
    let (clave, destino) = (HSTRING::from(clave), Some(datos.as_mut_ptr().cast()));
    let r = unsafe {
        let tipo = RRF_RT_REG_BINARY;
        RegGetValueW(HKEY_LOCAL_MACHINE, &clave, valor, tipo, None, destino, Some(&mut largo))
    };
    datos.truncate(largo as usize);
    r.is_ok().then_some(datos)
}
