# Security

**English** · [Español](#seguridad)

Found a way to abuse Mouser? Please [report it in private](https://github.com/reiterstahl/mouser/security/advisories/new) and not in a public issue, so it can be fixed before it is known. It helps to include the Mouser version, your Windows version and the steps.

Fixes go into the newest version, so please check that it still happens there. You can see your version in the file's properties, under Details.

Mouser sees mouse movements in order to correct them. It doesn't store them, never connects to the Internet, doesn't watch the keyboard and doesn't ask for administrator rights.

## Checking a download

GitHub builds the published `mouser.exe` from this repository and keeps a public record of it. To check Mouser 0.4.0 or later, use an up-to-date [GitHub CLI](https://cli.github.com):

```
gh attestation verify mouser.exe --repo reiterstahl/mouser
```

You can also build it yourself: the same code always gives the same file. `tools/compilar.sh` leaves it in `dist`, and its SHA-256 should match the one on the release page.

---

## Seguridad

¿Encontraste una forma de aprovecharse de Mouser? [Avisanos en privado](https://github.com/reiterstahl/mouser/security/advisories/new) y no en un issue público, así se corrige antes de que se conozca. Ayuda incluir la versión de Mouser, la de Windows y los pasos.

Las correcciones salen en la versión más nueva, así que comprobá que ahí siga pasando. Tu versión aparece en las propiedades del archivo, en Detalles.

Mouser ve los movimientos del mouse para corregirlos. No los guarda, nunca se conecta a Internet, no mira el teclado y no pide permisos de administrador.

### Comprobar una descarga

GitHub compila el `mouser.exe` publicado desde este repositorio y deja constancia pública. Para comprobar Mouser 0.4.0 o posterior, usá la [herramienta de GitHub](https://cli.github.com) actualizada:

```
gh attestation verify mouser.exe --repo reiterstahl/mouser
```

También podés compilarlo vos: el mismo código da siempre el mismo archivo. `tools/compilar.sh` lo deja en `dist`, y su SHA-256 tiene que coincidir con el de la página de la versión.
