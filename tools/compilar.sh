#!/usr/bin/env bash
# Prueba el núcleo, revisa el código y deja dist/mouser.exe con sus licencias. Las tres tareas corren a la vez, cada una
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
cp "target/compilar/$W/release/mouser.exe" dist/ && ls -l dist/
