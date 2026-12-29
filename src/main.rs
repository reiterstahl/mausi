#![windows_subsystem = "windows"]
//! Mouser: al pasar de un monitor a otro, el cursor aparece a la misma altura a la que está en la mesa.
//!
//! `mouser [--segundo-plano] [--prueba]`
//!
//! `--segundo-plano` arranca sin abrir la ventana; así lo llama Windows al iniciar la sesión.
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
    ventana::ejecutar(pide("--segundo-plano"), pide("--prueba"));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Mouser solo funciona en Windows.");
}
