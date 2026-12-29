#![windows_subsystem = "windows"]
//! Mouser: al pasar de un monitor a otro, el cursor aparece a la misma altura a la que está en la mesa.
//!
//! `mouser [--segundo-plano] [--relevo=VENTANA] [--prueba]`
//!
//! `--segundo-plano` arranca sin abrir la ventana; así lo llama Windows al iniciar la sesión.
//! `--relevo` ocupa el lugar del Mouser que lo abrió, y le avisa a esa ventana cuando ya está trabajando.
//! `--prueba` corrige también los movimientos simulados por otro programa. Con eso, `MOUSER_FALLA` simula
//! que Windows rechaza los primeros enganches (un número) o que pierde uno sin avisar (`sordo`).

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
    let relevo = std::env::args().find_map(|a| a.strip_prefix("--relevo=")?.parse().ok());
    let mut prueba = gancho::Prueba { simulados: pide("--prueba"), ..Default::default() };
    if prueba.simulados {
        let falla = std::env::var("MOUSER_FALLA").unwrap_or_default();
        prueba.sordo = falla == "sordo";
        prueba.rechazos = falla.parse().unwrap_or(0);
    }
    ventana::ejecutar(pide("--segundo-plano"), relevo, prueba);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Mouser solo funciona en Windows.");
}
