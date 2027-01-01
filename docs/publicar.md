# Publicar una versión

Mausi se baja de tres lugares: GitHub, la [Microsoft Store](https://apps.microsoft.com/detail/9PMVHH9ML7RH) y WinGet. Una versión está terminada cuando los tres la tienen.

**Nada se publica sin el visto bueno de quien mantiene Mausi, después de probar ese mismo archivo.**

## 1. Prepararla, en una rama `vX.Y.Z`

- Subir el número en `Cargo.toml` y en `Cargo.lock`.
- Escribir las novedades para la Store en la última sección de las fichas en [español](../tienda/ficha/es.md) y en [inglés](../tienda/ficha/en.md).
- `tools/compilar.sh` y `tools/probar.sh`. Las pruebas de GitHub también tienen que pasar.
- Entregar `dist/Instalar-Mausi-X.Y.Z.exe` para que se pruebe en una PC real.

## 2. GitHub

- Integrar la rama en `main` y subir la etiqueta: `git push origin refs/tags/vX.Y.Z`. El trabajo **Publicar** deja un borrador.
- Comprobar que los archivos del borrador sean idénticos a los que se probaron, escribir las novedades en los dos idiomas y publicarlo.
- Actualizar la versión y los enlaces en los dos README.

## 3. Microsoft Store

- Correr **Tienda** en `main`, armar el borrador y mandarlo. [Paso a paso](tienda.md#cada-versión-nueva).

## 4. WinGet

- Mandar a [winget-pkgs](https://github.com/microsoft/winget-pkgs) la ficha de `Centeran.Mausi` con la versión, la dirección, el SHA-256 y la fecha nuevos. Antes, probar en un Windows descartable que actualice desde la versión anterior, instale de cero y desinstale.

## 5. Comprobar que los tres estén al día

- GitHub: `gh release view -R reiterstahl/mausi`
- Store: `gh workflow run subir-tienda.yml --ref main -f modo=comprobar`
- WinGet: `winget show Centeran.Mausi`
