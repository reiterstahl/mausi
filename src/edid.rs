//! EDID: la ficha que cada monitor le entrega a la computadora, con su modelo y su tamaño.

use crate::geometria::{DIAGONAL_MAXIMA, DIAGONAL_MINIMA};

#[derive(Debug, PartialEq)]
pub struct Ficha {
    /// Fabricante, modelo y número de serie; no cambia al enchufarlo en otro conector.
    pub id: String,
    pub nombre: Option<String>,
    /// En pulgadas. Los proyectores y algunos televisores no la informan.
    pub diagonal: Option<f64>,
}

pub fn leer(d: &[u8]) -> Option<Ficha> {
    if d.len() < 128 || d[..8] != [0, 255, 255, 255, 255, 255, 255, 0] {
        return None;
    }
    let marca = u16::from_be_bytes([d[8], d[9]]);
    let letra = |n: u16| match (marca >> n) & 31 {
        l @ 1..=26 => (b'A' + l as u8 - 1) as char,
        _ => '_',
    };
    let modelo = u16::from_le_bytes([d[10], d[11]]);
    let serie = u32::from_le_bytes([d[12], d[13], d[14], d[15]]);
    let id = format!("{}{}{}{modelo:04X}-{serie:08X}", letra(10), letra(5), letra(0));

    let bloques = || d[54..126].as_chunks::<18>().0.iter();
    let nombre = bloques()
        .find(|b| b[..4] == [0, 0, 0, 0xFC])
        .map(|b| {
            let texto = b[5..].split(|&c| c == b'\n').next().unwrap_or_default();
            texto.iter().filter(|c| (32..127).contains(*c)).map(|&c| c as char).collect::<String>()
        })
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());

    // La resolución principal trae el tamaño en milímetros; el resto de la ficha, solo en centímetros.
    // Hay monitores que ahí ponen la proporción (16 × 9) u otra cosa: si no se parecen, valen los cm.
    let cm = (d[21] as f64 * 10.0, d[22] as f64 * 10.0);
    let mm = bloques().find(|b| b[0] != 0 || b[1] != 0).map_or((0.0, 0.0), |b| {
        let alto = |bajo: u8, resto: u8| (bajo as u16 | (resto as u16) << 8) as f64;
        (alto(b[12], b[14] >> 4), alto(b[13], b[14] & 15))
    });
    let hay = |(a, b): (f64, f64)| a >= 50.0 && b >= 50.0;
    let parecidos = (mm.0 - cm.0).abs() <= 15.0 && (mm.1 - cm.1).abs() <= 15.0;
    let medida = match (hay(mm), hay(cm)) {
        (true, true) => Some(if parecidos { mm } else { cm }),
        (true, false) => Some(mm),
        (false, true) => Some(cm),
        _ => None,
    };
    let diagonal = medida
        .map(|(a, b)| (f64::hypot(a, b) / 25.4 * 10.0).round() / 10.0)
        .filter(|n| (DIAGONAL_MINIMA..=DIAGONAL_MAXIMA).contains(n));
    Some(Ficha { id, nombre, diagonal })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ficha(cm: (u8, u8), mm: (u16, u16)) -> [u8; 128] {
        let mut d = [0u8; 128];
        d[1..7].fill(255);
        d[8..10].copy_from_slice(&((1u16 << 10) | (21 << 5) | 19).to_be_bytes()); // AUS
        d[10..12].copy_from_slice(&0x27A5u16.to_le_bytes());
        d[12..16].copy_from_slice(&77u32.to_le_bytes());
        (d[21], d[22]) = cm;
        d[54] = 1;
        (d[66], d[67]) = (mm.0 as u8, mm.1 as u8);
        d[68] = ((mm.0 >> 8) as u8) << 4 | (mm.1 >> 8) as u8;
        d[72..90].copy_from_slice(b"\0\0\0\xFC\0PA279CDV\n    ");
        d
    }

    #[test]
    fn completa() {
        let f = leer(&ficha((60, 34), (597, 336))).unwrap();
        assert_eq!(f.id, "AUS27A5-0000004D");
        assert_eq!(f.nombre.as_deref(), Some("PA279CDV"));
        assert_eq!(f.diagonal, Some(27.0));
    }

    #[test]
    fn medidas_dudosas() {
        assert_eq!(leer(&ficha((60, 34), (16, 9))).unwrap().diagonal, Some(27.2));
        assert_eq!(leer(&ficha((60, 34), (160, 90))).unwrap().diagonal, Some(27.2));
        assert_eq!(leer(&ficha((0, 0), (0, 0))).unwrap().diagonal, None);
        assert_eq!(leer(&ficha((0, 0), (50, 50))).unwrap().diagonal, None);
        assert_eq!(leer(&ficha((0, 0), (4095, 4095))).unwrap().diagonal, None);
        assert_eq!(leer(&[0; 128]), None);
        assert_eq!(leer(&[]), None);
    }
}
