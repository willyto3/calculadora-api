#!/usr/bin/env python3
"""Puente: MPMS 11.1-2004 calculado por la Calculadora API de Black Dog Solutions (api_core).

Reemplaza a la calculadora vcf_11_1.py escrita en Python con las mismas funciones y campos,
para que conv_11_5.py, tank_12_1.py, qty_12_2.py y etanol_11_3.py sigan funcionando sin
cambios. Aquí no hay ecuaciones, coeficientes ni límites de la norma: todo lo calcula el
programa que está junto a este archivo (calculadora_api.sh o calculadora_api.mjs).

Diferencia con la versión anterior: si la iteración del Tipo 2 no converge porque ρ60 sale
del rango del grupo, da FueraDeRango (§11.1.6.2 pasos 6 y 7) en vez de un número recortado.

Para usarla directamente no llames a este archivo: usa calculadora_api.sh.
  python3 -I vcf_11_1.py --test
"""
import functools
import json
import os
import subprocess
import sys

DIR = os.path.dirname(os.path.abspath(__file__))
RHO_W60 = 999.016            # kg/m³, agua a 60 °F (§11.1.5.1); solo para convertir unidades
GRUPOS = ("crudo", "producto", "lubricante")


class FueraDeRango(ValueError):
    pass


def _programa():
    nt = os.name == "nt"
    ruta = os.path.join(DIR, "calculadora_api.mjs" if nt else "calculadora_api.sh")
    if not os.path.isfile(ruta):
        raise RuntimeError(f"falta {ruta}: copia la carpeta scripts/ completa de la skill")
    return ["node", "--no-warnings", ruta] if nt else ["sh", ruta]


@functools.lru_cache(maxsize=4096)
def _llamar(*args):
    p = subprocess.run([*_programa(), *args], capture_output=True, encoding="utf-8")
    # sh también sale con 2 por errores propios: el mensaje del programa los distingue.
    if p.returncode == 2 and p.stderr.startswith("Fuera de rango"):
        raise FueraDeRango(p.stderr.strip())
    if p.returncode:
        raise RuntimeError(f"calculadora-api salió con código {p.returncode}: {p.stderr.strip()}")
    return p.stdout


def _nucleo(funcion, *args, alfa60=None):
    textos = [a if isinstance(a, str) else repr(float(a)) for a in args]
    if alfa60 is not None:
        textos.append(repr(float(alfa60)))
    return json.loads(_llamar("nucleo", funcion, *textos))


# ---------- unidades (definiciones, §11.1.5.1) ----------
def c_a_f(tc):
    return 1.8 * tc + 32.0


def kpa_a_psi(p):
    return p / 6.894757


def bar_a_psi(p):
    return p / 0.06894757


def a_kgm3(valor, unidad):
    if unidad == "kgm3":
        return valor
    if unidad == "dr":
        return valor * RHO_W60
    if unidad == "api":
        return 141.5 * RHO_W60 / (valor + 131.5)
    raise ValueError("unidad: kgm3, dr o api")


def kgm3_a_dr(rho):
    return rho / RHO_W60


def kgm3_a_api(rho):
    return 141.5 / (rho / RHO_W60) - 131.5


# ---------- cálculo: siempre en api_core ----------
def redondear(x, inc):
    """§11.1.5.4: redondeo con mitad al par."""
    return _nucleo("redondear", x, inc)["x"]


def tipo1(rho60, t_f, p_psig=0.0, grupo="crudo", alfa60=None):
    """§11.1.6.1: ρ60 (kg/m³) -> factores a t (°F) y P (psig)."""
    return _nucleo("tipo1", rho60, t_f, p_psig, grupo, alfa60=alfa60)


def tipo2(rho_obs, t_f, p_psig=0.0, grupo="crudo", alfa60=None):
    """§11.1.6.2: densidad observada (kg/m³) a t (°F) y P (psig) -> ρ60 y factores."""
    r = _nucleo("tipo2", rho_obs, t_f, p_psig, grupo, alfa60=alfa60)
    r["iteraciones"] = int(r["iteraciones"])
    return r


def tipo1m(rho_base, base_c, t_c, p=0.0, unidad_p="kpa", grupo="crudo", alfa60=None):
    """§11.1.7.1: densidad a 15/20 °C -> VCF para pasar un volumen a t (°C) y P a la base."""
    return _nucleo("tipo1m", rho_base, base_c, t_c, p, unidad_p, grupo, alfa60=alfa60)


def tipo2m(rho_obs, t_c, base_c=15.0, p=0.0, unidad_p="kpa", grupo="crudo", alfa60=None):
    """§11.1.7.2: densidad observada a t (°C) y P -> densidad a 15 o 20 °C y VCF."""
    return _nucleo("tipo2m", rho_obs, t_c, base_c, p, unidad_p, grupo, alfa60=alfa60)


if __name__ == "__main__":
    if sys.argv[1:] != ["--test"]:
        sys.exit("Este archivo es solo un puente. Usa: sh calculadora_api.sh --help")
    sys.exit(subprocess.run([*_programa(), "--test"]).returncode)
