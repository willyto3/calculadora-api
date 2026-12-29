//! Ejemplos de API MPMS 18.2 (2016), §13.2: 1 (estático) y 2 (dinámico). Al final, resultados de
//! una segunda implementación en Python, que además deriva la cadena completa por diferencias
//! finitas, congelados.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms18_2::*;

const fn u(value: f64, delta: f64) -> Uncertain {
    Uncertain { value, delta }
}

fn pair(x: Uncertain, inc: f64) -> (f64, f64) {
    (r(x.value, inc), r(x.delta, inc))
}

/// Ejemplo 1. El nivel final es 10 ft 1 1/4 in = 10,104167 ft; la norma imprime 10.010147.
fn example_1(d_water: f64) -> Delivery {
    let table = u(20.0, 0.010417);
    delivery(
        &Volume::Static {
            opening: u(19.0, 0.010417),
            table_opening: table,
            closing: u(10.0 + 1.25 / 12.0, 0.010417),
            table_closing: table,
            water: u(0.0, d_water),
            table_water: table,
        },
        &Conditions {
            api60: u(42.5, 0.1),
            t_f: u(48.0, 0.5),
            p_psig: u(5.5, 0.2),
            sw: u(0.20, 0.02),
        },
    )
    .unwrap()
}

#[test]
fn static_example() {
    let x = example_1(0.010417);
    assert_eq!(pair(x.rho60, 0.01), (812.41, 0.47));
    assert_eq!(r(x.fp.value * 1e6, 0.01), 5.40);
    assert_eq!(r(x.fp.delta * 1e9, 0.1), 351.2);
    assert_eq!(r(x.alpha60.value * 1e6, 0.1), 516.7);
    assert_eq!(r(x.alpha60.delta * 1e6, 0.1), 17.1);
    assert_eq!(pair(x.ctl, 1e-5), (1.00619, 0.00033));
    assert_eq!(pair(x.cpl, 1e-5), (1.00003, 0.0));
    assert_eq!(pair(x.csw, 1e-5), (0.998, 0.0002));
    assert_eq!(pair(x.gross, 0.01), (177.92, 0.42));
    assert_eq!(pair(x.gsv, 0.01), (179.02, 0.43));
    assert_eq!(pair(x.nsv, 0.01), (178.66, 0.43));
    assert_eq!(r(x.nsv.delta / x.nsv.value * 100.0, 0.01), 0.24);
    // La ecuación impresa, sin la lectura del agua libre, daría ±0,37.
    assert_eq!(r(example_1(0.0).gross.delta, 0.01), 0.37);
}

/// Ejemplo 2. La norma imprime 178.38 en dos lugares para el volumen neto; sus factores y su
/// tabla dan 174.38.
#[test]
fn dynamic_example() {
    let x = delivery(
        &Volume::Dynamic {
            opening: u(106_474.26, 0.01),
            closing: u(106_650.92, 0.01),
            meter_factor: u(1.0013, 0.0015),
        },
        &Conditions {
            api60: u(48.5, 0.1),
            t_f: u(82.5, 0.5),
            p_psig: u(44.2, 0.2),
            sw: u(0.20, 0.02),
        },
    )
    .unwrap();
    assert_eq!(pair(x.rho60, 0.01), (785.33, 0.44));
    assert_eq!(r(x.fp.value * 1e6, 0.01), 6.80);
    // La norma multiplica por Fp ya redondeado a 6,80.
    assert_eq!(r(x.fp.delta / x.fp.value * 6.80e3, 0.1), 442.4);
    assert_eq!(r(x.alpha60.value * 1e6, 0.1), 552.9);
    assert_eq!(r(x.alpha60.delta * 1e6, 0.1), 18.3);
    assert_eq!(pair(x.ctl, 1e-5), (0.98751, 0.00050));
    assert_eq!(pair(x.cpl, 1e-5), (1.00030, 0.00002));
    assert_eq!(pair(x.gross, 0.01), (176.89, 0.27));
    assert_eq!(pair(x.gsv, 0.01), (174.73, 0.28));
    assert_eq!(pair(x.nsv, 0.01), (174.38, 0.28));
    assert_eq!(r(x.nsv.delta / x.nsv.value * 100.0, 0.01), 0.16);
}

/// Congelados de la segunda implementación, con agua libre. Las cantidades difieren en menos de
/// 0,001 % porque el Anexo B desprecia el paso a IPTS-68.
#[test]
fn frozen_second_implementation() {
    let (l, t) = (0.02, u(26.4, 0.05));
    let x = delivery(
        &Volume::Static {
            opening: u(14.25, l),
            table_opening: t,
            closing: u(3.5, l),
            table_closing: t,
            water: u(0.25, l),
            table_water: t,
        },
        &Conditions {
            api60: u(31.2, 0.2),
            t_f: u(96.5, 0.8),
            p_psig: u(2.0, 0.5),
            sw: u(0.45, 0.05),
        },
    )
    .unwrap();
    let near = |a: f64, b: f64, tol: f64| assert!((a / b - 1.0).abs() < tol, "{a} != {b}");
    near(x.gross.value, 277.2, 1e-12);
    near(x.gross.delta, 1.1725141790187446, 1e-12);
    near(x.rho60.value, 868.839569760295, 1e-7);
    near(x.alpha60.delta, 1.4948273544370525e-5, 1e-7);
    near(x.fp.delta, 3.459751230132829e-7, 1e-7);
    near(x.nsv.value, 271.3838525296496, 1e-5);
    // Anexo B y derivadas numéricas de la cadena completa.
    near(x.nsv.delta, 1.1702618102924787, 1e-5);
    near(x.nsv.delta, 1.1702610804765834, 1e-5);
    let s = x.shares;
    near(s.volume + s.ctl + s.cpl + s.csw, 1.0, 1e-12);
    assert!(s.volume > 0.9);
}

#[test]
fn bad_data() {
    let c = Conditions {
        api60: u(42.5, 0.1),
        t_f: u(48.0, 0.5),
        p_psig: u(5.5, 0.2),
        sw: u(0.2, 0.02),
    };
    let v = |a: f64, b: f64, d: f64| Volume::Dynamic {
        opening: u(a, d),
        closing: u(b, d),
        meter_factor: u(1.0, 0.0),
    };
    assert!(delivery(&v(1.0, 2.0, 0.0), &c).is_ok());
    assert!(delivery(&v(2.0, 1.0, 0.0), &c).is_err());
    assert!(delivery(&v(1.0, 2.0, -0.1), &c).is_err());
    for bad in [
        Conditions {
            t_f: u(400.0, 0.5),
            ..c
        },
        Conditions {
            sw: u(100.0, 0.0),
            ..c
        },
        Conditions {
            p_psig: u(-1.0, 0.0),
            ..c
        },
        Conditions {
            api60: u(-140.0, 0.0),
            ..c
        },
    ] {
        assert!(delivery(&v(1.0, 2.0, 0.0), &bad).is_err());
    }
}

/// Un volumen que redondea a 0,00 bbl no es una entrega: antes daba NSV 0 y su ± relativo, NaN.
#[test]
fn rounded_to_zero_is_not_a_delivery() {
    let u = Uncertain::new;
    let v = |closing: f64| Volume::Dynamic {
        opening: u(1.0, 0.01),
        closing: u(closing, 0.01),
        meter_factor: u(1.0013, 0.0015),
    };
    let c = Conditions {
        api60: u(48.5, 0.1),
        t_f: u(82.5, 0.5),
        p_psig: u(44.2, 0.2),
        sw: u(0.2, 0.02),
    };
    assert!(delivery(&v(1.004), &c).is_err());
    assert!(delivery(&v(1.02), &c).unwrap().nsv.value > 0.0);
}
