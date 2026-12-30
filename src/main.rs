#![windows_subsystem = "windows"]
//! Mausi: al pasar de un monitor a otro, el cursor aparece a la misma altura a la que está en la mesa.
//!
//! `mausi [--segundo-plano] [--relevo=VENTANA] [--prueba]`
//!
//! `--segundo-plano` arranca sin abrir la ventana; así lo llama Windows al iniciar la sesión, salvo
//! si vino de la Microsoft Store.
//! `--relevo` ocupa el lugar del Mausi que lo abrió, y le avisa a esa ventana cuando ya está trabajando.
//! `--prueba` corrige también los movimientos simulados por otro programa. Con eso, `MAUSI_FALLA` simula
//! que Windows rechaza los primeros enganches (un número) o que pierde uno sin avisar (`sordo`).

#[cfg(windows)]
mod gancho;
#[cfg(windows)]
mod monitores;
#[cfg(windows)]
mod paquete;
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
        let falla = std::env::var("MAUSI_FALLA").unwrap_or_default();
        prueba.sordo = falla == "sordo";
        prueba.rechazos = falla.parse().unwrap_or(0);
    }
    let mut segundo_plano = pide("--segundo-plano");
    // Para saber que lo abrió Windows hubo que cargar bibliotecas que ocupan memoria: sigue otro, que no las cargó.
    if !segundo_plano && relevo.is_none() && paquete::es() && paquete::lo_abrio_windows() {
        if sistema::abrir_en_segundo_plano() {
            return;
        }
        segundo_plano = true;
    }
    ventana::ejecutar(segundo_plano, relevo, prueba);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Mausi solo funciona en Windows.");
}
