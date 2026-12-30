//! Mausi, cuando vino de la Microsoft Store. Ahí vive en un paquete: Windows lo actualiza y lo desinstala, y lo que
//! anota en el registro es solo suyo. Por eso, para iniciar con Windows hay que pedírselo de otra forma.

use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, StartupTask, StartupTaskState};
use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows::core::{Result, h};

/// `false` con el instalador o con el archivo suelto.
pub fn es() -> bool {
    unsafe { GetCurrentPackageFullName(&mut 0, None) == ERROR_INSUFFICIENT_BUFFER }
}

/// La que declara `tienda/AppxManifest.xml`. Viene apagada.
fn tarea() -> Result<StartupTask> {
    StartupTask::GetAsync(h!("Inicio"))?.join()
}

fn encendida(e: StartupTaskState) -> bool {
    matches!(e, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy)
}

pub fn inicia_con_windows() -> bool {
    tarea().and_then(|t| t.State()).is_ok_and(encendida)
}

/// Devuelve `false` si no se pudo encender porque la persona lo apagó en Windows: solo ahí se vuelve a encender.
pub fn iniciar_con_windows(si: bool) -> Result<bool> {
    let t = tarea()?;
    if !si {
        return t.Disable().map(|_| true);
    }
    t.RequestEnableAsync()?.join().map(encendida)
}

/// Si lo abrió Windows al iniciar la sesión. Ahí no se le pueden pasar parámetros.
pub fn lo_abrio_windows() -> bool {
    AppInstance::GetActivatedEventArgs()
        .and_then(|a| a.Kind())
        .is_ok_and(|k| k == ActivationKind::StartupTask)
}
