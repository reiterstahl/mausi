#![windows_subsystem = "windows"]
//! Mouser: al pasar de un monitor a otro, el cursor aparece a la misma altura a la que está en la mesa.
//!
//! `mouser [--segundo-plano] [--relevo] [--prueba]`
//!
//! `--segundo-plano` arranca sin abrir la ventana; así lo llama Windows al iniciar la sesión.
//! `--relevo` espera a que termine el Mouser que lo abrió para ocupar su lugar.
//! `--prueba` corrige también los movimientos simulados por otro programa.

#[cfg(windows)]
mod gancho;
#[cfg(windows)]
mod monitores;
#[cfg(windows)]
mod pintura;
#[cfg(windows)]
mod sistema;
#[cfg(windows)]
mod ventana;
#[cfg(windows)]
mod vistas;

#[cfg(windows)]
fn main() {
    let pide = |que: &str| std::env::args().skip(1).any(|a| a == que);
    ventana::ejecutar(pide("--segundo-plano"), pide("--relevo"), pide("--prueba"));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Mouser solo funciona en Windows.");
}
