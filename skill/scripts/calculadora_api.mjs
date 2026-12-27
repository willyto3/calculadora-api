// Calculadora API en WebAssembly: el mismo núcleo, para equipos donde el binario de Linux
// no corre (Windows, macOS). Uso: node --no-warnings calculadora_api.mjs --help
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { WASI } from "node:wasi";

const args = process.argv.slice(2);
// WebAssembly solo ve las carpetas que se le abren: con --imagen, la del archivo de salida y
// ninguna otra. La ruta va completa y con "/" para que el programa muestre la real.
const preopens = {};
const i = args.indexOf("--imagen");
if (i >= 0 && args[i + 1]) {
  const file = resolve(args[i + 1]);
  const slashes = (p) => p.replaceAll("\\", "/");
  args[i + 1] = slashes(file);
  if (existsSync(dirname(file))) preopens[slashes(dirname(file))] = dirname(file);
}

// Dirección de la calculadora web para el enlace; vacía = sin enlace.
const base = await readFile(new URL("./web_base_url.txt", import.meta.url), "utf8").catch(() => "");

const wasi = new WASI({
  version: "preview1",
  args: ["calculadora-api", ...args],
  preopens,
  env: { CALCULADORA_API_WEB: base },
  returnOnExit: true,
});
const wasm = await readFile(new URL("./bin/calculadora-api.wasm", import.meta.url));
const { instance } = await WebAssembly.instantiate(wasm, wasi.getImportObject());
process.exitCode = wasi.start(instance) ?? 0;
