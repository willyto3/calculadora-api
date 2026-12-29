//! Ejemplo de API MPMS 19.1 (2017, R2022), §5: tanque de 100 ft con diésel en Wichita. Al final,
//! resultados de la segunda implementación en Python (`perdidas_19_1.py`, la calculadora de la
//! biblioteca de normas), congelados.
//!
//! Las constantes de presión de vapor, el peso molecular, la absortancia y la meteorología del
//! ejemplo son las que imprime §5, tomadas de MPMS 19.4.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms19_1::*;
use api_core::norm::Reason;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs(), "{a} != {b}");
}

const VENTS: Vents = Vents {
    max: 0.03,
    min: -0.03,
    atmosphere: 14.0,
    leaky: false,
};

fn wichita(pressure: VaporPressure) -> Input {
    Input {
        tank: Tank::Vertical {
            diameter: 100.0,
            shell: 40.0,
            max_level: 39.0,
            min_level: 1.0,
            average_level: None,
            roof: Roof::Cone(None),
        },
        climate: Climate::Ambient {
            max: 67.5,
            min: 45.0,
            insolation: 1458.0,
            absorptance: 0.17,
            bulk: None,
        },
        pressure,
        vapor_weight: 130.0,
        crude: false,
        movement: Movement::Throughput(3_000_000.0),
        vents: VENTS,
    }
}

/// §5.2, paso a paso: cada intermedio redondeado da el que imprime la norma. Las temperaturas
/// difieren en 0,1 °R porque la norma redondea las del ambiente antes de promediarlas.
#[test]
fn example_steps() {
    let x = loss(&wichita(VaporPressure::Constants {
        a: 12.101,
        b: 8907.0,
    }))
    .unwrap();
    let t = x.temperatures;
    for (v, printed) in [(t.bulk, 516.7), (t.surface, 517.7), (t.vapor, 518.4)] {
        assert!((v - printed).abs() < 0.1, "{v}");
    }
    assert_eq!(r(t.vapor_range, 0.1), 20.7);
    assert_eq!(r(x.vapor_pressure, 1e-3), 0.006);
    assert_eq!(r(x.outage, 1.0), 21.0);
    assert_eq!(x.expansion_by, Expansion::LowVolatility);
    assert_eq!(r(x.expansion, 1e-3), 0.037);
    assert_eq!(r(x.saturation, 0.01), 0.99);
    assert_eq!(r(x.vapor_density, 1e-5), 0.00014);
    // La norma escribe 16,850,000 donde 5,614 × 3 000 000 da 16 842 000.
    assert_eq!(r(x.displaced, 1.0), 16_842_000.0);
    assert_eq!(r(x.turnovers, 0.1), 56.4);
    assert_eq!(r(x.turnover_factor, 0.01), 0.70);
    assert_eq!((x.vent_factor, x.product_factor), (1.0, 1.0));

    // Con esos intermedios redondeados salen las pérdidas impresas.
    let area = std::f64::consts::PI * 100.0 * 100.0 / 4.0;
    assert_eq!(r(365.0 * area * 21.0 * 0.037 * 0.99 * 0.00014, 1.0), 309.0);
    assert_eq!(r(16_850_000.0 * 0.70 * 0.00014, 1.0), 1651.0);

    // En cadena, sin redondear, el total queda a 1 % del impreso (1960 lb/año).
    assert_eq!(r(x.standing, 1.0), 316.0);
    assert_eq!(r(x.working, 1.0), 1664.0);
    assert_eq!(r(x.total, 1.0), 1980.0);
}

/// Con la presión de vapor de 0,006 psia escrita como la imprime la norma.
#[test]
fn example_with_printed_pressure() {
    let x = loss(&wichita(VaporPressure::Values {
        average: 0.006,
        extremes: None,
    }))
    .unwrap();
    assert_eq!(r(x.standing, 1.0), 313.0);
    assert_eq!(r(x.working, 1.0), 1649.0);
}

/// Techos (Ec. 6a a 6f): un cono de 3/4 in en 12 in es D / 96, y un domo de radio igual al
/// diámetro da 0,0686 D.
#[test]
fn roofs() {
    assert_eq!(roof_outage(100.0, Roof::Flat), 0.0);
    close(
        roof_outage(100.0, Roof::Cone(Some(0.75 / 12.0))),
        roof_outage(100.0, Roof::Cone(None)),
    );
    let h = 100.0 - (100.0f64.powi(2) - 50.0f64.powi(2)).sqrt();
    assert_eq!(r(roof_outage(100.0, Roof::Dome(Some(h))), 0.01), 6.86);
    assert_eq!(r(roof_outage(100.0, Roof::Dome(None)), 0.01), 6.86);
}

#[test]
fn factors() {
    assert_eq!(turnover_factor(36.0), 1.0);
    close(turnover_factor(60.0), 240.0 / 360.0);
    // Con el venteo típico KB es 1 aunque el producto sea volátil (§4.3.5).
    assert_eq!(vent_factor(1.0, &VENTS, 10.0), 1.0);
    let wide = Vents { max: 1.0, ..VENTS };
    assert!(vent_factor(1.0, &wide, 5.0) < 1.0);
    assert_eq!(vent_factor(0.5, &wide, 5.0), 1.0);
    // Nunca negativo, aunque el producto casi hierva.
    let high = Vents {
        max: 0.5,
        min: -0.9,
        atmosphere: 11.0,
        leaky: false,
    };
    assert_eq!(vent_factor(1.0, &high, 10.9), 0.0);
}

/// Cuándo hace falta la expresión general, y qué se rechaza.
#[test]
fn rules_and_bad_data() {
    let base = wichita(VaporPressure::Values {
        average: 0.2,
        extremes: None,
    });
    assert_eq!(loss(&base).unwrap_err().reason, Reason::NeedsExtremes);
    let boiling = Input {
        pressure: VaporPressure::Values {
            average: 14.0,
            extremes: Some((15.0, 13.0)),
        },
        ..base
    };
    assert_eq!(loss(&boiling).unwrap_err().reason, Reason::Boiling);
    // Aislado y sin ciclos: solo pérdida de trabajo.
    let insulated = Input {
        climate: Climate::Insulated { bulk: 120.0 },
        ..base
    };
    let x = loss(&insulated).unwrap();
    assert_eq!((x.standing, x.expansion_by), (0.0, Expansion::NoCycles));
    assert_eq!(x.total, x.working);
    let level = |max_level, min_level| Input {
        tank: Tank::Vertical {
            diameter: 100.0,
            shell: 40.0,
            max_level,
            min_level,
            average_level: None,
            roof: Roof::Flat,
        },
        ..base
    };
    assert_eq!(
        loss(&level(41.0, 1.0)).unwrap_err().reason,
        Reason::Dimensions
    );
    assert_eq!(
        loss(&level(1.0, 1.0)).unwrap_err().reason,
        Reason::Dimensions
    );
    let average = |h| Input {
        tank: Tank::Vertical {
            diameter: 100.0,
            shell: 40.0,
            max_level: 20.0,
            min_level: 1.0,
            average_level: Some(h),
            roof: Roof::Dome(Some(60.0)),
        },
        ..base
    };
    assert_eq!(loss(&average(39.0)).unwrap_err().reason, Reason::Dimensions);
    assert_eq!(loss(&average(10.0)).unwrap_err().reason, Reason::Dimensions);
    let vacuum = Input {
        vents: Vents {
            min: -40.0,
            ..VENTS
        },
        ..base
    };
    assert_eq!(loss(&vacuum).unwrap_err().reason, Reason::Invalid);
    let cold = Input {
        climate: Climate::Ambient {
            max: 40.0,
            min: 50.0,
            insolation: 1000.0,
            absorptance: 0.2,
            bulk: None,
        },
        ..base
    };
    assert_eq!(loss(&cold).unwrap_err().reason, Reason::Invalid);
}

/// Congelados: crudo volátil con techo domo y venteo amplio.
#[test]
fn frozen_crude_dome() {
    let x = |q| Input {
        tank: Tank::Vertical {
            diameter: 80.0,
            shell: 36.0,
            max_level: 33.0,
            min_level: 4.0,
            average_level: None,
            roof: Roof::Dome(Some(12.0)),
        },
        climate: Climate::Ambient {
            max: 88.0,
            min: 71.5,
            insolation: 1610.0,
            absorptance: 0.35,
            bulk: None,
        },
        pressure: VaporPressure::Constants {
            a: 11.32,
            b: 5480.0,
        },
        vapor_weight: 50.0,
        crude: true,
        movement: Movement::Throughput(q),
        vents: Vents {
            max: 0.5,
            min: -0.3,
            atmosphere: 14.2,
            leaky: false,
        },
    };
    let a = loss(&x(9e6)).unwrap();
    assert_eq!(a.expansion_by, Expansion::General);
    close(a.temperatures.surface, 543.2518);
    close(a.vapor_pressure, 3.430124987758808);
    close(a.outage, 23.68);
    close(a.expansion, 0.03526175657369202);
    close(a.saturation, 0.18850340132068136);
    close(a.vapor_density, 0.029325425902488902);
    close(a.turnovers, 346.6147695974614);
    close(a.standing, 8468.605066806487);
    close(a.working, 281394.2570957559);
    let b = loss(&x(1e6)).unwrap();
    close(b.turnovers, 38.51275217749571);
    close(b.working, 116761.31607918319);
    // Con menos rotaciones el venteo amplio sí descuenta (Ec. 27b).
    let c = loss(&x(8e5)).unwrap();
    close(c.vent_factor, 0.9645071485206779);
    close(c.working, 95273.78909548049);
}

/// Congelados: tanque horizontal empernado, con la temperatura del líquido y las presiones de
/// vapor escritas.
#[test]
fn frozen_horizontal() {
    let x = loss(&Input {
        tank: Tank::Horizontal {
            length: 30.0,
            diameter: 10.0,
        },
        climate: Climate::Ambient {
            max: 80.0,
            min: 60.0,
            insolation: 1500.0,
            absorptance: 0.6,
            bulk: Some(75.0),
        },
        pressure: VaporPressure::Values {
            average: 5.0,
            extremes: Some((6.1, 4.2)),
        },
        vapor_weight: 66.0,
        crude: false,
        movement: Movement::LevelRises(400.0),
        vents: Vents {
            max: 0.03,
            min: -0.03,
            atmosphere: 14.7,
            leaky: true,
        },
    })
    .unwrap();
    close(x.diameter, 19.544100476116796);
    close(x.expansion, 0.25544774648506324);
    close(x.standing, 3069.548466824666);
    close(x.turnovers, 50.92958178940651);
    close(x.working, 5171.385804347169);
}

/// Congelados: tanque aislado con 26 calentamientos al año.
#[test]
fn frozen_heating_cycles() {
    let x = loss(&Input {
        tank: Tank::Vertical {
            diameter: 60.0,
            shell: 30.0,
            max_level: 28.0,
            min_level: 2.0,
            average_level: None,
            roof: Roof::Flat,
        },
        climate: Climate::Cycles {
            bulk: 140.0,
            max: 155.0,
            min: 125.0,
            per_year: 26.0,
        },
        pressure: VaporPressure::Values {
            average: 0.8,
            extremes: Some((1.2, 0.5)),
        },
        vapor_weight: 90.0,
        crude: true,
        movement: Movement::Throughput(0.0),
        vents: Vents {
            max: 0.03,
            min: -0.03,
            atmosphere: 14.7,
            leaky: false,
        },
    })
    .unwrap();
    close(x.standing, 724.5102534562295);
    assert_eq!(x.working, 0.0);
}
