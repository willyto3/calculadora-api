#!/bin/sh
# Calculadora API de Black Dog Solutions: elige el programa que corre en esta máquina.
# Uso: sh calculadora_api.sh --help | lectura ... | vcf ... | linea ... | --test
# 1) binario estático de Linux (x86_64 o aarch64); 2) el mismo núcleo en WebAssembly con
# Node 18 o superior (cualquier sistema). Si ninguno corre, sale con código 3.
dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
# Dirección de la calculadora web para el enlace; vacía = sin enlace.
CALCULADORA_API_WEB=$(cat "$dir/web_base_url.txt" 2>/dev/null)
export CALCULADORA_API_WEB
if [ "$(uname -s)" = Linux ]; then
  case $(uname -m) in
    x86_64 | amd64) bin=$dir/bin/calculadora-api-x86_64 ;;
    aarch64 | arm64) bin=$dir/bin/calculadora-api-aarch64 ;;
    *) bin= ;;
  esac
  if [ -n "$bin" ] && [ -f "$bin" ]; then
    # La skill llega sin permiso de ejecución y puede ser de solo lectura.
    [ -x "$bin" ] || chmod +x "$bin" 2>/dev/null
    if "$bin" --version >/dev/null 2>&1; then
      exec "$bin" "$@"
    fi
    tmp=$(mktemp -d 2>/dev/null) && {
      cp "$bin" "$tmp/calc" && chmod +x "$tmp/calc"
      if "$tmp/calc" --version >/dev/null 2>&1; then
        "$tmp/calc" "$@"
        code=$?
        rm -f "$tmp/calc" && rmdir "$tmp"
        exit $code
      fi
      rm -f "$tmp/calc" && rmdir "$tmp"
    }
  fi
fi
if command -v node >/dev/null 2>&1 && node --no-warnings "$dir/calculadora_api.mjs" --version >/dev/null 2>&1; then
  exec node --no-warnings "$dir/calculadora_api.mjs" "$@"
fi
echo "NO EJECUTADA: ni el binario ni la versión WebAssembly corren aquí. Sigue el paso 'Si no corre' de SKILL.md y dilo en la respuesta." >&2
exit 3
