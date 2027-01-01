# Mausi en la Microsoft Store

El paquete lleva el mismo `mausi.exe` que el instalador. Mausi se da cuenta de que vino de la Store y cambia solo esto:

| | Con el instalador | Con la Store |
|---|---|---|
| Iniciar con Windows | Una entrada en el registro | Una tarea del paquete. Aparece en Configuración › Aplicaciones › Inicio, y si la persona la apaga ahí, solo ahí se vuelve a encender |
| Acomodo | `%APPDATA%\Centeran\Mausi\mausi.ini` | El mismo archivo, pero adentro del paquete. Windows lo borra al desinstalar |
| Versiones nuevas | Se baja el instalador nuevo | Las instala la Store |

## Decisiones

- **Un solo permiso especial, `runFullTrust`.** Lo necesita cualquier programa de Windows clásico, y Mausi mira el mouse con uno de sus enganches.
- **Viene sin iniciar con Windows.** Lo enciende la persona, igual que con el instalador.
- **Cuando lo abre Windows, se releva enseguida.** La tarea no puede decirle que arranque sin ventana. Para saber que fue Windows, Mausi tiene que cargar bibliotecas que ocupan memoria; entonces abre otro en segundo plano, que no las carga, y se va.
- **Quien viene de Mouser conserva el acomodo.** El paquete puede leer el archivo viejo pero no cambiarlo, así que Mouser queda instalado. Conviene desinstalarlo, pero no molesta: Mausi lo cierra al arrancar, y si Mouser se abre después, se va solo.
- **El paquete se sube sin firmar.** Lo firma Microsoft al aprobarlo. Esa firma no sirve para el instalador de GitHub.

## Armarlo

El trabajo [Tienda](../.github/workflows/tienda.yml) corre con cada PR que toque el paquete, o a mano desde GitHub:

1. Compila igual que para una versión.
2. Arma el paquete y le pasa la revisión previa de Microsoft (Windows App Certification Kit).
3. Lo instala en un Windows descartable, lo usa, mide cuánta memoria ocupa y lo desinstala.
4. Hace las capturas de la ficha: `es-1` a `es-4` y `en-1` a `en-4`. Las ventanas las dibuja [fotos.rs](../examples/fotos.rs), con el código de Mausi y dos o tres monitores de ejemplo.

El paquete queda en el artefacto `paquete-para-la-tienda`, y las capturas, en `capturas`.

**Lo que GitHub no puede probar** es el arranque de verdad, al iniciar la sesión: hay que hacerlo en una máquina virtual, reiniciándola.

## Subirlo la primera vez

1. En Partner Center, reservar el nombre **Mausi**.
2. En **Product identity**, copiar los tres datos a [identidad.json](../tienda/identidad.json): `Package/Identity/Name` en `nombre`, `Package/Identity/Publisher` en `editor` y `Package/Properties/PublisherDisplayName` en `autor`. No son secretos: van adentro de cualquier paquete. Ya están: el nombre quedó reservado el 30 de diciembre de 2026.
3. Correr el trabajo **Tienda** y bajar `paquete-para-la-tienda`.
4. Llenar la ficha de una vez: en Partner Center, **Export listing**. Con ese CSV y las capturas, `python3 tools/ficha-tienda.py exportado.csv capturas mausi-ficha` arma una carpeta con los textos en [español](../tienda/ficha/es.md) y en [inglés](../tienda/ficha/en.md). Se carga con **Import listings › Import folder**.
5. Completar el resto del envío con lo de abajo.

| Dónde | Qué poner |
|---|---|
| Precio | Gratis, en todos los mercados |
| Categoría | Utilities & tools |
| Política de privacidad | `https://github.com/reiterstahl/mausi#security-and-privacy` |
| Sitio web | `https://github.com/reiterstahl/mausi` |
| Contacto de soporte | `https://github.com/reiterstahl/mausi/issues` |
| ¿Accede a información personal? | No |
| Clasificación por edades | Es una utilidad: sin violencia, compras, chat ni contenido de otras personas |

### Por qué usa `runFullTrust`

> Mausi is a native Win32 desktop application written in Rust. runFullTrust is required to run its Win32 process and to correct the cursor position when it crosses between monitors, using a standard low-level mouse hook (WH_MOUSE_LL) and SetCursorPos. It never records mouse movements, doesn't read the keyboard outside its own window, never connects to the internet, never asks for elevation, and installs no services or drivers.

### Notas para quien lo certifica

> Two monitors are needed to see the effect, ideally with different sizes or resolutions. With a single monitor the app opens and works, but there is no edge to cross.
>
> 1. Open Mausi and drag the screens until they match how they sit on the desk.
> 2. Move the mouse from one monitor to the other: the cursor comes out at the same physical height.
> 3. Closing the window keeps Mausi running next to the clock. Right-click its icon to pause it or exit.
>
> No account is needed. Source code: https://github.com/reiterstahl/mausi

## Cada versión nueva

Mausi está [en la Store](https://apps.microsoft.com/detail/9PMVHH9ML7RH) desde el 31 de diciembre de 2026. Las versiones nuevas las manda GitHub con el trabajo [Subir a la tienda](../.github/workflows/subir-tienda.yml), sin ninguna clave: Microsoft confía en el entorno `tienda` de este repositorio, que solo puede usar `main`. Es un paso de [publicar una versión](publicar.md).

1. Escribir las novedades en la última sección de las fichas en [español](../tienda/ficha/es.md) y en [inglés](../tienda/ficha/en.md). Cuentan lo que cambió desde la versión que está **en la Store**, que puede ser más vieja que la de GitHub.
2. Con el número nuevo ya en `main`, correr ahí el trabajo **Tienda** y anotar el número de la corrida:

   ```sh
   gh workflow run tienda.yml --ref main
   gh run list -w tienda.yml -L 3
   ```

3. Armar el borrador, que todavía no se manda, y revisar en el registro el paquete y las novedades:

   ```sh
   gh workflow run subir-tienda.yml --ref main -f modo=borrador -f corrida=NUMERO
   ```

4. Con el visto bueno de quien mantiene Mausi **para esa versión**, mandarlo a Microsoft. Si lo aprueban, se publica solo:

   ```sh
   gh workflow run subir-tienda.yml --ref main -f modo=enviar -f corrida=NUMERO
   ```

5. Seguirlo hasta que diga `Published` con la versión nueva:

   ```sh
   gh workflow run subir-tienda.yml --ref main -f modo=comprobar
   ```

- **Cambia** el paquete, la descripción, las características y las novedades. Salen de los dos archivos y reemplazan lo que haya: si alguien cambió algo a mano en Partner Center, primero hay que pasarlo ahí.
- **Queda igual** lo demás: nombre, descripción corta, términos de búsqueda, capturas, precio, edades y notas para quien certifica. Eso se cambia en Partner Center.
- **Un borrador que armó GitHub no se edita en Partner Center**, porque después no se puede mandar desde acá. Si pasó, se borra ahí y se arma de nuevo.
