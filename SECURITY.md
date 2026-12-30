# Security

**English** · [Español](#seguridad)

Found a way to abuse Mausi? Please [report it in private](https://github.com/reiterstahl/mausi/security/advisories/new) and not in a public issue, so it can be fixed before it is known. It helps to include the Mausi version, your Windows version and the steps.

Fixes go into the newest version, so please check that it still happens there. You can see your version in the file's properties, under Details.

Mausi sees mouse movements in order to correct them. It doesn't store them, never connects to the Internet, doesn't watch the keyboard and doesn't ask for administrator rights.

## Checking a download

GitHub builds the published `mausi.exe` and its installer from this repository and keeps a public record of it. To check it, use an up-to-date [GitHub CLI](https://cli.github.com):

```
gh attestation verify mausi.exe --repo reiterstahl/mausi
```

The installer is checked the same way, with its own file name. Up to 0.6.0 the program was called Mouser: for 0.4.0 to 0.6.0, use `mouser.exe` and `--repo reiterstahl/mouser`. You can also build both yourself: the same code always gives the same files. `tools/compilar.sh` leaves them in `dist`, and their SHA-256 should match the ones on the release page.

---

## Seguridad

¿Encontraste una forma de aprovecharse de Mausi? [Avisanos en privado](https://github.com/reiterstahl/mausi/security/advisories/new) y no en un issue público, así se corrige antes de que se conozca. Ayuda incluir la versión de Mausi, la de Windows y los pasos.

Las correcciones salen en la versión más nueva, así que comprobá que ahí siga pasando. Tu versión aparece en las propiedades del archivo, en Detalles.

Mausi ve los movimientos del mouse para corregirlos. No los guarda, nunca se conecta a Internet, no mira el teclado y no pide permisos de administrador.

### Comprobar una descarga

GitHub compila el `mausi.exe` publicado y su instalador desde este repositorio y deja constancia pública. Para comprobarlo, usá la [herramienta de GitHub](https://cli.github.com) actualizada:

```
gh attestation verify mausi.exe --repo reiterstahl/mausi
```

El instalador se comprueba igual, con su nombre de archivo. Hasta la 0.6.0 el programa se llamó Mouser: para las versiones 0.4.0 a 0.6.0, usá `mouser.exe` y `--repo reiterstahl/mouser`. También podés compilar los dos vos: el mismo código da siempre los mismos archivos. `tools/compilar.sh` los deja en `dist`, y su SHA-256 tiene que coincidir con el de la página de la versión.
