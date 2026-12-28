//! Ejemplo de API MPMS 16.2 (1994, R2012), Apéndice D.2, en Pa y en pulgadas de agua, y Tabla
//! A-2. Al final, resultados de una segunda implementación en Python que despeja el balance de
//! presiones sin usar A.4 ni A.6, congelados.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms16_2::*;
use api_core::norm::Reason;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-11 * b.abs(), "{a} != {b}");
}

fn si() -> Reading {
    Reading {
        unit: Pressure::Pa,
        p1: 101537.1275,
        density: Density::Sensors {
            p2: 77029.0725,
            h: 2.5,
        },
        vapor: Some(Vapor {
            p3: 3500.0,
            ht: 20.0,
            dv: Some(1.25),
        }),
        g: 9.815,
        air: 1.2,
        hb: 0.0,
        ho: 0.0,
    }
}

/// D.2 en SI. La norma imprime 10,000 kg para la masa; sus propios datos (100 m² por 10 m de
/// 1000 kg/m³) y las 2,204,623 lb que pone al lado dan 1 000 000 kg.
#[test]
fn example_d2_si() {
    let l = level(&si()).unwrap();
    assert_eq!(r(l.density, 1e-4), 1000.0);
    assert_eq!(r(l.level, 1e-4), 10.0);
    let m = mass(
        &si(),
        &Tank {
            volume: 1000.0,
            ..Tank::default()
        },
    )
    .unwrap();
    assert_eq!(r(m.area, 1e-3), 100.0);
    assert_eq!(r(m.mass, 1.0), 1_000_000.0);
    assert_eq!(r(m.head / 0.45359237, 1.0), 2_204_623.0);
    assert_eq!(r(m.in_air, 1.0), 998_800.0);
}

/// D.2 en pulgadas de agua, con el área de 1076,391 ft² que usa el cálculo (la lista de datos
/// imprime 1067.391). Los datos van redondeados: la masa sale a 25 lb de la impresa.
#[test]
fn example_d2_customary() {
    let x = Reading {
        unit: Pressure::InH2O,
        p1: 408.3683,
        density: Density::Sensors {
            p2: 309.8003,
            h: 8.2021,
        },
        vapor: Some(Vapor {
            p3: 14.07646,
            ht: 65.6168,
            dv: Some(0.078035),
        }),
        g: 32.20144,
        air: 0.074914,
        hb: 0.0,
        ho: 0.0,
    };
    let l = level(&x).unwrap();
    assert_eq!(r(l.density, 1e-5), 62.42797);
    assert_eq!(r(l.level, 1e-4), 32.8084);
    assert!((1076.391 * l.head - 2_204_623.0).abs() < 25.0);
}

/// Tabla A-2.
#[test]
fn table_a2() {
    let row = [0.01, 0.02, 0.05, 0.1].map(|p| r(accuracy(p, 0.0, 0.1).unwrap(), 0.01));
    assert_eq!(row, [0.10, 0.10, 0.11, 0.14]);
    assert!(accuracy(-0.1, 0.0, 0.1).is_err());
}

/// La unidad de presión solo cambia N: kPa, mbar y bar dan lo mismo que Pa.
#[test]
fn pressure_units() {
    for (u, k) in [
        (Pressure::KPa, 1e3),
        (Pressure::Mbar, 1e2),
        (Pressure::Bar, 1e5),
    ] {
        let mut x = si();
        x.unit = u;
        x.p1 /= k;
        x.density = Density::Sensors {
            p2: 77029.0725 / k,
            h: 2.5,
        };
        x.vapor = Some(Vapor {
            p3: 3500.0 / k,
            ht: 20.0,
            dv: Some(1.25),
        });
        close(level(&x).unwrap().level, level(&si()).unwrap().level);
    }
    // N en psig y en pulgadas de agua salen de las equivalencias de D.1.
    assert_eq!(r(144.0 * 32.17404856, 1e-3), 4633.063);
    assert_eq!(r(5.19297667 * 32.17404856, 1e-4), 167.0791);
}

/// Sin densidad del vapor vale la del aire (Notas 10 y 11); sin P3 la altura Ht no importa.
#[test]
fn defaults() {
    let with = |dv, p3| Reading {
        vapor: Some(Vapor { p3, ht: 20.0, dv }),
        ..si()
    };
    assert_eq!(level(&with(None, 3500.0)), level(&with(Some(1.2), 3500.0)));
    let open = Reading {
        vapor: None,
        ..si()
    };
    let (a, b) = (level(&with(None, 0.0)).unwrap(), level(&open).unwrap());
    close(a.level, b.level);
    close(a.head, b.head);
    let manual = Reading {
        density: Density::Manual(1000.0),
        ..si()
    };
    assert_eq!(r(level(&manual).unwrap().level, 1e-4), 10.0);
}

#[test]
fn bad_data() {
    let bad = |e: Reason, f: fn(&mut Reading)| {
        let mut x = si();
        f(&mut x);
        assert_eq!(level(&x).unwrap_err().reason, e);
    };
    bad(Reason::Invalid, |x| x.p1 = 0.0);
    bad(Reason::Invalid, |x| x.g = 0.0);
    bad(Reason::Invalid, |x| x.hb = -5.0);
    bad(Reason::Invalid, |x| {
        x.density = Density::Sensors {
            p2: 101537.1275,
            h: 2.5,
        }
    });
    bad(Reason::LightLiquid, |x| x.density = Density::Manual(1.0));
    // El nivel no puede pasar del sensor de vapor.
    bad(Reason::Level, |x| {
        x.vapor = Some(Vapor {
            p3: 0.0,
            ht: 5.0,
            dv: None,
        })
    });
    let t = |volume, heel, water| Tank {
        volume,
        heel,
        water,
        roof: 0.0,
    };
    assert_eq!(
        mass(&si(), &t(10.0, 10.0, 0.0)).unwrap_err().reason,
        Reason::Volumes
    );
    assert_eq!(
        mass(&si(), &t(10.0, 5.0, 6.0)).unwrap_err().reason,
        Reason::Volumes
    );
    assert_eq!(
        mass(&si(), &t(f64::INFINITY, 5.0, 0.0)).unwrap_err().reason,
        Reason::Volumes
    );
    let heavy = Tank {
        roof: 2e6,
        ..t(1000.0, 0.0, 0.0)
    };
    assert_eq!(mass(&si(), &heavy).unwrap_err().reason, Reason::Roof);
    // Dos metros de líquido con el sensor P2 a tres: P2 mide vapor y la densidad no vale.
    let dry = Reading {
        p1: 850.0 * 9.80665 * 2.0,
        density: Density::Sensors { p2: 0.0, h: 3.0 },
        vapor: None,
        g: 9.80665,
        ..si()
    };
    assert_eq!(level(&dry).unwrap_err().reason, Reason::P2Uncovered);
}

/// Congelados de la segunda implementación.
#[test]
fn frozen_second_implementation() {
    let floating = Reading {
        unit: Pressure::KPa,
        p1: 95.2,
        density: Density::Sensors { p2: 71.9, h: 3.0 },
        vapor: None,
        g: 9.7791,
        air: 1.05,
        hb: 0.35,
        ho: 0.05,
    };
    let l = level(&floating).unwrap();
    close(l.density, 795.260782860045);
    close(l.level, 12.657510729613737);
    let m = mass(
        &floating,
        &Tank {
            volume: 3541.2,
            heel: 142.6,
            water: 12.5,
            roof: 41_250.0,
        },
    )
    .unwrap();
    close(m.area, 277.26673669467783);
    close(m.head, 2702773.296628149);
    close(m.heel, 103463.42785009184);
    close(m.mass, 2764986.724478241);
    close(m.in_air, 2761336.052744799);
    let fixed = Reading {
        unit: Pressure::Psig,
        p1: 14.92,
        density: Density::Sensors { p2: 11.41, h: 9.5 },
        vapor: Some(Vapor {
            p3: 0.05,
            ht: 48.0,
            dv: Some(0.12),
        }),
        g: 32.1,
        air: 0.0731,
        hb: 1.2,
        ho: 0.1,
    };
    let l = level(&fixed).unwrap();
    close(l.density, 53.40004254795868);
    close(l.level, 41.5396136388487);
    let m = mass(
        &fixed,
        &Tank {
            volume: 218_400.0,
            heel: 8150.0,
            water: 310.0,
            roof: 0.0,
        },
    )
    .unwrap();
    close(m.area, 5224.950763369594);
    close(m.mass, 11646015.279284308);
    close(m.in_air, 11630072.900284309);
}

/// Con P2 en el vapor, unos pascales de ruido dejan pasar una densidad falsa: 408,6 kg/m³ con un
/// crudo de 850 a 1,50 m y P2 a 2,50 m sobre P1. El error de siempre sale si el ruido cae abajo; si
/// cae arriba, queda la marca.
#[test]
fn noisy_p2_in_the_vapor_is_flagged() {
    let x = |p1: f64, p2: f64, vapor: Option<Vapor>| Reading {
        unit: Pressure::Pa,
        p1,
        density: Density::Sensors { p2, h: 2.5 },
        vapor,
        g: 9.80665,
        air: 1.2,
        hb: 0.3,
        ho: 0.0,
    };
    for noise in [-20.0, -2.0, 0.0] {
        assert_eq!(
            level(&x(9990.0, noise, None)).unwrap_err().reason,
            Reason::P2Uncovered
        );
    }
    for noise in [0.5, 2.0, 20.0] {
        let x = x(9990.0, noise, None);
        assert!(level(&x).unwrap().barely_covers_p2(&x), "{noise}");
    }
    // Techo fijo, con las presiones redondeadas a 1 Pa.
    let v = Vapor {
        p3: 500.0,
        ht: 12.0,
        dv: Some(1.25),
    };
    let x = x(10_504.0, 505.0, Some(v));
    assert!(level(&x).unwrap().barely_covers_p2(&x));
    // Bien cubierto, o con la densidad escrita, no hay marca.
    assert!(!level(&si()).unwrap().barely_covers_p2(&si()));
    let manual = Reading {
        density: Density::Manual(850.0),
        ..x
    };
    assert!(!level(&manual).unwrap().barely_covers_p2(&manual));
}

/// El rango de densidad de MPMS 11.1-2004 §11.1.6.2 paso 1, en las dos unidades.
#[test]
fn density_limits() {
    assert_eq!(Pressure::Pa.density_limits(), (470.4, 1209.5));
    let (lo, hi) = Pressure::Psig.density_limits();
    assert_eq!((r(lo, 0.01), r(hi, 0.01)), (29.37, 75.51));
}
