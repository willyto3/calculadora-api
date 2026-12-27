#!/usr/bin/env python3
"""Compara la capa de la app (api_core::calculator) con las calculadoras de Python.

`cross_check.py` compara las funciones de la norma; esto compara lo que la app les agrega:
dos temperaturas y promedio, certificados, menisco, unidades, vidrio sí/no, densidades a
15 y 20 °C, redondeos de reporte, límites y falta de convergencia. En Python esos pasos
previos se hacen a mano, como los haría quien usa d1298_calc.py y vcf_11_1.py.

Uso (desde la raíz del workspace):
    python3 -I tools/compare_app_layer.py --scripts /ruta/a/scripts [--casos 20000]
"""
import argparse
import random
import subprocess
import sys

G = ("crudo", "producto", "lubricante")
RHO60 = {"crudo": (610.6, 1163.5), "producto": (610.6, 1163.5), "lubricante": (800.9, 1163.5)}


def build(n, rnd):
    """Casos al azar (semilla fija) en todo el rango, más bordes y mitades exactas."""
    cases = []
    for _ in range(n):
        g = rnd.choice(G)
        kind = rnd.choice(("api", "dr", "d15", "d20"))
        rho = rnd.uniform(RHO60[g][0] - 60, RHO60[g][1] + 20)
        x = {"api": round(141.5 * 999.016 / rho - 131.5, 1), "dr": round(rho / 999.016, 4)}.get(kind, round(rho, 1))
        u = rnd.choice("FC")
        t = round(rnd.uniform(-5, 90), 1) if u == "C" else round(rnd.uniform(20, 200), 1)
        t2 = "" if rnd.random() < 0.4 else repr(round(t + rnd.choice((0.0, 0.05, -0.05, 0.1, 0.3)), 2))
        k = 0.1 if kind == "api" else 0.0001 if kind == "dr" else 0.1
        men = round(rnd.choice((0, 0, 3, 7, 14)) * k * (-1 if kind == "api" else 1), 6)
        cert = round(rnd.choice((0, 0, 1, -1, 2, -3)) * k, 6)
        therm = rnd.choice((0.0, 0.0, 0.1, -0.1, 0.2, -0.4))
        cases.append(f"obs,{kind},{x!r},{t!r},{t2},{u},{g},{men!r},{cert!r},{therm!r},{rnd.choice('011')}")
        cases.append(f"vcf,{rnd.uniform(RHO60[g][0] - 5, RHO60[g][1] + 5)!r},{g},{round(rnd.uniform(-55, 155), 2)!r},C,"
                     f"{round(rnd.uniform(-50, 10600), 1)!r},kpa,{rnd.choice(('60F', '15C', '20C'))}")
    # A la temperatura base el resultado es la propia lectura: prueba las mitades (x.x5).
    for i in range(400):
        v = 800 + i * 0.25 + 0.05
        cases.append(f"obs,d15,{round(v, 2)!r},15.0,,C,crudo,0.0,0.0,0.0,1")
        cases.append(f"obs,api,{round(20 + i * 0.05, 2)!r},60.0,,F,crudo,0.0,0.0,0.0,1")
        cases.append(f"obs,dr,{round(0.8 + i * 0.00025 + 0.00005, 5)!r},60.0,,F,crudo,0.0,0.0,0.0,1")
    # Límites de temperatura y presión, y densidades que a 60 °F salen del rango del grupo.
    for t in ("-58.0", "-58.01", "302.0", "302.01"):
        cases.append(f"obs,api,30.0,{t},,F,crudo,0.0,0.0,0.0,1")
        cases.append(f"vcf,850.0,crudo,{t},F,0.0,psig,60F")
    for p in ("1500.0", "1500.01", "-5.0"):
        cases.append(f"vcf,850.0,crudo,80.0,F,{p},psig,60F")
    for g in G:
        lo, hi = {"crudo": (470.5, 1201.8), "producto": (470.4, 1209.5), "lubricante": (714.3, 1208.3)}[g]
        for x in (lo - 0.1, lo, lo + 0.1, hi - 0.1, hi, hi + 0.1, hi - 10):
            for t in ("-50.0", "15.0", "60.0", "150.0"):
                cases.append(f"obs,d15,{round(x, 1)!r},{t},,C,{g},0.0,0.0,0.0,0")
    return cases


def python_side(vcf, d1298, line):
    f = line.split(",")
    if f[0] == "vcf":
        rho60, g, t, p = float(f[1]), f[2], float(f[3]), float(f[5])
        tf = vcf.c_a_f(t) if f[4] == "C" else t
        psig = vcf._p_a_psig(max(p, 0.0), f[6])
        vcf.chequear_t_p(tf, psig)
        a = vcf.tipo1(rho60, tf, psig, g)
        ctl = a["ctl"]
        if f[7] != "60F":
            ctl /= vcf.tipo1(rho60, vcf.c_a_f(float(f[7][:2])), 0.0, g)["ctl"]
        c = ctl * a["cpl"]
        return [ctl, a["cpl"], c, vcf.redondear(c, 1e-5), a["fp_psi"]], None
    kind, x, u, g = f[1], float(f[2]), f[5], f[6]
    men, cert, therm = float(f[7]), float(f[8]), float(f[9])
    t = float(f[3]) + therm
    if f[4]:
        # D1298-24 §10.1: el promedio se registra a 0.1; en Python se redondea a mano.
        t = vcf.redondear((t + (float(f[4]) + therm)) / 2.0, 0.1)
    base = {"api": "60F", "dr": "60F", "d15": "15C", "d20": "20C"}[kind]
    if base == "60F":
        t = vcf.c_a_f(t) if u == "C" else t
    else:
        t = (t - 32.0) / 1.8 if u == "F" else t
    unit = kind if base == "60F" else "kgm3"
    if f[10] == "1":
        p = d1298.calcular(x, unit, t, base, men, cert, grupo=g)
        rho_h, rounded, text = p["paso3_kgm3_hyc"], p["vcf_11_1"], p["reporte"]
    else:
        rho_h, text = vcf.a_kgm3(x + men + cert, unit), None
        rounded = None
    if base == "60F":
        r = vcf.tipo2(rho_h, t, 0.0, g)
    else:
        r = vcf.tipo2m(rho_h, t, float(base[:2]), 0.0, "kpa", g)
    rounded = r["ctpl_red"] if rounded is None else rounded
    rho60 = r["rho60"]
    r15 = rho60 * vcf.tipo1(rho60, 59.0, 0.0, g)["ctl"]
    r20 = rho60 * vcf.tipo1(rho60, 68.0, 0.0, g)["ctl"]
    api = vcf.kgm3_a_api(rho60)
    dr = vcf.kgm3_a_dr(rho60)
    red = vcf.redondear
    return [rho60, dr, api, r15, r20, rounded, red(api, 0.1), red(dr, 0.0001), red(r15, 0.1), red(r20, 0.1)], text


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scripts", required=True)
    ap.add_argument("--casos", type=int, default=20000)
    ap.add_argument("--semilla", type=int, default=1298)
    a = ap.parse_args()
    sys.path.insert(0, a.scripts)
    import d1298_calc as d1298
    import vcf_11_1 as vcf

    cases = build(a.casos, random.Random(a.semilla))
    out = subprocess.run(["cargo", "run", "-q", "--release", "-p", "api_cli", "--example", "app_layer"],
                         input="\n".join(cases) + "\n", text=True, capture_output=True, check=True).stdout.splitlines()
    assert len(out) == len(cases)
    st = {"obs": 0, "vcf": 0, "err": 0, "noconv": 0, "clip": 0}
    worst, bad, text_diff, noconv = 0.0, [], [], []
    for line, rs in zip(cases, out):
        st[line[:3]] += 1
        try:
            py, text = python_side(vcf, d1298, line)
        except vcf.FueraDeRango:
            py = None
        if py and "ρ60 quedaría fuera" in rs and line.startswith("obs") and py[0] in RHO60[line.split(",")[6]]:
            # Python devuelve el límite del grupo; §11.1.6.2 pasos 6 y 7 piden error, y eso da Rust.
            st["clip"] += 1
            continue
        if py is None or rs.startswith("ERR"):
            st["err"] += 1
            if (py is None) != rs.startswith("ERR"):
                bad.append((line, py, rs))
            continue
        v = [float(x) for x in rs.split(",")]
        exact = (3,) if line.startswith("vcf") else (5, 6, 7, 8, 9)
        for i, y in enumerate(py):
            if i in exact:
                if abs(v[i] - y) > 1e-12:
                    bad.append((line, i, y, v[i]))
            else:
                worst = max(worst, abs(v[i] - y) / max(abs(y), 1.0))
        if line.startswith("obs"):
            if v[10] == 0.0:
                st["noconv"] += 1
                noconv.append((line, v[0], text))
            elif text:
                kind = line.split(",")[1]
                got = {"api": f"{v[6]:.1f} °API", "dr": f"DR 60/60 °F = {v[7]:.4f}",
                       "d15": f"{v[8]:.1f} kg/m³ @ 15 °C", "d20": f"{v[9]:.1f} kg/m³ @ 20 °C"}[kind]
                if got.replace("-0.0 ", "0.0 ") != text.replace("-0.0 ", "0.0 "):
                    text_diff.append((line, got, text))
    print(f"Casos: {len(cases)} (lectura {st['obs']}, VCF {st['vcf']}); fuera de rango en ambos: {st['err']}")
    print(f"Python recorta ρ60 al límite del grupo y Rust da error, como pide la norma: {st['clip']}")
    print(f"Diferencia máxima en valores sin redondear: {worst:.1e} (relativa; absoluta si |x| < 1)")
    print(f"Discrepancias: {len(bad)}")
    for b in bad[:10]:
        print("  ", b)
    print(f"Texto 'reporte' de d1298_calc.py distinto del de la app: {len(text_diff)}")
    for b in text_diff[:8]:
        print("  ", b)
    print(f"Lecturas sin convergencia (ambas dan número): {st['noconv']}")
    for b in noconv[:8]:
        print("  ", b)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
