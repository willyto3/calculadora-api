#!/usr/bin/env bash
# Compila el programa de línea de comandos (crates/api_cli) para la skill de normas.
#   tools/build_cli.sh <carpeta-salida> [target ...]
# Deja calculadora-api-x86_64 y calculadora-api-aarch64 (binarios estáticos de Linux),
# calculadora-api.wasm (Node, cualquier sistema), NUCLEO (huella) y SHA256SUMS.
# Sin targets compila solo x86_64-unknown-linux-gnu, que no pide instalar nada.
# En GitHub Actions: x86_64-unknown-linux-musl aarch64-unknown-linux-musl wasm32-wasip1.
set -euo pipefail
out=${1:?falta la carpeta de salida}; shift
targets=("$@"); [ ${#targets[@]} -gt 0 ] || targets=(x86_64-unknown-linux-gnu)
mkdir -p "$out"; out=$(cd "$out" && pwd)
cd "$(dirname "$0")/.."
# Huella del núcleo: cambia solo si cambia el código de api_core, no la interfaz.
API_CORE_HASH=$(find crates/api_core/src -name '*.rs' | LC_ALL=C sort | xargs cat | sha256sum | cut -c1-12)
export API_CORE_HASH
user_flags=${RUSTFLAGS:-}
for t in "${targets[@]}"; do
  case $t in
    wasm32-*) export RUSTFLAGS="$user_flags"; src=calculadora-api.wasm dst=calculadora-api.wasm ;;
    *) export RUSTFLAGS="$user_flags -C target-feature=+crt-static -C relocation-model=static"
       src=calculadora-api dst=calculadora-api-${t%%-*} ;;
  esac
  cargo build --quiet --locked --profile cli -p api_cli --target "$t"
  cp "${CARGO_TARGET_DIR:-target}/$t/cli/$src" "$out/$dst"
done
echo "$API_CORE_HASH" > "$out/NUCLEO"
(cd "$out" && sha256sum $(ls | grep '^calculadora-api') > SHA256SUMS)
echo "núcleo $API_CORE_HASH -> $out"
