//! Lo que Mouser recuerda, en un archivo de texto que se puede leer y corregir a mano.
//!
//! El acomodo se guarda por conjunto de monitores: la portátil sola, en la oficina y en casa tienen
//! cada una el suyo, y girar un monitor también cuenta como otro.

use crate::geometria::{DIAGONAL_MAXIMA, DIAGONAL_MINIMA, Pantalla, acomodar, principal, separar};
use crate::idioma::Idioma;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

/// Diagonal en pulgadas y esquina en milímetros.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lugar {
    diagonal: f64,
    x: f64,
    y: f64,
}

impl Lugar {
    fn leer(valor: &str) -> Option<Self> {
        let mut campos = valor.split(['#', ';']).next()?.split_whitespace();
        let diagonal = campos.next()?.parse().ok()?;
        let x: f64 = campos.next()?.parse().ok()?;
        let y: f64 = campos.next()?.parse().ok()?;
        (campos.next().is_none()
            && (DIAGONAL_MINIMA..=DIAGONAL_MAXIMA).contains(&diagonal)
            && x.abs() < 1e5
            && y.abs() < 1e5)
            .then_some(Self { diagonal, x, y })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub pausado: bool,
    /// Donde no hay monitor al lado, pasar al más cercano.
    pub saltar: bool,
    /// Sin elegir, el de Windows.
    pub idioma: Option<Idioma>,
    acomodos: BTreeMap<String, BTreeMap<String, Lugar>>,
}

fn conjunto(ps: &[Pantalla]) -> String {
    let mut ids: Vec<_> =
        ps.iter().map(|p| format!("{}{}", p.id, if p.vertical() { "/V" } else { "/H" })).collect();
    ids.sort();
    ids.join(" ")
}

impl Config {
    pub fn leer(texto: &str) -> Self {
        let mut c = Self::default();
        let mut seccion = None;
        for linea in texto.lines().map(str::trim) {
            if let Some(s) = linea.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                seccion = Some(s);
                continue;
            }
            let Some((clave, valor)) = linea.split_once('=').map(|(c, v)| (c.trim(), v.trim()))
            else {
                continue;
            };
            match (seccion, clave) {
                (None, "pausado") => c.pausado = valor == "si",
                (None, "saltar") => c.saltar = valor == "si",
                (None, "idioma") => {
                    c.idioma = match valor {
                        "es" => Some(Idioma::Espanol),
                        "en" => Some(Idioma::Ingles),
                        _ => None,
                    }
                }
                (None, _) => {}
                (Some(s), id) => {
                    if let Some(lugar) = Lugar::leer(valor) {
                        c.acomodos.entry(s.to_string()).or_default().insert(id.to_string(), lugar);
                    }
                }
            }
        }
        c
    }

    pub fn escribir(&self) -> String {
        let si = |b: bool| if b { "si" } else { "no" };
        let mut t = format!(
            "# Mouser. En cada monitor: diagonal en pulgadas, y posicion horizontal y vertical en mm.\n\
             # For each monitor: diagonal in inches, then horizontal and vertical position in mm.\n\
             pausado = {}\nsaltar = {}\nidioma = {}\n",
            si(self.pausado),
            si(self.saltar),
            match self.idioma {
                Some(Idioma::Espanol) => "es",
                Some(Idioma::Ingles) => "en",
                None => "windows",
            }
        );
        for (nombre, lugares) in &self.acomodos {
            t += &format!("\n[{nombre}]\n");
            for (id, l) in lugares {
                t += &format!("{id} = {} {:.2} {:.2}\n", l.diagonal, l.x, l.y);
            }
        }
        t
    }

    /// Solo reemplaza el archivo una vez escrito el acomodo completo.
    pub fn guardar(&self, destino: &Path) -> io::Result<()> {
        let nuevo = destino.with_extension(format!("{}.nuevo", std::process::id()));
        // La creación exclusiva evita truncar un archivo o seguir un enlace preexistente. Si ya hay
        // uno, quedó de otra vez que se cortó por la mitad: se saca, o no se podría guardar más.
        let mut archivo = match File::create_new(&nuevo) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                fs::remove_file(&nuevo)?;
                File::create_new(&nuevo)?
            }
            otro => otro?,
        };
        // Al disco antes de reemplazar: un corte de luz no deja el archivo vacío.
        let escrito =
            archivo.write_all(self.escribir().as_bytes()).and_then(|_| archivo.sync_all());
        drop(archivo);
        let resultado = escrito.and_then(|_| fs::rename(&nuevo, destino));
        if resultado.is_err() {
            _ = fs::remove_file(nuevo);
        }
        resultado
    }

    /// Pone cada monitor donde quedó la última vez. Devuelve `false` si este conjunto es nuevo y el
    /// acomodo salió del de Windows.
    pub fn aplicar(&self, ps: &mut [Pantalla]) -> bool {
        let guardado = self.acomodos.get(&conjunto(ps));
        if let Some(g) = guardado.filter(|g| ps.iter().all(|p| g.contains_key(&p.id))) {
            for p in ps.iter_mut() {
                let l = g[&p.id];
                (p.diagonal, p.x, p.y) = (l.diagonal, l.x, l.y);
            }
            // Hasta la 0.2.1 podían guardarse encimadas.
            separar(ps, principal(ps));
            return true;
        }
        // La diagonal que se corrigió en otro acomodo sigue valiendo.
        for p in ps.iter_mut() {
            if let Some(l) = self.acomodos.values().find_map(|g| g.get(&p.id)) {
                p.diagonal = l.diagonal;
            }
        }
        acomodar(ps);
        false
    }

    pub fn recordar(&mut self, ps: &[Pantalla]) {
        let lugares = ps
            .iter()
            .map(|p| (p.id.clone(), Lugar { diagonal: p.diagonal, x: p.x, y: p.y }))
            .collect();
        self.acomodos.insert(conjunto(ps), lugares);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::geometria::Px;

    fn dos(vertical: bool) -> Vec<Pantalla> {
        let p = |id: &str, px, diagonal| Pantalla {
            id: id.into(),
            nombre: String::new(),
            px,
            diagonal,
            x: 0.0,
            y: 0.0,
        };
        let (ancho, alto) = if vertical { (2160, 3840) } else { (3840, 2160) };
        vec![
            p("AUS27A5-0000004D", Px { x: -ancho, y: 0, ancho, alto }, 27.0),
            p("AUS32F0-00000001", Px { x: 0, y: 0, ancho: 3840, alto: 2160 }, 31.5),
        ]
    }

    #[test]
    fn ida_y_vuelta() {
        let mut ps = dos(true);
        let mut c = Config { saltar: true, ..Config::default() };
        assert!(!c.aplicar(&mut ps));
        ps[0].y = -81.25;
        ps[0].diagonal = 26.9;
        c.recordar(&ps);
        let leida = Config::leer(&c.escribir());
        let mut otra = dos(true);
        assert!(leida.saltar && !leida.pausado && leida.aplicar(&mut otra));
        assert_eq!((otra[0].y, otra[0].diagonal), (-81.25, 26.9));
        // Girado es otro acomodo, pero la diagonal corregida se conserva.
        let mut girado = dos(false);
        assert!(!leida.aplicar(&mut girado));
        assert_eq!(girado[0].diagonal, 26.9);
    }

    #[test]
    fn guardar_no_se_traba_con_un_temporal_viejo_ni_deja_el_propio() {
        let dir = std::env::temp_dir().join(format!("mouser-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let destino = dir.join("mouser.ini");
        let temporal = destino.with_extension(format!("{}.nuevo", std::process::id()));
        let c = Config { saltar: true, ..Config::default() };
        fs::write(&destino, "anterior").unwrap();
        fs::write(&temporal, "de otra vez").unwrap();
        c.guardar(&destino).unwrap();
        assert!(!temporal.exists());
        assert_eq!(fs::read_to_string(&destino).unwrap(), c.escribir());
        fs::remove_file(&destino).unwrap();
        fs::create_dir(&destino).unwrap();
        assert!(c.guardar(&destino).is_err());
        assert!(!temporal.exists());
        fs::remove_dir(&destino).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn los_campos_invalidos_no_desplazan_las_coordenadas() {
        assert_eq!(Lugar::leer("27 ? 10 20"), None);
        assert_eq!(Lugar::leer("27 10 20 30"), None);
        assert_eq!(
            Lugar::leer("27 10 20 # monitor 1"),
            Some(Lugar { diagonal: 27.0, x: 10.0, y: 20.0 })
        );
    }

    #[test]
    fn idioma_elegido() {
        for idioma in [None, Some(Idioma::Espanol), Some(Idioma::Ingles)] {
            let c = Config { idioma, ..Config::default() };
            assert_eq!(Config::leer(&c.escribir()), c);
        }
        // El archivo de la 0.1.0 no lo tenía.
        assert_eq!(Config::leer("pausado = no\nsaltar = si\n").idioma, None);
    }

    #[test]
    fn un_archivo_roto_no_molesta() {
        let c = Config::leer(
            "pausado=si\n[x\n=\n[a/H]\na = 27 0\na = NaN 0 0\na = 27 inf 0\nb = hola\n",
        );
        assert!(c.pausado && c.acomodos.is_empty());
    }
}
