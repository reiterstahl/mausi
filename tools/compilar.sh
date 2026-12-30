#!/usr/bin/env bash
# Prueba el núcleo, revisa el código y deja en dist mouser.exe, su instalador y las licencias. Las tres tareas corren a la vez, cada una
# con su carpeta y su tope de memoria.
set -uo pipefail
cd "$(dirname "$0")/.."
docker build -q -t mouser-compilar tools >/dev/null || exit 1
mkdir -p .cache/cargo dist
W=x86_64-pc-windows-gnu
registro=$(mktemp -d); trap 'rm -rf "$registro"' EXIT
declare -A tareas
lanzar() {
  local nombre=$1; shift
  docker run --rm --memory=2g --cpus=2 --user "$(id -u):$(id -g)" -e CARGO_TARGET_DIR="/src/target/$nombre" \
    -v "$PWD:/src" -v "$PWD/.cache:/cache" mouser-compilar sh -ec "$*" >"$registro/$nombre" 2>&1 &
  tareas[$nombre]=$!
}
lanzar pruebas "cargo fmt --check; cargo test --locked --lib"
lanzar clippy "cargo clippy --locked --target $W --all-targets -- -D warnings"
lanzar compilar "cargo build --locked --release --target $W --bins --examples; python3 tools/licencias.py"
fallo=0
for nombre in "${!tareas[@]}"; do
  if wait "${tareas[$nombre]}"; then echo "✔ $nombre"
  else echo "✘ $nombre"; tail -n "${LINEAS:-60}" "$registro/$nombre"; fallo=1; fi
done
[[ $fallo == 0 ]] || exit 1
rm -f dist/Instalar-Mouser-*.exe
cp "target/compilar/$W/release/mouser.exe" dist/ || exit 1
# Con una fecha fija, y no la de hoy, el instalador también sale siempre igual.
docker run --rm --memory=1g --cpus=2 --user "$(id -u):$(id -g)" -e SOURCE_DATE_EPOCH=1798588800 \
  -v "$PWD:/src" mouser-compilar makensis -V2 -WX \
  -DVERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)" instalador/mouser.nsi || exit 1
ls -l dist/
