<picture>
  <source media="(prefers-color-scheme: dark)" srcset="arte/mouser-animado-fondo-oscuro.svg">
  <img src="arte/mouser-animado.svg" alt="Mouser" width="320">
</picture>

Al pasar de un monitor a otro, el cursor aparece **a la misma altura a la que está en la mesa**.

Windows acomoda los monitores en píxeles. Si uno es de 27″ y el otro de 32″, un píxel no mide lo mismo en
los dos: se los puede emparejar en un punto del borde, pero en el resto el cursor aparece más arriba o más
abajo. Mouser los acomoda en milímetros.

## Uso

1. Abrí `mouser.exe`. Detecta los monitores, su resolución y su diagonal; si alguna no coincide, corregila.
2. Arrastrá las pantallas hasta dejarlas como están en tu mesa.
3. Para dejarlo exacto, **Ajustar con la línea guía**: una línea atraviesa todas las pantallas a la altura
   del mouse. Si se corta en el borde, corregila con ↑ y ↓ o con la rueda. Enter guarda.

Al cerrar la ventana sigue funcionando junto al reloj. Con el botón derecho del icono se pone en pausa, se
elige si arranca con Windows y se sale.

- Donde no hay pantalla al lado, el cursor se queda en el borde. Se puede elegir que salte a la más cercana.
- El acomodo se recuerda por conjunto de monitores, también si se gira alguno.
- Si un juego encierra o esconde el cursor, Mouser no interviene.
- La configuración es un texto: `%APPDATA%\Mouser\mouser.ini`.

**Límite conocido:** con una ventana de administrador al frente, Windows no le muestra el mouse a los
programas comunes. Ahí el cursor cruza como siempre, salvo que Mouser también se abra como administrador.

## Desarrollo

Se compila desde Linux, con Docker:

```sh
tools/compilar.sh            # pruebas, clippy y dist/mouser.exe
tools/probar.sh              # lo usa en Wine con dos monitores 4K virtuales; capturas en .cache/humo
tools/probar.sh cruces       # una sola escena
python3 tools/iconos.py      # rehace los iconos desde arte/
```

| Archivo | Qué hace |
|---|---|
| `src/geometria.rs` | El escritorio en milímetros y a dónde va el cursor al cruzar |
| `src/edid.rs` | Modelo y tamaño que informa cada monitor |
| `src/config.rs` | Lo que se recuerda |
| `src/marca.rs` | Trazos y animación del logo |
| `src/gancho.rs` | Mira el ratón y corrige los cruces, en un hilo propio |
| `src/monitores.rs` | Qué monitores hay enchufados |
| `src/ventana.rs`, `src/vistas.rs`, `src/pintura.rs` | Ventana, línea guía e icono |
