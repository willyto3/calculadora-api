#!/usr/bin/env python3
"""Prueba cruzada: núcleo en Rust (api_core) contra las calculadoras verificadas en Python.

Genera una malla de entradas que cubre los tres grupos de MPMS 11.1-2004 en todo su rango
(densidad, temperatura y presión), la pasa al ejemplo `cross_check` de Rust y compara cada
resultado con `vcf_11_1.py` y `d1298_calc.py`.

Los scripts de Python NO vienen en este repositorio: se descargan de la carpeta de scripts
de la skill normas-crudo-api-astm (Google Drive) a un directorio propio.

Uso (desde la raíz del workspace):
    python3 -I tools/cross_check.py --scripts /ruta/a/scripts --workspace .

Criterio: error relativo <= 1e-10 en valores continuos e igualdad exacta en valores
redondeados (CTPL a 5 decimales). Si un lado da "fuera de rango", el otro también debe darlo.
"""
import argparse
import importlib
import math
import subprocess
import sys


def linspace(a, b, n):
    return [a + (b - a) * i / (n - 1) for i in range(n)]


def build_cases():
    cases = []
    rho60_lim = {"crudo": (610.6, 1163.5), "producto": (610.6, 1163.5), "lubricante": (800.9, 1163.5)}
    obs_lim = {"crudo": (470.5, 1201.8), "producto": (470.4, 1209.5), "lubricante": (714.3, 1208.3)}
    temps_f = [-58, -20, 0, 32, 59, 60, 68, 85.3, 120, 200, 302]
    temps_c = [-50, -10, 0, 15, 20, 25.4, 40, 80, 150]
    for g in ("crudo", "producto", "lubricante"):
        # Incluye las fronteras de subgrupo de productos (770.352, 787.5195, 838.3127).
        rhos = linspace(*rho60_lim[g], 20) + [770.352, 787.5195, 838.3127]
        for r in rhos:
            for t in temps_f:
                for p in (0, 100, 750, 1500):
                    cases.append(f"t1,{g},{r!r},{t},{p}")
        for r in linspace(*obs_lim[g], 15):
            for t in temps_f:
                for p in (0, 500, 1500):
                    cases.append(f"t2,{g},{r!r},{t},{p}")
            for t in temps_c:
                for base in (15, 20):
                    for p in (0, 1000, 10000):
                        cases.append(f"t2m,{g},{r!r},{t},{base},{p}")
        for r in linspace(rho60_lim[g][0] + 1, rho60_lim[g][1] - 1, 12):
            for base in (15, 20):
                for t in temps_c:
                    for p in (0, 5000):
                        cases.append(f"t1m,{g},{r!r},{base},{t},{p}")
        for api in (-5, 0, 10, 20, 30, 33.2, 40, 50, 60, 80, 100):
            for t in (32, 50, 60, 77, 100, 150):
                cases.append(f"d1298,{g},api,{api},{t},60F")
        for dr in (0.65, 0.75, 0.8591, 0.9, 1.0, 1.08):
            for t in (32, 50, 60, 77, 100, 150):
                cases.append(f"d1298,{g},dr,{dr},{t},60F")
        for rho in (650, 750, 858.29, 900, 1000, 1080):
            for t in (0, 10, 25, 40, 60):
                for base in ("15C", "20C"):
                    cases.append(f"d1298,{g},kgm3,{rho},{t},{base}")
    return cases


def python_eval(vcf, d1298, line):
    f = line.split(",")
    op, g = f[0], f[1]
    try:
        if op == "t1":
            r = vcf.tipo1(float(f[2]), float(f[3]), float(f[4]), g)
            return [r["ctl"], r["fp_psi"], r["cpl"], r["ctpl"], r["ctpl_red"]], [4]
        if op == "t2":
            r = vcf.tipo2(float(f[2]), float(f[3]), float(f[4]), g)
            return [r["rho60"], r["ctpl_red"]], [1]
        if op == "t2m":
            r = vcf.tipo2m(float(f[2]), float(f[3]), float(f[4]), float(f[5]), "kpa", g)
            return [r["rho_base"], r["ctpl"], r["ctpl_red"]], [2]
        if op == "t1m":
            r = vcf.tipo1m(float(f[2]), float(f[3]), float(f[4]), float(f[5]), "kpa", g)
            return [r["ctpl"], r["ctpl_red"], r["rho60"]], [1]
        if op == "d1298":
            p = d1298.calcular(float(f[3]), f[2], float(f[4]), f[5], grupo=g)
            final = p.get("paso4b_dr60", p.get("paso5_kgm3_base"))
            return [p["paso3_kgm3_hyc"], final], []
    except Exception:  # FueraDeRango u otro error de dominio: se compara como ERR
        return None, []
    raise ValueError(op)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scripts", required=True, help="carpeta con vcf_11_1.py y d1298_calc.py")
    ap.add_argument("--workspace", default=".", help="raíz del workspace de Cargo")
    ap.add_argument("--rel", type=float, default=1e-10)
    a = ap.parse_args()

    sys.path.insert(0, a.scripts)
    vcf = importlib.import_module("vcf_11_1")
    d1298 = importlib.import_module("d1298_calc")

    cases = build_cases()
    proc = subprocess.run(
        ["cargo", "run", "--quiet", "--release", "-p", "api_core", "--example", "cross_check"],
        input="\n".join(cases) + "\n", capture_output=True, text=True, cwd=a.workspace, check=True)
    rust = dict(l.split(";", 1) for l in proc.stdout.splitlines())

    fallos, max_rel, errs = [], 0.0, 0
    for line in cases:
        py, exact = python_eval(vcf, d1298, line)
        rs = rust.get(line)
        if py is None or rs == "ERR":
            if (py is None) != (rs == "ERR"):
                fallos.append(f"{line}: Python={'ERR' if py is None else py} Rust={rs}")
            else:
                errs += 1
            continue
        rv = [float(x) for x in rs.split(",")]
        for i, (x, y) in enumerate(zip(py, rv)):
            if i in exact:
                ok = abs(x - y) < 1e-12
            else:
                rel = abs(x - y) / max(abs(x), 1e-300)
                max_rel = max(max_rel, rel)
                ok = rel <= a.rel or (math.isnan(x) and math.isnan(y))
            if not ok:
                fallos.append(f"{line}: valor {i}: Python={x!r} Rust={y!r}")

    print(f"Casos: {len(cases)} ({errs} fuera de rango en ambos lados)")
    print(f"Máximo error relativo en valores continuos: {max_rel:.3e}")
    if fallos:
        print(f"FALLAN {len(fallos)}:")
        print("\n".join("  " + f for f in fallos[:30]))
        return 1
    print("OK: Rust y Python coinciden en toda la malla")
    return 0


if __name__ == "__main__":
    sys.exit(main())
