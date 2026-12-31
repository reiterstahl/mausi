<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="arte/mausi-animado-fondo-oscuro.svg">
  <img src="arte/mausi-animado.svg" width="360" alt="Mausi">
</picture>

**Cruzá derecho. Aparecé derecho.**

Una app mínima para Windows con una sola obsesión: que el cursor pase de un monitor a otro *a la misma altura*.

[![Rust](https://img.shields.io/badge/Rust-2024-FF4F2E?style=flat-square&labelColor=343840&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Windows 10 o posterior](https://img.shields.io/badge/Windows-10%20%7C%2011-FF4F2E?style=flat-square&labelColor=343840)](https://github.com/reiterstahl/mausi/releases/latest)
[![Win32](https://img.shields.io/badge/API-Win32-FF4F2E?style=flat-square&labelColor=343840)](https://github.com/microsoft/windows-rs)
[![Direct2D](https://img.shields.io/badge/Dibujo-Direct2D-FF4F2E?style=flat-square&labelColor=343840)](https://learn.microsoft.com/windows/win32/direct2d/direct2d-portal)
[![Última versión](https://img.shields.io/github/v/release/reiterstahl/mausi?style=flat-square&label=Versi%C3%B3n&color=FF4F2E&labelColor=343840)](https://github.com/reiterstahl/mausi/releases/latest)
[![Licencia GPL-3.0](https://img.shields.io/badge/Licencia-GPL--3.0-FF4F2E?style=flat-square&labelColor=343840)](LICENSE)

De la familia de **[Zas](https://github.com/reiterstahl/zas)**, el visor de imágenes, y **[Pidi](https://github.com/reiterstahl/pidi)**, el lector de PDF.

<a href="https://apps.microsoft.com/detail/9PMVHH9ML7RH">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://get.microsoft.com/images/es%20light.svg">
    <img src="https://get.microsoft.com/images/es%20dark.svg" width="180" alt="Descargar desde Microsoft Store">
  </picture>
</a>

**[⬇ Descargar Mausi 1.0.0 para Windows (470 KB)](https://github.com/reiterstahl/mausi/releases/download/v1.0.0/Instalar-Mausi-1.0.0.exe)**

O [solo `mausi.exe`](https://github.com/reiterstahl/mausi/releases/download/v1.0.0/mausi.exe), sin instalar nada.

[Todas las versiones](https://github.com/reiterstahl/mausi/releases)

[English](README.md) · **Español**

</div>

![A la izquierda, Windows: el cursor cruza de un monitor a otro y aparece 52 mm más abajo. A la derecha, Mausi: cruza en línea recta](docs/img/cruce.svg)

<div align="center"><sub>A escala: un monitor de 27″ en vertical y uno de 31,5″ en horizontal, los dos 4K, emparejados en Windows por la esquina de abajo del horizontal.</sub></div>

## El problema

Vas con el mouse por la parte de arriba de un monitor, pasás al de al lado y el cursor aparece más abajo. O más arriba. Y lo perdés de vista.

Pasa porque **Windows acomoda los monitores en píxeles, y un píxel no mide lo mismo en todos**. En uno 4K de 31,5″ es un 17 % más grande que en uno 4K de 27″. Si los emparejás abajo, quedan corridos arriba; si los emparejás arriba, quedan corridos abajo. Ningún acomodo de Windows lo resuelve en todo el borde.

Mausi los acomoda en milímetros, como están en tu mesa.

![Ventana de Mausi, con un monitor en vertical y otro en horizontal](docs/img/mausi.png)

<div align="center"><sub>Dos monitores que se venden como de 27″ y 32″. Mausi usa lo que mide el panel de verdad.</sub></div>

## La regla

**Si no ayuda a cruzar derecho, queda afuera.**

- Un solo archivo. El instalador es opcional, no hay cuentas ni nada que configurar más allá de tus pantallas.
- Se queda junto al reloj y no hace nada hasta que movés el mouse.
- No se conecta a Internet.

## Cómo se usa

1. **Abrí Mausi.** Reconoce los monitores, su resolución y su diagonal. Si alguna diagonal no coincide, corregila.
2. **Arrastrá las pantallas** hasta dejarlas como están en tu mesa.
3. **Tocá «Ajustar con la línea guía».** Una línea atraviesa todas las pantallas a la altura del mouse. Si se corta al pasar de una a otra, corregila con <kbd>↑</kbd> y <kbd>↓</kbd> hasta que siga derecho, y guardá con <kbd>Enter</kbd>.
4. **Marcá «Iniciar con Windows»** y olvidate.

La versión está al lado del logo, y en el menú del icono junto al reloj.

## Características

- **Misma altura en todo el borde**, no solo en un punto. También entre monitores puestos uno arriba del otro.
- **Medidas reales:** lee el tamaño que informa cada monitor, y se puede corregir de a una décima de pulgada.
- **Línea guía:** para emparejar a ojo, sin regla ni cinta métrica. Las rayas cada 5 cm muestran además si las diagonales están bien.
- **Cruza donde Windows no deja:** si en tu mesa hay una pantalla al lado, se puede pasar, aunque en el acomodo de Windows ahí no se toquen.
- **Bordes sin pantalla al lado:** el cursor se queda, aunque más lejos haya otra. Es cómodo para agarrar una barra de desplazamiento. Si preferís, puede saltar a la pantalla más cercana. Aun así, en las esquinas se queda, para que llegues a la equis de un tirón; un poco más abajo, salta.
- **Varios escritorios:** recuerda un acomodo para cada conjunto de monitores, y otro si girás alguno. Al enchufarlos vuelve el que corresponde.
- **No molesta a los juegos:** si encierran o esconden el cursor, Mausi no interviene.
- **Dedo, lápiz y escritorio remoto** quedan como siempre.
- **En español o en inglés**, según Windows. Se puede elegir otro con clic derecho en el icono junto al reloj.
- **Pausa** desde el icono junto al reloj, o con <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>M</kbd> sin tocar el mouse.

## Cuánto ocupa

Medido con la 0.5.0, en una PC con Windows 11, una GeForce RTX 4070 Ti SUPER y dos monitores 4K:

| | Memoria privada | Procesador |
|---|---:|---:|
| **En segundo plano, mouse quieto** | **5,4 MB** | **0 %** |
| En segundo plano, moviendo el mouse sin parar | 5,4 MB | 0,1 % |
| Con la ventana abierta | 66 MB | |

Casi todo lo que ocupa la ventana es el controlador de la tarjeta gráfica. Al cerrarla, Mausi sigue en un proceso nuevo que no lo carga, y vuelve a los 5,4 MB. El anterior no se va hasta que el nuevo confirma que ya está trabajando.

## Estado

**Versión 1.0.0**, para Windows 10 o posterior de 64 bits. Se usó en una PC con dos monitores 4K, de 27″ y 31,5″, y en Wine.

Por ahora:

- **La descarga de GitHub no tiene firma digital**, así que SmartScreen puede mostrar una advertencia: «Más información» y después «Ejecutar de todas formas». La de la [Microsoft Store](https://apps.microsoft.com/detail/9PMVHH9ML7RH) la firma Microsoft.
- **Con una ventana de administrador al frente**, como el Administrador de tareas, el cursor cruza como siempre: Windows no les muestra el mouse a los programas comunes. Se evita abriendo Mausi también como administrador.

**Para actualizarlo,** si vino de la Microsoft Store no hay que hacer nada: se encarga ella. Si no, abrí el instalador nuevo: cierra Mausi, lo reemplaza y lo vuelve a abrir. Si usás el archivo suelto, salí desde el icono y reemplazalo. En los dos casos se conserva tu acomodo.

**Para sacarlo,** usá la Configuración de Windows, en Aplicaciones. Si usás el archivo suelto, desmarcá «Iniciar con Windows», salí desde el icono y borrá `mausi.exe` y la carpeta `%APPDATA%\Centeran\Mausi`.

**¿Y LittleBigMouse,** el programa más conocido para esto? [Acá está qué hace cada uno y cuánto pesa](docs/comparacion.md).

**¿Usabas Mouser?** Es este mismo programa: hasta la 0.6.0 se llamó así. El instalador de Mausi desinstala Mouser y conserva tu acomodo y el inicio con Windows. Si usás el archivo suelto, abrí `mausi.exe` una vez, y ya podés borrar `mouser.exe`.

[El otro Mouser](https://github.com/TomBadash/Mouser), que configura los botones de los mouse Logitech, es otro programa. Mausi no toca nada suyo.

## Controles

| Acción | Teclado | Mouse |
|---|---|---|
| Elegir otra pantalla | <kbd>Tab</kbd> | Clic |
| Moverla | <kbd>←</kbd> <kbd>→</kbd> <kbd>↑</kbd> <kbd>↓</kbd>, de a 1 mm | Arrastrarla, o los botones con flechas |
| Moverla de a 1 cm | <kbd>Mayús</kbd>+flechas | |
| Cambiar la diagonal | Escribir el número y <kbd>Enter</kbd> | Botones <kbd>−</kbd> y <kbd>+</kbd> |
| Esconder la ventana | <kbd>Esc</kbd> | Cerrarla |
| Volver a abrirla | | Clic en el icono junto al reloj |
| Pausar y reactivar, desde cualquier programa | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>M</kbd> | Clic derecho en el icono |
| Iniciar con Windows, cambiar el idioma o salir | | Clic derecho en el icono |

**En la línea guía:**

| Acción | Teclado | Mouse |
|---|---|---|
| Elegir a qué altura mirar | | Moverlo |
| Correr la línea de la pantalla elegida, de a 1 mm | <kbd>↑</kbd> <kbd>↓</kbd> | Rueda |
| Correrla de a 0,2 mm | <kbd>Mayús</kbd>+<kbd>↑</kbd> <kbd>↓</kbd> | <kbd>Mayús</kbd>+rueda |
| Elegir otra pantalla | <kbd>Tab</kbd> | |
| Guardar / cancelar | <kbd>Enter</kbd> / <kbd>Esc</kbd> | |

## Cómo funciona

1. **Todo pasa a milímetros.** Con la resolución y la diagonal se sabe cuánto mide un píxel en cada monitor. El acomodo guarda dónde está cada uno en tu mesa.
2. **Mira cada movimiento antes que Windows.** Si el cursor sigue en el mismo monitor, no toca nada.
3. **Si va a cruzar, calcula a dónde.** Busca qué pantalla hay de ese lado a esa altura y pone el cursor en el punto que le corresponde. Lo que venía de envión lo conserva.
4. **Nunca hace esperar al mouse.** Eso corre en un hilo propio, aparte de la ventana y sin consultar nada en disco.
5. **En pausa, o con un solo monitor, deja de mirar.** Quita el enganche del todo.
6. **Se vuelve a enganchar** al desbloquear la sesión, al salir de la suspensión y al cambiar los monitores. Cada 10 segundos comprueba además que Windows no lo haya desenganchado. Si no puede funcionar, lo dice y sigue intentando.

## Seguridad y privacidad

- Ve los movimientos del mouse porque los necesita para corregirlos. No los guarda ni los manda a ningún lado.
- **No mira el teclado**, salvo las teclas que apretás en su propia ventana. Para el atajo de pausa, es Windows quien le avisa.
- No hace ninguna conexión, tampoco para buscar versiones nuevas.
- No pide permisos de administrador.
- **Se puede comprobar de dónde sale:** GitHub compila el `.exe` desde este código y deja constancia pública, y el mismo código da siempre el mismo archivo. [Cómo comprobarlo](SECURITY.md#comprobar-una-descarga).
- Las bibliotecas para dibujar las carga solo desde la carpeta de Windows, no desde la carpeta donde lo pongas.
- Lo único que escribe es `%APPDATA%\Centeran\Mausi\mausi.ini`, un texto que podés leer, y el inicio con Windows si lo activás. El instalador agrega la carpeta del programa, el acceso en el menú Inicio y su lugar en Aplicaciones, y saca todo al desinstalar.

¿Encontraste un problema de seguridad? [Avisanos en privado](SECURITY.md#seguridad).

## Cómo lo probamos

Cada cambio pasa por [estas pruebas en GitHub](https://github.com/reiterstahl/mausi/actions/workflows/pruebas.yml), en Wine y en un Windows real.

La prueba arma dos monitores 4K virtuales, uno de 27″ en vertical y uno de 31,5″ en horizontal. Mueve el mouse de uno a otro en 25 alturas, ida y vuelta, y mide dónde aparece:

| 50 cruces | A distinta altura | Peor diferencia |
|---|---:|---:|
| Mausi en pausa | 42 | 85 mm |
| **Mausi activo** | **0** | **0,08 mm** |

| Prueba | Qué comprueba | Resultado |
|---|---|---|
| Medidas | El tamaño que calcula para dos monitores ASUS, contra el que publica el fabricante | Coincide, con menos de 0,3 % de diferencia |
| Cálculo | Cruces hacia los cuatro lados, esquinas, movimientos bruscos, tres monitores, tamaños mal informados, configuración dañada | Pasa |
| Escritorios al azar | 3.000, de dos a cinco pantallas de tamaños distintos: siempre cruza derecho, no salta huecos y ninguna pantalla queda inalcanzable | Pasa |
| Fallas a propósito | Windows rechaza el enganche o lo quita sin avisar, no se puede guardar, el relevo no arranca | Se recupera, en Wine |
| Con el botón apretado | Los mismos 50 cruces, como al arrastrar una ventana | Pasa en Wine |
| Salto y esquinas | Tres tirones hacia la equis del monitor vertical, y después bajar empujando al otro | Pasa en Wine: se queda en la equis y más abajo salta |
| Cursor encerrado | Un programa lo encierra en un monitor, como hacen los juegos, y Mausi lo respeta | Pasa en Wine. Falta con juegos reales |
| Idiomas | Se cambia desde el menú, se recuerda, y la diagonal acepta punto y coma | Pasa en Wine |
| Sesión | Pausar y reactivar muy rápido, y desbloquear con la línea guía abierta | Pasa en Wine |
| Monitor desenchufado | Al volver, vuelve su acomodo | Pasa en Wine |
| Como una persona | Escribe diagonales, arrastra pantallas, usa la línea guía, guarda y cancela, esconde la ventana y la vuelve a abrir | Pasa en Wine |
| Cerrar y reabrir la ventana | Sigue un solo Mausi en segundo plano, con el mismo acomodo | Pasa en Wine y en Windows |
| Instalador | Reemplaza a la 0.4.0 y a la 0.6.0, cuando se llamaba Mouser, actualiza con Mausi abierto, se desinstala sin dejar nada y no toca el otro Mouser | Pasa en Windows |
| Windows de verdad | Los 50 cruces entre dos monitores 4K, de 27″ y 31,5″ | Pasa. Peor diferencia: 0,09 mm |

## Tecnología

| Tecnología | Para qué |
|---|---|
| [Rust](https://www.rust-lang.org) | Todo el programa, compilado a código nativo, sin entorno de ejecución ni framework de interfaz |
| [windows-rs](https://github.com/microsoft/windows-rs) | Acceso directo a la API de Windows |
| Win32 | Ventana, icono y enganche del mouse |
| Direct2D y DirectWrite | Dibujo de la ventana y de la línea guía |
| EDID | La ficha donde cada monitor informa su modelo y su tamaño |
| Docker, MinGW-w64, Wine y Xorg | Compilar y probar para Windows desde Linux |

## Organización

| Archivo o carpeta | Contenido |
|---|---|
| `src/geometria.rs` | El escritorio en milímetros y a dónde va el cursor al cruzar |
| `src/gancho.rs` | Mira el mouse y corrige los cruces |
| `src/edid.rs`, `src/monitores.rs` | Qué monitores hay y cuánto miden |
| `src/config.rs` | Lo que Mausi recuerda |
| `src/idioma.rs` | Todos los textos, en español y en inglés |
| `src/ventana.rs`, `src/vistas.rs`, `src/pintura.rs` | Ventana, línea guía e icono junto al reloj |
| `src/marca.rs`, `arte` | Logo y animación |
| `examples/probar.rs` | Mueve el mouse y mide dónde aparece, con sus propias cuentas y no con las de Mausi |
| `instalador` | El instalador, hecho con NSIS |
| `tienda`, `src/paquete.rs` | El paquete para la Microsoft Store. [Cómo se arma](docs/tienda.md) |
| `tools` | Compilación, pruebas, iconos y el dibujo de arriba |

El código y sus comentarios están en español.

## Compilar

Solo hacen falta Linux y Docker:

```bash
tools/compilar.sh          # pruebas, clippy y compilación; deja mausi.exe, su instalador y las licencias en dist/
tools/probar.sh            # lo usa en Wine con dos monitores virtuales; guarda capturas en .cache/humo
tools/probar.sh cruces     # una sola parte: cruces, ventana, sistema, aspecto, idiomas, sesion, relevo, fallas, rechazo, sordo o disco
```

## Licencia

Mausi es software libre bajo la [GPL-3.0](LICENSE): podés usarlo, estudiarlo, compartirlo y modificarlo. Si distribuís tu propia versión, tenés que compartir su código con la misma licencia.

Cada versión trae `LICENCIAS.txt`, con las licencias de las bibliotecas que usa.
