#!/usr/bin/env bash
# Prueba Mouser en Wine con dos monitores virtuales. Las capturas quedan en .cache/humo.
set -uo pipefail
cd "$(dirname "$0")/.."
escenas=("$@")
if (( ${#escenas[@]} == 0 )); then escenas=(cruces ventana sistema aspecto idiomas sesion relevo fallas rechazo sordo disco); fi
for e in "${escenas[@]}"; do
  case "$e" in
    cruces|ventana|sistema|aspecto|idiomas|sesion|relevo|fallas|rechazo|sordo|disco) ;;
    *) echo "Escena desconocida: $e" >&2; exit 2 ;;
  esac
done
docker build -q -t mouser-probar -f tools/probar.Dockerfile tools >/dev/null || exit 1
salida=$PWD/.cache/humo; mkdir -p "$salida" || exit 1
exe=$(mktemp -d) || exit 1
trap 'rm -rf "$exe"' EXIT
cp dist/mouser.exe target/compilar/x86_64-pc-windows-gnu/release/examples/probar.exe "$exe/" || exit 1
tareas=()
for e in "${escenas[@]}"; do
  # shellcheck disable=SC2086
  timeout -k 5 "${LIMITE:-150}" docker run --rm --init --memory=1500m --cpus=2 ${OPCIONES_DOCKER:-} -v "$exe:/exe:ro" -v "$salida:/salida" \
    -v "$PWD/tools:/tools:ro" mouser-probar bash -c '
      . /tools/escenas.sh && preparar && "$1" && chown -R "$2" /salida && echo LISTO
    ' mouser "$e" "$(id -u):$(id -g)" \
    >"$salida/$e.txt" 2>&1 &
  tareas+=("$!")
done
fallo=0
for tarea in "${tareas[@]}"; do
  wait "$tarea" || fallo=1
done
for e in "${escenas[@]}"; do
  echo "== $e"; cat "$salida/$e.txt"
  grep -q '^LISTO$' "$salida/$e.txt" && ! grep -q '^FALLA' "$salida/$e.txt" || fallo=1
done
exit $fallo
