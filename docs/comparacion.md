# Mausi y LittleBigMouse

[English](comparison.md) · **Español**

[LittleBigMouse](https://github.com/mgth/LittleBigMouse) y Mausi resuelven el mismo problema: que el cursor cruce entre monitores a la altura real, y no donde lo dejan los píxeles. Los dos son gratuitos y de código abierto, con licencia GPL-3.0.

LittleBigMouse existe desde 2015 y lo usa muchísima más gente. Mausi nació en diciembre de 2026 y hace una sola cosa. Esta comparación la escribimos quienes hacemos Mausi, así que contamos también lo que el otro hace mejor y lo que no medimos.

## Cuál elegir

- **Mausi**, si querés que el cursor cruce derecho y olvidarte.
- **LittleBigMouse**, si además querés resistencia en los bordes, dar la vuelta de la última pantalla a la primera, excluir programas, manejar el brillo y el color de los monitores, o si usás Linux.

La 0.5.0 que medimos todavía se llamaba Mouser: es este mismo programa, antes de cambiar de nombre.

## Qué hace cada uno

| | Mausi 0.5.0 | LittleBigMouse 5.6.0 |
|---|---|---|
| Cruzar a la misma altura física | Sí | Sí |
| Acomodar arrastrando, con el tamaño que informa cada monitor | Sí | Sí |
| Corregir el tamaño a mano | La diagonal | El ancho, el alto y los bordes |
| Ayuda para emparejar | Línea guía que atraviesa las pantallas | Reglas en los bordes de cada pantalla |
| Recordar el acomodo de cada conjunto de monitores | Sí | Sí |
| Juegos | Se aparta si encierran o esconden el cursor | Lista de programas excluidos |
| Atajo de teclado | Pausa y reactiva | De rescate: se mantiene apretado, y se puede cambiar |
| Con una ventana de administrador al frente | Solo si se abre como administrador | Igual, con una opción para arrancar siempre así |
| Resistencia en los bordes, por tramos | No | Sí |
| Dar la vuelta de la última pantalla a la primera | No | Sí |
| Brillo y color de los monitores | No | Sí |
| Linux | No | Sí, experimental |
| Idiomas de la interfaz | Español e inglés | Inglés |

## Cuánto pesa

Medido el 30 de diciembre de 2026 en la misma máquina, un Windows Server 2025 de GitHub, en tres vueltas.

| | Mausi 0.5.0 | LittleBigMouse 5.6.0 |
|---|---:|---:|
| Descarga | 0,5 MB | 26,7 MB |
| Instalado | 4 archivos, 0,7 MB | 152 archivos, 87 MB |
| Necesita aparte | Nada | .NET 10 |
| Memoria con la ventana abierta | 11 MB | 156 a 164 MB |
| Memoria con la ventana cerrada | 1,9 MB | 157 a 162 MB |

Es memoria privada. **El motor de LittleBigMouse es tan liviano como Mausi: 1,7 MB.** Lo demás es su panel, que tiene que seguir abierto junto al reloj para que funcione.

Con una tarjeta de video dedicada los números cambian. En nuestra PC de prueba, Mausi usa 5,4 MB en segundo plano y 66 MB con la ventana abierta. Ahí no medimos LittleBigMouse.

Con el mouse quieto, el procesador que usa cada uno es insignificante.

## Instalación y conexiones

| | Mausi 0.5.0 | LittleBigMouse 5.6.0 |
|---|---|---|
| Instalador | Opcional, para tu usuario | Para toda la PC, con permisos de administrador |
| WinGet | Todavía no | Sí |
| Firma digital | Solo en la Microsoft Store, desde la 1.0.0 | No |
| Constancia pública de que el archivo sale del código | Sí | No la encontramos |
| Conexiones a Internet | Ninguna | Busca versiones nuevas en GitHub. Se puede apagar |
| Estadísticas de uso | No junta | No junta |

## Lo que no comparamos

- **La precisión de los cruces, la demora y el procesador al mover el mouse.** La máquina de prueba tiene un solo monitor, así que no hay cruces que medir. No tenemos ningún motivo para decir que uno cruza mejor que el otro.
- **Juegos, tres monitores o más, notebooks con dock y escritorio remoto.** En eso LittleBigMouse lleva años de casos reales, y Mausi casi ninguno.

## Si vas a probar los dos

No los uses a la vez: los dos mueven el cursor. Además traen el mismo atajo, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Mayús</kbd>+<kbd>M</kbd>.

## De dónde salen los datos

Del [código](https://github.com/mgth/LittleBigMouse/tree/v5.6.0), la [documentación](https://littlebigmouse.mgth.fr/docs/) y la [política de privacidad](https://github.com/mgth/LittleBigMouse/blob/master/PRIVACY.md) de LittleBigMouse, y del código de Mausi.

¿Algo está mal o quedó viejo? [Avisanos](https://github.com/reiterstahl/mausi/issues) y lo corregimos.
