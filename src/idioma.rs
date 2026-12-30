//! Todos los textos que ve la gente, en español y en inglés.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idioma {
    Espanol,
    Ingles,
}

pub struct Textos {
    pub lema: &'static str,
    pub activo: &'static str,
    pub en_pausa: &'static str,
    pub vertical: &'static str,
    pub horizontal: &'static str,
    pub pixeles: &'static str,
    pub diagonal: &'static str,
    pub mover: &'static str,
    pub linea_guia: &'static str,
    pub arranque: &'static str,
    pub saltar: &'static str,
    pub pie: &'static str,

    pub guia_titulo: &'static str,
    pub guia_esta: &'static str,
    pub guia_otra: &'static str,
    pub guia_pasos: [&'static str; 3],

    pub guardado: &'static str,
    pub quedo_en_pausa: &'static str,
    pub quedo_activo: &'static str,
    pub arrancara: &'static str,
    pub no_arrancara: &'static str,
    /// Solo pasa si vino de la Microsoft Store.
    pub arranque_apagado: &'static str,
    pub diagonal_imposible: &'static str,
    pub falta_monitor: &'static str,
    pub sin_guia: &'static str,
    pub sin_enganche: &'static str,
    /// Estos terminan con el motivo que da Windows.
    pub sin_guardar: &'static str,
    pub sin_cambiar_arranque: &'static str,
    pub sin_arrancar: &'static str,

    pub icono_activo: &'static str,
    pub icono_pausa: &'static str,
    pub icono_sin_enganche: &'static str,
    pub atajo: &'static str,
    pub acomodar: &'static str,
    pub idioma: &'static str,
    pub idioma_automatico: &'static str,
    pub salir: &'static str,

    coma: char,
}

static ESPANOL: Textos = Textos {
    lema: "Acomodá las pantallas como están en tu mesa: el cursor va a cruzar a la misma altura.",
    activo: "Activo",
    en_pausa: "En pausa",
    vertical: "vertical",
    horizontal: "horizontal",
    pixeles: "píxeles",
    diagonal: "Diagonal en pulgadas",
    mover: "Mover de a 1 mm",
    linea_guia: "Ajustar con la línea guía",
    arranque: "Iniciar con Windows",
    saltar: "Si al lado no hay pantalla, saltar a la más cercana",
    pie: "Al cerrar esta ventana, Mausi sigue funcionando junto al reloj.",

    guia_titulo: "Mausi, línea guía",
    guia_esta: "Estás moviendo la línea de esta pantalla",
    guia_otra: "Tab: mover la de esta",
    guia_pasos: [
        "Llevá el mouse al borde entre las dos pantallas y mirá las líneas:",
        "si quedan cortadas, usá ↑ y ↓ o la rueda hasta que sigan derecho.",
        "Con Mayús, de a poquito.  Enter guarda.  Esc cancela.",
    ],

    guardado: "Guardado.",
    quedo_en_pausa: "En pausa: el cursor cruza como lo hace Windows.",
    quedo_activo: "Activo: el cursor cruza a la misma altura.",
    arrancara: "Mausi va a arrancar con Windows.",
    no_arrancara: "Mausi ya no arranca con Windows.",
    arranque_apagado: "Está apagado en Windows. Se enciende en Configuración › Aplicaciones › Inicio.",
    diagonal_imposible: "La diagonal va en pulgadas, entre 5 y 120. Quedó la anterior.",
    falta_monitor: "Hace falta un segundo monitor conectado.",
    sin_guia: "Windows no dejó mostrar la línea guía.",
    sin_enganche: "Windows no le deja ver el mouse a Mausi. Sigue intentando…",
    sin_guardar: "Quedó funcionando, pero no se pudo guardar:",
    sin_cambiar_arranque: "Windows no dejó cambiarlo:",
    sin_arrancar: "Mausi no pudo arrancar:",

    icono_activo: "Mausi, activo",
    icono_pausa: "Mausi, en pausa",
    icono_sin_enganche: "Mausi no está funcionando. Sigue intentando…",
    atajo: "Ctrl+Alt+Mayús+M",
    acomodar: "Acomodar las pantallas…",
    idioma: "Idioma (Language)",
    idioma_automatico: "El de Windows",
    salir: "Salir",

    coma: ',',
};

static INGLES: Textos = Textos {
    lema: "Arrange the screens as they sit on your desk: the cursor will cross at the same height.",
    activo: "Active",
    en_pausa: "Paused",
    vertical: "portrait",
    horizontal: "landscape",
    pixeles: "pixels",
    diagonal: "Diagonal in inches",
    mover: "Move by 1 mm",
    linea_guia: "Adjust with the guide line",
    arranque: "Start with Windows",
    saltar: "If there is no screen alongside, jump to the nearest",
    pie: "When you close this window, Mausi keeps running next to the clock.",

    guia_titulo: "Mausi, guide line",
    guia_esta: "You are moving this screen's line",
    guia_otra: "Tab: move this one instead",
    guia_pasos: [
        "Go to the edge between the two screens and look at the lines:",
        "if they break, use ↑ and ↓ or the wheel until they run straight.",
        "Hold Shift for tiny steps.  Enter saves.  Esc cancels.",
    ],

    guardado: "Saved.",
    quedo_en_pausa: "Paused: the cursor crosses the way Windows does it.",
    quedo_activo: "Active: the cursor crosses at the same height.",
    arrancara: "Mausi will start with Windows.",
    no_arrancara: "Mausi will no longer start with Windows.",
    arranque_apagado: "It is turned off in Windows. Turn it on in Settings › Apps › Startup.",
    diagonal_imposible: "The diagonal goes in inches, from 5 to 120. The previous one was kept.",
    falta_monitor: "You need a second monitor connected.",
    sin_guia: "Windows could not show the guide line.",
    sin_enganche: "Windows is not letting Mausi see the mouse. Still trying…",
    sin_guardar: "It is working, but it could not be saved:",
    sin_cambiar_arranque: "Windows did not allow the change:",
    sin_arrancar: "Mausi could not start:",

    icono_activo: "Mausi, active",
    icono_pausa: "Mausi, paused",
    icono_sin_enganche: "Mausi is not working. Still trying…",
    atajo: "Ctrl+Alt+Shift+M",
    acomodar: "Arrange the screens…",
    idioma: "Language (Idioma)",
    idioma_automatico: "Same as Windows",
    salir: "Exit",

    coma: '.',
};

impl Idioma {
    /// A partir del identificador de idioma de Windows: español de cualquier país, y si no, inglés.
    pub fn de_windows(id: u16) -> Self {
        const LANG_SPANISH: u16 = 0x0A;
        if id & 0x3FF == LANG_SPANISH { Self::Espanol } else { Self::Ingles }
    }

    pub fn textos(self) -> &'static Textos {
        match self {
            Self::Espanol => &ESPANOL,
            Self::Ingles => &INGLES,
        }
    }
}

impl Textos {
    /// Con un decimal, si hace falta.
    pub fn numero(&self, n: f64) -> String {
        let t = format!("{n:.1}");
        t.strip_suffix(".0").unwrap_or(&t).replace('.', self.coma.encode_utf8(&mut [0; 4]))
    }

    /// Lo escrito hasta ahora en la diagonal, con una letra más. Punto y coma valen lo mismo.
    pub fn agregar(&self, texto: &mut String, c: char) {
        let c = if c.is_ascii_digit() { c } else { self.coma };
        if texto.len() < 6 && !(c == self.coma && texto.contains(c)) {
            texto.push(c);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cual_toca() {
        for id in [0x0C0A, 0x080A, 0x140A, 0x540A] {
            assert_eq!(Idioma::de_windows(id), Idioma::Espanol); // España, México, Costa Rica, EE. UU.
        }
        for id in [0x0409, 0x0416, 0x0407, 0] {
            assert_eq!(Idioma::de_windows(id), Idioma::Ingles);
        }
    }

    #[test]
    fn numeros() {
        let (es, en) = (Idioma::Espanol.textos(), Idioma::Ingles.textos());
        assert_eq!((es.numero(26.7), en.numero(26.7)), ("26,7".into(), "26.7".into()));
        assert_eq!((es.numero(27.0), en.numero(27.0)), ("27".into(), "27".into()));
        for (t, bien) in [(es, "31,5"), (en, "31.5")] {
            for escrito in ["31,5", "31.5", "31.,5"] {
                let mut s = String::new();
                escrito.chars().for_each(|c| t.agregar(&mut s, c));
                assert_eq!(s, bien);
            }
        }
    }
}
