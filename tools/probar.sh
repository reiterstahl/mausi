#!/usr/bin/env bash
# Prueba Mouser en Wine con dos monitores virtuales. Las capturas quedan en .cache/humo.
set -uo pipefail
cd "$(dirname "$0")/.."
docker build -q -t mouser-probar -f tools/probar.Dockerfile tools >/dev/null || exit 1
salida=$PWD/.cache/humo; mkdir -p "$salida"
exe=$(mktemp -d); trap 'rm -rf "$exe"' EXIT
cp dist/mouser.exe target/compilar/x86_64-pc-windows-gnu/release/examples/probar.exe "$exe/"
escenas=("${@:-}"); [[ -n ${escenas[0]} ]] || escenas=(cruces ventana sistema aspecto)
for e in "${escenas[@]}"; do
  timeout -k 5 150 docker run --rm --init --memory=1500m --cpus=2 -v "$exe:/exe:ro" -v "$salida:/salida" \
    -v "$PWD/tools:/tools:ro" mouser-probar bash -c ". /tools/escenas.sh; preparar; $e; echo LISTO; chown -R $(id -u):$(id -g) /salida" \
    >"$salida/$e.txt" 2>&1 &
done
wait
fallo=0
for e in "${escenas[@]}"; do
  echo "== $e"; cat "$salida/$e.txt"
  grep -q '^LISTO$' "$salida/$e.txt" && ! grep -q '^FALLA' "$salida/$e.txt" || fallo=1
done
exit $fallo
