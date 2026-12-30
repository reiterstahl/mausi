"""Reúne en un archivo las licencias de todo lo que va dentro de Mouser.

`licencias.py [paquete objetivo salida]`; sin nada, las de Windows, dentro de mouser-compilar.
"""

import os
import pathlib
import subprocess
import sys

PAQUETE, OBJETIVO, SALIDA = sys.argv[1:] or ("mouser", "x86_64-pc-windows-gnu", "dist/LICENCIAS.txt")
cargo = pathlib.Path(os.environ.get("CARGO_HOME") or pathlib.Path.home() / ".cargo")
registro = next((cargo / "registry/src").iterdir())
arbol = subprocess.run(
    ["cargo", "tree", "--locked", "-p", PAQUETE, "--target", OBJETIVO, "-e", "normal",
     "--prefix", "none", "--format", "{p}|{l}"],
    check=True, capture_output=True, text=True,
).stdout
paquetes = sorted({linea.replace(" (*)", "") for linea in arbol.splitlines() if linea})

partes = ["Mouser es software libre, bajo la licencia GPL-3.0 (ver LICENSE).\n"
          "Mouser is free software under the GPL-3.0 license (see LICENSE).\n",
          "Mouser incluye las siguientes bibliotecas de código abierto.\n"
          "Mouser includes the following open source libraries.\n"]
textos: dict[str, list[str]] = {}
for p in paquetes:
    nombre, licencia = p.split("|")
    if nombre.startswith("mouser"):
        continue
    crate, version = nombre.split(" ")[:2]
    partes.append(f"  {crate} {version[1:]}  ({licencia})")
    carpeta = registro / f"{crate}-{version[1:]}"
    archivos = [a for a in sorted(carpeta.iterdir())
                if a.is_file() and a.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE"))]
    if not archivos and "MIT" not in licencia:
        sys.exit(f"{crate}: sin archivo de licencia")
    for a in archivos:
        textos.setdefault(a.read_text("utf-8", "replace").strip(), []).append(f"{crate}: {a.name}")

for texto, usos in textos.items():
    partes.append("\n" + "=" * 90 + "\n" + "\n".join(usos) + "\n" + "=" * 90 + "\n\n" + texto)
pathlib.Path(SALIDA).write_text(
    "\n".join(partes) + "\n", encoding="utf-8-sig", newline="\r\n")
print(f"{len(paquetes) - 1} bibliotecas, {len(textos)} textos de licencia")
