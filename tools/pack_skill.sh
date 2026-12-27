#!/usr/bin/env bash
# Arma el zip de la skill normas-crudo-api-astm con la Calculadora API y lo prueba.
#   tools/pack_skill.sh <SKILL.md vigente> <carpeta de build_cli.sh> <salida.zip>
#   tools/pack_skill.sh --check <zip o carpeta de la skill>    ¿hace falta subirla de nuevo?
# SKILL.md no está en este repositorio (nombra carpetas internas): se pasa el vigente.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
core_hash() { (cd "$root" && find crates/api_core/src -name '*.rs' | LC_ALL=C sort | xargs cat | sha256sum | cut -c1-12); }
name=normas-crudo-api-astm

if [ "${1:-}" = --check ]; then
  if [ -d "$2" ]; then packed=$(cat "$2/scripts/bin/NUCLEO"); else packed=$(unzip -p "$2" "$name/scripts/bin/NUCLEO"); fi
  now=$(core_hash)
  if [ "$packed" = "$now" ]; then echo "Al día: núcleo $now"; else
    echo "Hay que subirla: la skill trae el núcleo $packed y el repositorio tiene $now"; exit 1; fi
  exit 0
fi

md=$1 bin=$2 out=$(realpath -m "$3")
[ "$(cat "$bin/NUCLEO")" = "$(core_hash)" ] || { echo "La carpeta $bin se compiló con otro núcleo: corre build_cli.sh"; exit 1; }
(cd "$bin" && sha256sum --quiet -c SHA256SUMS)
for f in calculadora-api-x86_64 calculadora-api-aarch64 calculadora-api.wasm; do
  [ -f "$bin/$f" ] || { echo "Falta $bin/$f"; exit 1; }
done
# La dirección de la web va en skill/scripts/web_base_url.txt; vacía = la skill no da enlace.
url=$(cat "$root/skill/scripts/web_base_url.txt")
case $url in
  "") echo "OJO: web_base_url.txt está vacío: la skill saldrá sin enlace a la calculadora web" ;;
  https://*/) ;;
  *) echo "web_base_url.txt debe ser https://…/ terminada en /"; exit 1 ;;
esac
tmp=$(mktemp -d)
mkdir -p "$tmp/$name/scripts/bin"
cp "$md" "$tmp/$name/SKILL.md"
cp "$root"/skill/scripts/* "$tmp/$name/scripts/"
cp "$bin"/{calculadora-api-x86_64,calculadora-api-aarch64,calculadora-api.wasm,NUCLEO,SHA256SUMS} "$tmp/$name/scripts/bin/"
# Prueba como llega a una conversación: archivos sin permiso de ejecución.
find "$tmp" -type f -exec chmod 644 {} +
sh "$tmp/$name/scripts/calculadora_api.sh" --test
if command -v node > /dev/null; then node --no-warnings "$tmp/$name/scripts/calculadora_api.mjs" --test; fi
python3 -I "$tmp/$name/scripts/vcf_11_1.py" --test
find "$tmp" -type f -exec chmod 644 {} +
mkdir -p "$(dirname "$out")"
[ ! -e "$out" ] || { echo "Ya existe $out: elige otro nombre"; exit 1; }
(cd "$tmp" && zip -q -X -r "$out" "$name" -x '*__pycache__*')
echo "Listo: $out (núcleo $(core_hash))"
