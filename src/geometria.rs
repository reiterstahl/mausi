//! El escritorio medido en milímetros. Windows acomoda los monitores en píxeles; acá cada uno ocupa
//! lo que ocupa de verdad, y con eso se sabe a qué altura tiene que aparecer el cursor al cruzar.

/// Rectángulo en píxeles, en las coordenadas del escritorio de Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Px {
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub alto: i32,
}

impl Px {
    pub fn derecha(&self) -> i32 {
        self.x + self.ancho
    }
    pub fn abajo(&self) -> i32 {
        self.y + self.alto
    }
    pub fn contiene(&self, (x, y): (i32, i32)) -> bool {
        x >= self.x && x < self.derecha() && y >= self.y && y < self.abajo()
    }
    fn acotar(&self, (x, y): (i32, i32)) -> (i32, i32) {
        (x.clamp(self.x, self.derecha() - 1), y.clamp(self.y, self.abajo() - 1))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pantalla {
    /// Identifica al monitor entre una sesión y otra.
    pub id: String,
    pub nombre: String,
    pub px: Px,
    /// Diagonal en pulgadas.
    pub diagonal: f64,
    /// Esquina superior izquierda, en milímetros.
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lado {
    Izquierda,
    Derecha,
    Arriba,
    Abajo,
}

/// Qué hacer con un movimiento del ratón.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paso {
    /// Que lo resuelva Windows.
    Libre,
    /// Llevar el cursor a este punto.
    A(i32, i32),
}

pub const DIAGONAL_MINIMA: f64 = 5.0;
pub const DIAGONAL_MAXIMA: f64 = 120.0;
/// Lo que se perdona al cruzar cerca de una esquina, en milímetros.
const TOLERANCIA: f64 = 3.0;
/// Cuánto borde comparten, como mínimo, dos monitores que se tocan.
const CONTACTO: f64 = 20.0;
/// Hasta qué separación dos pantallas cuentan como vecinas. Es menos de lo que mide cualquiera: en un
/// hueco más grande podría haber otra.
const SEPARACION: f64 = 40.0;
/// Cuánto borde, desde cada esquina, queda sin salto: ahí están la equis y el botón Inicio.
const ESQUINA: f64 = 15.0;
/// Hasta dónde llega eso cuando el cursor va hacia la esquina y toca el borde antes.
const HACIA_LA_ESQUINA: f64 = 60.0;

impl Pantalla {
    pub fn mm_por_px(&self) -> f64 {
        self.diagonal * 25.4 / f64::hypot(self.px.ancho as f64, self.px.alto as f64)
    }
    pub fn ancho(&self) -> f64 {
        self.px.ancho as f64 * self.mm_por_px()
    }
    pub fn alto(&self) -> f64 {
        self.px.alto as f64 * self.mm_por_px()
    }
    pub fn derecha(&self) -> f64 {
        self.x + self.ancho()
    }
    pub fn abajo(&self) -> f64 {
        self.y + self.alto()
    }
    pub fn vertical(&self) -> bool {
        self.px.alto > self.px.ancho
    }
    /// Centro de un píxel, en milímetros. Sirve también para puntos fuera del monitor.
    pub fn a_mm(&self, (x, y): (i32, i32)) -> (f64, f64) {
        let k = self.mm_por_px();
        (
            self.x + (x as f64 - self.px.x as f64 + 0.5) * k,
            self.y + (y as f64 - self.px.y as f64 + 0.5) * k,
        )
    }
    /// El píxel de este monitor más cercano a un punto en milímetros.
    pub fn a_px(&self, (x, y): (f64, f64)) -> (i32, i32) {
        let k = self.mm_por_px();
        self.px.acotar((
            self.px.x.saturating_add(((x - self.x) / k).floor() as i32),
            self.px.y.saturating_add(((y - self.y) / k).floor() as i32),
        ))
    }
}

/// Por dónde sale primero del monitor un movimiento que termina afuera.
fn salida(p: &Px, desde: (i32, i32), hacia: (i32, i32)) -> Lado {
    // Parte del recorrido que se hace antes de tocar cada borde.
    let parte = |a: i32, b: i32, borde: i32| (borde as f64 - a as f64) / (b as f64 - a as f64);
    let mut mejor = (f64::INFINITY, Lado::Derecha);
    let mut probar = |afuera: bool, t: f64, lado: Lado| {
        if afuera && t < mejor.0 {
            mejor = (t, lado);
        }
    };
    let ((x0, y0), (x1, y1)) = (desde, hacia);
    probar(x1 < p.x, parte(x0, x1, p.x), Lado::Izquierda);
    probar(x1 >= p.derecha(), parte(x0, x1, p.derecha() - 1), Lado::Derecha);
    probar(y1 < p.y, parte(y0, y1, p.y), Lado::Arriba);
    probar(y1 >= p.abajo(), parte(y0, y1, p.abajo() - 1), Lado::Abajo);
    mejor.1
}

/// Si se puede pasar directo de una a la otra por algún tramo del borde.
fn se_tocan(a: &Pantalla, b: &Pantalla) -> bool {
    let en_x = a.derecha().min(b.derecha()) - a.x.max(b.x);
    let en_y = a.abajo().min(b.abajo()) - a.y.max(b.y);
    en_x.max(en_y) > 0.0 && en_x.min(en_y) >= -SEPARACION
}

/// Si se llega de una a otra pasando solo por pantallas vecinas.
fn hay_camino(ps: &[Pantalla], a: usize, b: usize) -> bool {
    let n = ps.len().min(64);
    let (mut vistas, mut nuevas) = (0u64, 1u64 << a.min(63));
    while nuevas != 0 {
        let i = nuevas.trailing_zeros() as usize;
        vistas |= 1 << i;
        for (j, p) in ps.iter().enumerate().take(n) {
            if vistas >> j & 1 == 0 && se_tocan(&ps[i], p) {
                nuevas |= 1 << j;
            }
        }
        nuevas &= !vistas;
    }
    vistas >> b.min(63) & 1 == 1
}

/// El monitor que hay del otro lado de un borde, a esa altura. Un hueco solo se atraviesa para llegar a
/// una pantalla suelta, que de otra forma quedaría inalcanzable. Con `saltar`, si justo ahí no hay
/// ninguno, vale el más cercano de ese lado.
fn vecino(
    ps: &[Pantalla],
    a: usize,
    lado: Lado,
    (x, y): (f64, f64),
    saltar: bool,
) -> Option<usize> {
    let de = &ps[a];
    let mut mejor: Option<(f64, usize)> = None;
    for (i, b) in ps.iter().enumerate().filter(|(i, _)| *i != a) {
        let (cx, cy) = (b.x + b.ancho() / 2.0, b.y + b.alto() / 2.0);
        let (esta, lejos, tramo, punto) = match lado {
            Lado::Izquierda => (cx < de.x, de.x - b.derecha(), (b.y, b.abajo()), y),
            Lado::Derecha => (cx > de.derecha(), b.x - de.derecha(), (b.y, b.abajo()), y),
            Lado::Arriba => (cy < de.y, de.y - b.abajo(), (b.x, b.derecha()), x),
            Lado::Abajo => (cy > de.abajo(), b.y - de.abajo(), (b.x, b.derecha()), x),
        };
        let desvio = (tramo.0 - punto).max(punto - tramo.1).max(0.0);
        let desvio = if desvio <= TOLERANCIA { 0.0 } else { desvio };
        if !esta || (desvio > 0.0 && !saltar) {
            continue;
        }
        let distancia = f64::hypot(desvio, lejos.max(0.0));
        if mejor.is_some_and(|(d, _)| d <= distancia) {
            continue;
        }
        if saltar || lejos <= SEPARACION || !hay_camino(ps, a, i) {
            mejor = Some((distancia, i));
        }
    }
    mejor.map(|(_, i)| i)
}

/// Si el cursor sale por una esquina, o va camino a ella. Ahí no se salta: se queda al alcance lo que hay.
fn en_esquina(p: &Px, k: f64, lado: Lado, desde: (i32, i32), hacia: (i32, i32)) -> bool {
    let (dx, dy) = (hacia.0 as f64 - desde.0 as f64, hacia.1 as f64 - desde.1 as f64);
    // Lo que avanza a lo largo del borde, lo que empuja contra él, y dónde lo toca.
    let (a_lo_largo, empuje, donde, largo) = match lado {
        Lado::Izquierda | Lado::Derecha => (dy, dx.abs(), hacia.1 as f64 - p.y as f64, p.alto),
        Lado::Arriba | Lado::Abajo => (dx, dy.abs(), hacia.0 as f64 - p.x as f64, p.ancho),
    };
    let (largo, donde) = (largo as f64 * k, donde * k);
    let cerca = |falta: f64, se_acerca: f64| {
        let alcance = if se_acerca * 2.0 >= empuje { HACIA_LA_ESQUINA } else { ESQUINA };
        falta <= alcance.min(largo / 4.0)
    };
    cerca(donde, -a_lo_largo) || cerca(largo - donde, a_lo_largo)
}

/// Decide un movimiento. `desde` es donde está el cursor; `hacia`, donde Windows lo quiere poner,
/// que puede caer fuera de todos los monitores.
pub fn mover(ps: &[Pantalla], desde: (i32, i32), hacia: (i32, i32), saltar: bool) -> Paso {
    let Some(a) = ps.iter().position(|p| p.px.contiene(desde)) else { return Paso::Libre };
    let de = &ps[a];
    if de.px.contiene(hacia) {
        return Paso::Libre;
    }
    let lado = salida(&de.px, desde, hacia);
    let (x, y) = de.a_mm(hacia);
    let frena = saltar && en_esquina(&de.px, de.mm_por_px(), lado, desde, hacia);
    let saltar = saltar && !frena;
    if let Some(b) = vecino(ps, a, lado, (x, y), saltar) {
        let b = &ps[b];
        // Lo que se pasó del borde se recorre del otro lado, sin contar la separación entre los dos.
        let punto = match lado {
            Lado::Izquierda => (b.derecha() - (de.x - x), y),
            Lado::Derecha => (b.x + (x - de.derecha()), y),
            Lado::Arriba => (x, b.abajo() - (de.y - y)),
            Lado::Abajo => (x, b.y + (y - de.abajo())),
        };
        let (x, y) = b.a_px(punto);
        return Paso::A(x, y);
    }
    // En el borde del escritorio no hace falta intervenir. Si para Windows hay algo de ese lado, sí:
    // haría cruzar al cursor por donde en la realidad no hay nada.
    let windows_cruza = ps.iter().enumerate().any(|(i, b)| {
        i != a
            && match lado {
                Lado::Izquierda => b.px.x < de.px.x,
                Lado::Derecha => b.px.derecha() > de.px.derecha(),
                Lado::Arriba => b.px.y < de.px.y,
                Lado::Abajo => b.px.abajo() > de.px.abajo(),
            }
    });
    let (x, y) = de.px.acotar(hacia);
    // Si se pasa de la esquina por los dos lados, tampoco se sabe a cuál lo mandaría Windows.
    let por_la_punta = frena && x != hacia.0 && y != hacia.1;
    if !windows_cruza && !por_la_punta {
        return Paso::Libre;
    }
    Paso::A(x, y)
}

/// El monitor principal es el que Windows pone en (0, 0).
pub fn principal(ps: &[Pantalla]) -> usize {
    ps.iter().position(|p| p.px.x == 0 && p.px.y == 0).unwrap_or(0)
}

/// Primer acomodo, a partir del que tiene Windows: mismos lados, y a la altura en que coinciden las
/// mitades del borde compartido.
pub fn acomodar(ps: &mut [Pantalla]) {
    if ps.is_empty() {
        return;
    }
    let primero = principal(ps);
    (ps[primero].x, ps[primero].y) = (0.0, 0.0);
    let mut puestos = vec![primero];
    while puestos.len() < ps.len() {
        let hueco = |a: &Px, b: &Px| {
            let dx = (b.x - a.derecha()).max(a.x - b.derecha()).max(0);
            let dy = (b.y - a.abajo()).max(a.y - b.abajo()).max(0);
            dx + dy
        };
        let (_, a, b) = (0..ps.len())
            .filter(|b| !puestos.contains(b))
            .flat_map(|b| puestos.iter().map(move |&a| (a, b)))
            .map(|(a, b)| (hueco(&ps[a].px, &ps[b].px), a, b))
            .min()
            .expect("queda alguno sin poner");
        let (pa, pb) = (ps[a].px, ps[b].px);
        let medio = |a0: i32, a1: i32, b0: i32, b1: i32| (a0.max(b0) + a1.min(b1)) / 2;
        let de_costado = pb.x >= pa.derecha() || pb.derecha() <= pa.x;
        (ps[b].x, ps[b].y) = (0.0, 0.0);
        if de_costado {
            let m = medio(pa.y, pa.abajo(), pb.y, pb.abajo());
            ps[b].y = ps[a].a_mm((0, m)).1 - ps[b].a_mm((0, m)).1;
            ps[b].x = if pb.x >= pa.derecha() { ps[a].derecha() } else { ps[a].x - ps[b].ancho() };
        } else {
            let m = medio(pa.x, pa.derecha(), pb.x, pb.derecha());
            ps[b].x = ps[a].a_mm((m, 0)).0 - ps[b].a_mm((m, 0)).0;
            ps[b].y = if pb.y >= pa.abajo() { ps[a].abajo() } else { ps[a].y - ps[b].alto() };
        }
        puestos.push(b);
    }
    separar(ps, primero);
}

fn se_pisan(a: &Pantalla, b: &Pantalla) -> bool {
    const NADA: f64 = 0.01;
    a.derecha() - b.x > NADA
        && b.derecha() - a.x > NADA
        && a.abajo() - b.y > NADA
        && b.abajo() - a.y > NADA
}

/// Deja a un monitor tocando a otro y sin pisar a ninguno, lo más cerca posible de donde está.
pub fn asentar(ps: &mut [Pantalla], i: usize) {
    let yo = &ps[i];
    let mut prueba = yo.clone();
    let (w, h) = (yo.ancho(), yo.alto());
    // En una pantalla muy angosta el borde completo puede medir menos que CONTACTO.
    let ajustar = |pos: f64, largo: f64, inicio: f64, otro: f64| {
        let contacto = CONTACTO.min(largo).min(otro);
        pos.clamp(inicio - (largo - contacto), inicio + (otro - contacto))
    };
    let mut mejor: Option<(f64, f64, f64)> = None;
    for b in ps.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| b) {
        let y = ajustar(yo.y, h, b.y, b.alto());
        let x = ajustar(yo.x, w, b.x, b.ancho());
        for (x, y) in [(b.x - w, y), (b.derecha(), y), (x, b.y - h), (x, b.abajo())] {
            (prueba.x, prueba.y) = (x, y);
            if ps.iter().enumerate().any(|(j, o)| j != i && se_pisan(&prueba, o)) {
                continue;
            }
            let lejos = f64::hypot(x - yo.x, y - yo.y);
            if mejor.is_none_or(|(d, _, _)| lejos < d) {
                mejor = Some((lejos, x, y));
            }
        }
    }
    if let Some((_, x, y)) = mejor {
        (ps[i].x, ps[i].y) = (x, y);
    }
}

/// Corre las que quedaron encimadas. La `fija` no se mueve.
pub fn separar(ps: &mut [Pantalla], fija: usize) {
    for _ in 0..ps.len() {
        let pisada = |j: usize| (0..ps.len()).any(|k| k != j && se_pisan(&ps[j], &ps[k]));
        let Some(j) = (0..ps.len()).find(|&j| j != fija && pisada(j)) else { return };
        asentar(ps, j);
    }
}

/// Cambia el tamaño de un monitor sin separarlo de los que tiene al lado.
pub fn cambiar_diagonal(ps: &mut [Pantalla], i: usize, pulgadas: f64) {
    let antes = ps[i].clone();
    let toca = |a: &Pantalla, b: &Pantalla| {
        let en_y = a.abajo().min(b.abajo()) > a.y.max(b.y);
        let en_x = a.derecha().min(b.derecha()) > a.x.max(b.x);
        let junto = |p: f64, q: f64| (p - q).abs() < 0.5;
        if en_y && junto(a.x, b.derecha()) {
            Some(Lado::Izquierda)
        } else if en_y && junto(a.derecha(), b.x) {
            Some(Lado::Derecha)
        } else if en_x && junto(a.y, b.abajo()) {
            Some(Lado::Arriba)
        } else if en_x && junto(a.abajo(), b.y) {
            Some(Lado::Abajo)
        } else {
            None
        }
    };
    let vecinos: Vec<_> = (0..ps.len())
        .filter(|&j| j != i)
        .filter_map(|j| Some((j, toca(&antes, &ps[j])?)))
        .collect();
    ps[i].diagonal = pulgadas.clamp(DIAGONAL_MINIMA, DIAGONAL_MAXIMA);
    // Crece desde el centro; después se corrige el borde que toca.
    ps[i].x = antes.x + (antes.ancho() - ps[i].ancho()) / 2.0;
    ps[i].y = antes.y + (antes.alto() - ps[i].alto()) / 2.0;
    if let [(j, lado)] = vecinos[..] {
        match lado {
            Lado::Izquierda => ps[i].x = ps[j].derecha(),
            Lado::Derecha => ps[i].x = ps[j].x - ps[i].ancho(),
            Lado::Arriba => ps[i].y = ps[j].abajo(),
            Lado::Abajo => ps[i].y = ps[j].y - ps[i].alto(),
        }
    } else {
        for (j, lado) in vecinos {
            match lado {
                Lado::Izquierda => ps[j].x = ps[i].x - ps[j].ancho(),
                Lado::Derecha => ps[j].x = ps[i].derecha(),
                Lado::Arriba => ps[j].y = ps[i].y - ps[j].alto(),
                Lado::Abajo => ps[j].y = ps[i].abajo(),
            }
        }
    }
    separar(ps, i);
}

/// Al arrastrar, acerca los bordes y los centros a los de los demás si quedan a menos de `margen`.
pub fn imantar(ps: &mut [Pantalla], i: usize, margen: f64) {
    let yo = &ps[i];
    let (w, h) = (yo.ancho(), yo.alto());
    let (mut dx, mut dy) = (margen, margen);
    for b in ps.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| b) {
        let centro = b.x + (b.ancho() - w) / 2.0;
        for x in [b.x - w, b.derecha(), b.x, b.derecha() - w, centro] {
            if (x - yo.x).abs() < dx.abs() {
                dx = x - yo.x;
            }
        }
        let centro = b.y + (b.alto() - h) / 2.0;
        for y in [b.y - h, b.abajo(), b.y, b.abajo() - h, centro] {
            if (y - yo.y).abs() < dy.abs() {
                dy = y - yo.y;
            }
        }
    }
    if dx.abs() < margen {
        ps[i].x += dx;
    }
    if dy.abs() < margen {
        ps[i].y += dy;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pantalla(id: &str, x: i32, y: i32, ancho: i32, alto: i32, diagonal: f64) -> Pantalla {
        let px = Px { x, y, ancho, alto };
        Pantalla { id: id.into(), nombre: id.into(), px, diagonal, x: 0.0, y: 0.0 }
    }

    /// El escritorio de Rolo: 27" vertical a la izquierda y 32" (31,5) horizontal a la derecha, 4K.
    fn rolo() -> Vec<Pantalla> {
        let mut ps = vec![
            pantalla("27", -2160, -1230, 2160, 3840, 27.0),
            pantalla("32", 0, 0, 3840, 2160, 31.5),
        ];
        acomodar(&mut ps);
        ps
    }

    #[test]
    fn medidas_reales() {
        let ps = rolo();
        assert!((ps[0].ancho() - 336.2).abs() < 0.1 && (ps[0].alto() - 597.7).abs() < 0.1);
        assert!((ps[1].ancho() - 697.3).abs() < 0.1 && (ps[1].alto() - 392.2).abs() < 0.1);
        assert!((ps[1].mm_por_px() / ps[0].mm_por_px() - 31.5 / 27.0).abs() < 1e-9);
    }

    /// Contra lo que publica el fabricante del panel, no contra nuestras cuentas.
    #[test]
    fn coincide_con_la_ficha_del_fabricante() {
        // ASUS PA279CDV: 589,97 × 332,93 mm. ASUS XG32UCWMG: 696,6 × 391,8 mm.
        let pro = pantalla("pro", 0, 0, 2160, 3840, 26.7);
        let rog = pantalla("rog", 0, 0, 3840, 2160, 31.5);
        for (medida, ficha) in
            [(pro.ancho(), 332.93), (pro.alto(), 589.97), (rog.ancho(), 696.6), (rog.alto(), 391.8)]
        {
            // La diagonal se anota con un decimal: hasta 0,05 pulgadas de diferencia, 0,2 %.
            assert!((medida / ficha - 1.0).abs() < 0.003, "{medida:.1} contra {ficha}");
        }
        // Con los bordes de arriba parejos, el centro del ROG cae a 195,9 mm, que en el otro es la fila
        // 3840 × 195,9 / 589,97 = 1275.
        let (mut izq, mut der) = (pro, rog);
        izq.px.x = -2160;
        (izq.x, der.x) = (-izq.ancho(), 0.0);
        let Paso::A(_, y) = mover(&[izq, der], (1, 1080), (-3, 1080), false) else { panic!() };
        assert!((y - 1275).abs() <= 5, "fila {y}");
    }

    #[test]
    fn cruza_a_la_misma_altura_en_todo_el_borde() {
        let mut ps = rolo();
        // El de 32 empieza 80 mm por debajo del borde superior del de 27.
        ps[1].y = ps[0].y + 80.0;
        for y in [0, 1, 500, 1080, 2000, 2159] {
            let Paso::A(x2, y2) = mover(&ps, (2, y), (-5, y), false) else {
                panic!("no cruzó en {y}")
            };
            assert!(ps[0].px.contiene((x2, y2)));
            assert!((ps[0].a_mm((x2, y2)).1 - ps[1].a_mm((2, y)).1).abs() < 0.2, "altura en {y}");
            assert!(x2 > -12, "aparece junto al borde: {x2}");
            // Y de vuelta, al mismo lugar.
            let Paso::A(x3, y3) = mover(&ps, (-1, y2), (3, y2), false) else {
                panic!("no volvió")
            };
            assert!(ps[1].px.contiene((x3, y3)) && (y3 - y).abs() <= 1, "{y} volvió a {y3}");
        }
    }

    #[test]
    fn sin_pantalla_al_lado() {
        let mut ps = rolo();
        ps[1].y = ps[0].y + 80.0;
        // Arriba del todo del de 27, a la derecha no hay nada: se queda, pero sigue bajando y subiendo.
        assert_eq!(mover(&ps, (-1, -1200), (9, -1190), false), Paso::A(-1, -1190));
        // Con el salto encendido, va al punto más cercano.
        assert_eq!(mover(&ps, (-1, -1000), (9, -1000), true), Paso::A(8, 0));
        // El borde del escritorio es cosa de Windows.
        assert_eq!(mover(&ps, (3839, 50), (3850, 50), false), Paso::Libre);
        assert_eq!(mover(&ps, (3839, 50), (3850, 50), true), Paso::Libre);
        assert_eq!(mover(&ps, (100, 100), (200, 200), false), Paso::Libre);
        assert_eq!(mover(&ps, (9000, 9000), (0, 0), false), Paso::Libre);
    }

    /// Mueve el cursor como lo haría Windows, de a un paso, y cuenta dónde queda.
    fn andar(ps: &[Pantalla], mut en: (i32, i32), paso: (i32, i32), veces: usize) -> (i32, i32) {
        for _ in 0..veces {
            let hacia = (en.0 + paso.0, en.1 + paso.1);
            en = match mover(ps, en, hacia, true) {
                Paso::A(x, y) => (x, y),
                Paso::Libre => ps.iter().find(|p| p.px.contiene(en)).unwrap().px.acotar(hacia),
            };
        }
        en
    }

    #[test]
    fn con_el_salto_las_esquinas_frenan() {
        let mut ps = rolo();
        ps[1].y = ps[0].y + 80.0;
        // A la equis del vertical, despacio o de un tirón, y toque antes el costado o el borde de arriba.
        for paso in [(3, -3), (40, -60), (60, -30), (200, -300), (900, -900)] {
            for x in [-1500, -700, -200] {
                assert_eq!(andar(&ps, (x, -900), paso, 600), (-1, -1230), "{paso:?} desde {x}");
            }
        }
        // Ya en la esquina, seguir empujando no lo saca de ahí.
        assert_eq!(andar(&ps, (-1, -1230), (50, 0), 20), (-1, -1230));
        // Más abajo salta, venga de la esquina o de adentro.
        let (x, _) = andar(&ps, (-1, -1230), (4, 10), 12);
        assert!(x >= 0, "bajando desde la esquina salta: {x}");
        assert!(matches!(mover(&ps, (-1, -1100), (9, -1100), true), Paso::A(8, 0)));
        // En las otras esquinas, igual. Y donde hay pantalla al lado, la esquina no frena.
        assert_eq!(andar(&ps, (-300, 2300), (50, 50), 100), (-1, 2609));
        assert!(andar(&ps, (20, 0), (-5, -2), 6).0 < 0 && andar(&ps, (20, 2159), (-5, 2), 6).0 < 0);
    }

    #[test]
    fn cruza_aunque_windows_no_tenga_vecino_ahi() {
        // En Windows apenas comparten una punta; en la mesa están parejos.
        let mut ps = vec![
            pantalla("a", 0, 0, 1920, 1080, 24.0),
            pantalla("b", 1920, 1000, 1920, 1080, 24.0),
        ];
        acomodar(&mut ps);
        ps[1].y = ps[0].y;
        assert_eq!(mover(&ps, (1919, 10), (1925, 10), false), Paso::A(1925, 1010));
    }

    #[test]
    fn arriba_y_abajo() {
        let mut ps =
            vec![pantalla("a", 0, 0, 3840, 2160, 32.0), pantalla("b", 960, 2160, 1920, 1080, 14.0)];
        acomodar(&mut ps);
        assert!((ps[1].y - ps[0].abajo()).abs() < 1e-9);
        let Paso::A(x, y) = mover(&ps, (1920, 2159), (1920, 2162), false) else { panic!() };
        assert!((x - 1920).abs() <= 1 && (2160..2165).contains(&y));
        // Las esquinas del grande no tienen nada abajo.
        assert_eq!(mover(&ps, (10, 2159), (10, 2165), false), Paso::A(10, 2159));
    }

    #[test]
    fn el_movimiento_rapido_no_se_pierde() {
        let ps = rolo();
        let Paso::A(x, y) = mover(&ps, (300, 1000), (-9000, 1000), false) else { panic!() };
        assert_eq!(x, -2160);
        assert!(ps[0].px.contiene((x, y)));
        assert_eq!(mover(&ps, (300, 1000), (i32::MIN, 1000), false), Paso::A(x, y));
    }

    #[test]
    fn el_del_medio_recibe_antes_que_el_de_atras() {
        let mut ps = vec![
            pantalla("c", 3840, 0, 1920, 1080, 24.0),
            pantalla("a", 0, 0, 1920, 1080, 24.0),
            pantalla("b", 1920, 0, 1920, 1080, 27.0),
        ];
        acomodar(&mut ps);
        let Paso::A(x, _) = mover(&ps, (1919, 500), (1930, 500), false) else { panic!() };
        assert!((1920..3840).contains(&x));
    }

    #[test]
    fn cambiar_el_tamano_no_los_separa() {
        let mut ps = rolo();
        cambiar_diagonal(&mut ps, 0, 24.0);
        assert!((ps[0].derecha() - ps[1].x).abs() < 1e-9);
        cambiar_diagonal(&mut ps, 1, 43.0);
        assert!((ps[0].derecha() - ps[1].x).abs() < 1e-9 && !se_pisan(&ps[0], &ps[1]));
        cambiar_diagonal(&mut ps, 1, 9999.0);
        assert_eq!(ps[1].diagonal, DIAGONAL_MAXIMA);
    }

    #[test]
    fn al_soltarlo_encima_se_acomoda_al_lado() {
        let mut ps = rolo();
        (ps[0].x, ps[0].y) = (ps[1].x + 10.0, ps[1].y);
        asentar(&mut ps, 0);
        assert!(!se_pisan(&ps[0], &ps[1]));
        // Lejos, vuelve a tocar.
        (ps[0].x, ps[0].y) = (-5000.0, -5000.0);
        asentar(&mut ps, 0);
        assert!((ps[0].derecha() - ps[1].x).abs() < 1e-9 || (ps[0].abajo() - ps[1].y).abs() < 1e-9);
    }

    #[test]
    fn contacto_en_pantallas_muy_angostas() {
        let mut ps = [pantalla("a", 0, 0, 1920, 160, 5.0), pantalla("b", 1920, 0, 1920, 160, 5.0)];
        ps[1].x = ps[0].derecha() + 0.5;
        ps[1].y = 2.0;
        asentar(&mut ps, 1);
        assert_eq!((ps[1].x, ps[1].y), (ps[0].derecha(), ps[0].y));
    }

    #[test]
    fn iman() {
        let mut ps = rolo();
        ps[0].y = ps[1].y + 4.0;
        imantar(&mut ps, 0, 6.0);
        assert_eq!(ps[0].y, ps[1].y);
        ps[0].y = ps[1].y + 40.0;
        imantar(&mut ps, 0, 6.0);
        assert_eq!(ps[0].y, ps[1].y + 40.0);
    }

    /// Dos de 27" con una de 14" en el medio, centrada, y las tres parejas para Windows.
    fn con_una_chica_en_el_medio() -> Vec<Pantalla> {
        let mut ps = vec![
            pantalla("a", 0, 0, 3840, 2160, 27.0),
            pantalla("b", 3840, 0, 3840, 2160, 14.0),
            pantalla("c", 7680, 0, 3840, 2160, 27.0),
        ];
        acomodar(&mut ps);
        ps
    }

    #[test]
    fn no_atraviesa_el_hueco_sobre_la_del_medio() {
        let ps = con_una_chica_en_el_medio();
        for y in [100, 2100] {
            assert_eq!(mover(&ps, (3839, y), (3845, y), false), Paso::A(3839, y), "de a, en {y}");
            assert_eq!(mover(&ps, (7680, y), (7674, y), false), Paso::A(7680, y), "de c, en {y}");
        }
        // Con el salto, va a la más cercana, que es la del medio.
        for y in [150, 2000] {
            let Paso::A(x, _) = mover(&ps, (3839, y), (3845, y), true) else { panic!() };
            assert!(ps[1].px.contiene((x, y)));
        }
        let Paso::A(x, _) = mover(&ps, (3839, 1080), (3845, 1080), false) else { panic!() };
        assert!(ps[1].px.contiene((x, 1080)));
    }

    #[test]
    fn a_una_suelta_se_llega_igual() {
        // La del medio se llevó arriba de «a», y «c» quedó sola, lejos.
        let mut ps = con_una_chica_en_el_medio();
        (ps[1].x, ps[1].y) = (ps[0].x, ps[0].y - ps[1].alto());
        assert!(!hay_camino(&ps, 0, 2) && hay_camino(&ps, 0, 1));
        let Paso::A(x, y) = mover(&ps, (3839, 1080), (3845, 1080), false) else { panic!() };
        assert!(ps[2].px.contiene((x, y)));
    }

    /// Miles de escritorios al azar, de dos a cinco pantallas, sacudidos como lo haría una persona.
    #[test]
    fn escritorios_al_azar() {
        let mut semilla = 0x9E37_79B9_7F4A_7C15u64;
        let mut azar = |hasta: u64| {
            semilla ^= semilla << 13;
            semilla ^= semilla >> 7;
            semilla ^= semilla << 17;
            semilla % hasta
        };
        const MEDIDAS: [(i32, i32); 6] =
            [(1920, 1080), (2560, 1440), (3840, 2160), (3440, 1440), (1080, 1920), (2160, 3840)];
        for vuelta in 0..3000 {
            let mut ps: Vec<Pantalla> = Vec::new();
            let mut x = 0;
            for i in 0..2 + azar(4) {
                let (ancho, alto) = MEDIDAS[azar(6) as usize];
                let y = if i == 0 { 0 } else { azar(1200) as i32 - 600 };
                ps.push(pantalla(
                    &i.to_string(),
                    x,
                    y,
                    ancho,
                    alto,
                    11.0 + azar(300) as f64 / 10.0,
                ));
                x += ancho;
            }
            acomodar(&mut ps);
            for _ in 0..azar(4) {
                let i = azar(ps.len() as u64) as usize;
                if azar(3) == 0 {
                    cambiar_diagonal(&mut ps, i, 11.0 + azar(300) as f64 / 10.0);
                } else {
                    ps[i].x += azar(1600) as f64 - 800.0;
                    ps[i].y += azar(1200) as f64 - 600.0;
                    asentar(&mut ps, i);
                }
            }
            for (i, a) in ps.iter().enumerate() {
                assert!(!ps[..i].iter().any(|b| se_pisan(a, b)), "encimadas en {vuelta}");
            }
            let mut llega = vec![0u64; ps.len()];
            for (i, a) in ps.iter().enumerate() {
                llega[i] |= 1 << i;
                let p = a.px;
                for n in 0..=60 {
                    let (px, py) = (p.x + (p.ancho - 1) * n / 60, p.y + (p.alto - 1) * n / 60);
                    for (desde, hacia) in [
                        ((p.x, py), (p.x - 4, py)),
                        ((p.derecha() - 1, py), (p.derecha() + 3, py)),
                        ((px, p.y), (px, p.y - 4)),
                        ((px, p.abajo() - 1), (px, p.abajo() + 3)),
                    ] {
                        let Paso::A(x, y) = mover(&ps, desde, hacia, false) else { continue };
                        let j = ps.iter().position(|q| q.px.contiene((x, y)));
                        let j = j.expect("nunca queda afuera de las pantallas");
                        llega[i] |= 1 << j;
                        if j == i {
                            continue;
                        }
                        // Cruza derecho, y sin pasar por arriba de un hueco si hay otro camino.
                        let (de, a_donde) = (a.a_mm(desde), ps[j].a_mm((x, y)));
                        let (dx, dy) = ((a_donde.0 - de.0).abs(), (a_donde.1 - de.1).abs());
                        let margen = TOLERANCIA + 1.0;
                        assert!(dx.min(dy) <= margen, "torcido en {vuelta}: {de:?} {a_donde:?}");
                        assert!(
                            se_tocan(a, &ps[j]) || !hay_camino(&ps, i, j),
                            "saltó un hueco en {vuelta}"
                        );
                    }
                }
            }
            // Con el salto, por algún lado del borde se sale siempre: las esquinas nunca lo tapan todo.
            for (i, a) in ps.iter().enumerate() {
                let (p, medio) = (a.px, (a.px.x + a.px.ancho / 2, a.px.y + a.px.alto / 2));
                let sale = [
                    ((p.x, medio.1), (p.x - 4, medio.1)),
                    ((p.derecha() - 1, medio.1), (p.derecha() + 3, medio.1)),
                    ((medio.0, p.y), (medio.0, p.y - 4)),
                    ((medio.0, p.abajo() - 1), (medio.0, p.abajo() + 3)),
                ];
                let sale = sale.into_iter().any(|(desde, hacia)| {
                    matches!(mover(&ps, desde, hacia, true), Paso::A(x, y) if !p.contiene((x, y)))
                });
                assert!(sale, "de {i} no se sale con el salto: {vuelta}");
            }
            // De cualquiera se llega a todas las que tienen camino.
            for _ in 0..ps.len() {
                for i in 0..ps.len() {
                    let suma = (0..ps.len()).filter(|j| llega[i] >> j & 1 == 1);
                    llega[i] = suma.fold(llega[i], |t, j| t | llega[j]);
                }
            }
            for (i, llega) in llega.iter().enumerate() {
                for j in (0..ps.len()).filter(|&j| hay_camino(&ps, i, j)) {
                    assert!(llega >> j & 1 == 1, "de {i} a {j} no llega: {vuelta}");
                }
            }
        }
    }
}
