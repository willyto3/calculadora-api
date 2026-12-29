//! Error común del núcleo: cada cuenta que rechaza sus datos dice el motivo y la norma con la
//! sección. No hay valores de las normas aquí: solo casos que no deben calcular.

use api_core::mpms11_1::RangeError;
use api_core::norm::{Norm, NormError, Reason};
use api_core::*;

/// Comprueba motivo y cita de cada caso.
fn check<T: std::fmt::Debug>(norm: Norm, section: &str, reason: Reason, r: Result<T, NormError>) {
    let e = r.expect_err(section);
    let cite = e.cite.expect(section);
    assert_eq!(
        (cite.norm, cite.section, &e.reason),
        (norm, section, &reason)
    );
    assert!(section.contains('§'), "{section}");
    assert!(
        e.to_string()
            .ends_with(&format!("({} {section})", norm.name())),
        "{e}"
    );
}

const NAN: f64 = f64::NAN;

#[test]
fn strapping_2_2a() {
    use mpms2_2a::*;
    let n = Norm::Mpms2_2A;
    let bad = Reason::Invalid;
    check(
        n,
        "§A.2.5",
        bad.clone(),
        recalibration(10.0, 10.0, 0.0, 5.0),
    );
    check(
        n,
        "§19.3",
        bad.clone(),
        tape_correction(0.0, 100.0, 100.0, 68.0),
    );
    let strap = |count| TapeRise::ButtStrap {
        count,
        rise: 0.5,
        width: 6.0,
    };
    let lap = TapeRise::LapJoint {
        count: 4.0,
        rise: -1.0,
    };
    check(n, "§19.5", bad.clone(), tape_rise(strap(1.0), 0.0));
    check(n, "§19.5", bad.clone(), tape_rise(strap(-1.0), 1000.0));
    check(n, "§19.5", bad.clone(), tape_rise(lap, 1000.0));
    let ok = Strapped {
        measured: 200.0,
        tape: 0.0,
        rise: TapeRise::None,
        diameter: None,
        liquid: None,
        thickness: 0.5,
        service: None,
    };
    assert!(correct_circumference(&ok).is_ok());
    let circ = |section, reason, x: Strapped| check(n, section, reason, correct_circumference(&x));
    circ(
        "§19.3",
        bad.clone(),
        Strapped {
            measured: 0.0,
            ..ok
        },
    );
    circ("§19.3", bad.clone(), Strapped { tape: 200.0, ..ok });
    circ(
        "§19.4",
        bad.clone(),
        Strapped {
            thickness: 0.0,
            ..ok
        },
    );
    circ(
        "§19.5",
        Reason::Missing,
        Strapped {
            rise: strap(1.0),
            ..ok
        },
    );
    circ(
        "§19.6",
        bad.clone(),
        Strapped {
            liquid: Some((-1.0, 1.0)),
            ..ok
        },
    );
    circ(
        "§19.6",
        bad.clone(),
        Strapped {
            service: Some((1.0, -1.0)),
            ..ok
        },
    );
    circ(
        "§19.3 a §19.6",
        bad.clone(),
        Strapped {
            thickness: 1000.0,
            ..ok
        },
    );
    let ring = |thickness| Ring {
        circumference: 200.0,
        thickness,
        height: 90.0,
    };
    check(n, "§B.1.7", Reason::at_least(0, 1), shell(&[], 1.0));
    check(n, "§B.1.7", bad.clone(), shell(&[ring(0.0)], 1.0));
    check(n, "§19.6", bad.clone(), shell(&[ring(0.5)], -1.0));
    check(
        n,
        "§19.7 y Anexo D",
        bad.clone(),
        shell_correction(1.0, -500.0, None, None),
    );
    check(n, "§19.8", bad, tilt_percent(-1.0));
}

#[test]
fn prover_12_2_4() {
    use mpms12_2_4::*;
    let n = Norm::Mpms12_2_4;
    check(n, "§9.4", Reason::at_least(1, 2), range_percent(&[1.0]));
    check(n, "§9.4", Reason::Invalid, range_percent(&[1.0, 0.0]));
    check(n, "§8.1.12", Reason::at_least(0, 1), bpv(&[]));
}

#[test]
fn statistics_13_2_and_13_3() {
    use mpms13_2::*;
    let n = Norm::Mpms13_2;
    let run = |k: usize| vec![1.0; k];
    check(n, "§C.1.1", Reason::at_least(0, 2), limits_from_trials(&[]));
    check(
        n,
        "§C.1.1",
        Reason::at_least(1, 2),
        limits_from_trials(&[run(5)]),
    );
    check(
        n,
        "§C.1.1",
        Reason::at_least(1, 2),
        limits_from_trials(&[run(1), run(1)]),
    );
    check(
        n,
        "§C.1.1",
        Reason::between(4, 5, 5),
        limits_from_trials(&[run(5), run(4)]),
    );
    let mf = [1.0, 1.001];
    check(
        n,
        "§C.1.2",
        Reason::between(11, 2, 10),
        limits_from_range(&mf, &[0.02; 2], 11),
    );
    check(
        n,
        "§C.1.2",
        Reason::at_least(1, 2),
        limits_from_range(&mf[..1], &[0.02], 5),
    );
    check(
        n,
        "§C.1.2",
        Reason::between(1, 2, 2),
        limits_from_range(&mf, &[0.02], 5),
    );
    check(n, "§C.1.3", Reason::at_least(1, 2), limits_xmr(&mf[..1]));
    let n = Norm::Mpms13_3;
    check(
        n,
        "§5.5.5, Ec. 4",
        Reason::at_least(1, 2),
        mpms13_3::type_a(&[1.0]),
    );
    let r = mpms13_3::from_range(0.05, 26);
    check(n, "§5.5.5.2.2 y Anexo E", Reason::between(26, 2, 25), r);
}

#[test]
fn hydrostatic_16_2() {
    use mpms16_2::*;
    let n = Norm::Mpms16_2;
    // Diez metros de agua, con P2 a 2,5 m y P3 a 12 m.
    let ok = Reading {
        unit: Pressure::KPa,
        p1: 98.0,
        density: Density::Sensors { p2: 73.5, h: 2.5 },
        vapor: Some(Vapor {
            p3: 0.0,
            ht: 12.0,
            dv: None,
        }),
        g: 9.80665,
        air: 1.2,
        hb: 0.0,
        ho: 0.0,
    };
    assert!(level(&ok).is_ok());
    let lvl = |section, reason, x: Reading| check(n, section, reason, level(&x));
    lvl("§A.3 y §A.4", Reason::Invalid, Reading { p1: 0.0, ..ok });
    let high_p2 = Density::Sensors { p2: 99.0, h: 2.5 };
    lvl(
        "§A.3",
        Reason::Invalid,
        Reading {
            density: high_p2,
            ..ok
        },
    );
    let vapor = |ht, dv| Some(Vapor { p3: 0.0, ht, dv });
    lvl(
        "§A.4",
        Reason::Invalid,
        Reading {
            vapor: vapor(0.0, None),
            ..ok
        },
    );
    lvl(
        "§A.4",
        Reason::Invalid,
        Reading {
            vapor: vapor(12.0, Some(-1.0)),
            ..ok
        },
    );
    let light = Density::Manual(1.0);
    lvl(
        "§A.4",
        Reason::LightLiquid,
        Reading {
            density: light,
            ..ok
        },
    );
    lvl(
        "§6.1.1 y §A.4",
        Reason::Level,
        Reading {
            vapor: vapor(5.0, None),
            ..ok
        },
    );
    let dry = Density::Sensors { p2: 0.0, h: 12.0 };
    lvl(
        "§5.3 y §6.1.1",
        Reason::P2Uncovered,
        Reading {
            density: dry,
            vapor: None,
            ..ok
        },
    );
    let t = Tank {
        volume: 1000.0,
        heel: 10.0,
        water: 5.0,
        roof: 0.0,
    };
    assert!(mass(&ok, &t).is_ok());
    let m = |section, reason, t: Tank| check(n, section, reason, mass(&ok, &t));
    m("§A.5 a §A.8", Reason::Volumes, Tank { roof: -1.0, ..t });
    m("§A.5", Reason::Volumes, Tank { volume: 10.0, ..t });
    m("§A.7", Reason::Volumes, Tank { water: 11.0, ..t });
    m("§A.8", Reason::Roof, Tank { roof: 1e9, ..t });
    // Un error del nivel pasa igual por la masa.
    assert_eq!(
        mass(&Reading { p1: 0.0, ..ok }, &t).unwrap_err(),
        level(&Reading { p1: 0.0, ..ok }).unwrap_err()
    );
    check(n, "§A.10", Reason::Invalid, accuracy(-0.1, 0.0, 0.1));
}

#[test]
fn marine_17_4_and_17_9() {
    use mpms17_4::*;
    let n = Norm::Mpms17_4;
    let ok = WedgeInput {
        u: 5.0,
        d: 20.0,
        trim: 5.0,
        lbp: 200.0,
        s: 0.5,
        l: 30.0,
        table_volume: None,
        by_head: false,
    };
    assert!(wedge(&ok).is_ok());
    check(
        n,
        "§C.2",
        Reason::Invalid,
        wedge(&WedgeInput { trim: 0.0, ..ok }),
    );
    check(
        n,
        "§C.2.1",
        Reason::GaugePoint,
        wedge(&WedgeInput { u: 31.0, ..ok }),
    );
    check(
        n,
        "§C.1",
        Reason::NoLiquid,
        wedge(&WedgeInput { s: -1.0, ..ok }),
    );
    use mpms17_9::*;
    let n = Norm::Mpms17_9;
    let v = |vessel| Voyage {
        vessel,
        shore: 100.0,
    };
    check(
        n,
        "§5.1",
        Reason::between(21, 1, 20),
        primary(&[v(100.0); 21]),
    );
    check(n, "§6.2", Reason::Invalid, primary(&[v(0.0)]));
    check(n, "§3.18 y §5.2", Reason::AllGross, primary(&[v(90.0)]));
    check(n, "§F.3", Reason::between(0, 1, 20), alternate(&[]));
    check(n, "§F.3", Reason::Invalid, alternate(&[1.0, 0.0]));
}

#[test]
fn truck_18_2() {
    use mpms18_2::*;
    let n = Norm::Mpms18_2;
    let at = "§13.2 y Anexo B";
    let u = |value| Uncertain::new(value, 0.01);
    let run = |opening, closing| Volume::Dynamic {
        opening: u(opening),
        closing: u(closing),
        meter_factor: Uncertain::new(1.0, 0.0),
    };
    let c = Conditions {
        api60: u(42.5),
        t_f: u(48.0),
        p_psig: u(5.5),
        sw: u(0.2),
    };
    let v = run(100.0, 200.0);
    assert!(delivery(&v, &c).is_ok());
    check(n, at, Reason::Invalid, gross_volume(&run(-1.0, 1.0)));
    check(n, at, Reason::NoVolume, gross_volume(&run(2.0, 1.0)));
    check(n, at, Reason::NoVolume, delivery(&run(2.0, 1.0), &c));
    check(n, at, Reason::NoVolume, delivery(&run(1.0, 1.004), &c));
    check(
        n,
        at,
        Reason::Invalid,
        delivery(&v, &Conditions { sw: u(100.0), ..c }),
    );
    let no_density = Conditions {
        api60: u(-140.0),
        ..c
    };
    check(
        Norm::Mpms11_1,
        "§11.1.5.1",
        Reason::Invalid,
        delivery(&v, &no_density),
    );
    // El rango de MPMS 11.1 llega con su propia cita.
    let hot = delivery(&v, &Conditions { t_f: u(400.0), ..c }).unwrap_err();
    assert_eq!(hot, RangeError::Temperature { t_f: 400.0 }.into());
    assert_eq!(hot.cite, Some(Norm::Mpms11_1.at("§11.1.6.1 paso 1")));
}

#[test]
fn evaporation_19_1() {
    use mpms19_1::*;
    let n = Norm::Mpms19_1;
    let tank = |max_level| Tank::Vertical {
        diameter: 100.0,
        shell: 40.0,
        max_level,
        min_level: 1.0,
        average_level: None,
        roof: Roof::Flat,
    };
    let sky = |min| Climate::Ambient {
        max: 70.0,
        min,
        insolation: 1000.0,
        absorptance: 0.2,
        bulk: None,
    };
    let cycles = |max, per_year| Climate::Cycles {
        bulk: 120.0,
        max,
        min: 100.0,
        per_year,
    };
    let values = |average, extremes| VaporPressure::Values { average, extremes };
    let ok = Input {
        tank: tank(39.0),
        climate: sky(50.0),
        pressure: values(1.0, Some((1.1, 0.9))),
        vapor_weight: 60.0,
        crude: true,
        movement: Movement::Throughput(1e5),
        vents: Vents {
            max: 0.03,
            min: -0.03,
            atmosphere: 14.7,
            leaky: false,
        },
    };
    assert!(loss(&ok).is_ok());
    let bad = || Reason::Invalid;
    let l = |section, reason, x: Input| check(n, section, reason, loss(&x));
    l(
        "§4.2.4",
        bad(),
        Input {
            climate: sky(80.0),
            ..ok
        },
    );
    l(
        "§4.2.4",
        bad(),
        Input {
            climate: Climate::Insulated { bulk: NAN },
            ..ok
        },
    );
    l(
        "§4.2.5",
        bad(),
        Input {
            climate: cycles(110.0, 5.0),
            ..ok
        },
    );
    l(
        "§4.2.1",
        bad(),
        Input {
            climate: cycles(130.0, -5.0),
            ..ok
        },
    );
    l(
        "§4.2.2 y §4.2.3",
        Reason::Dimensions,
        Input {
            tank: tank(41.0),
            ..ok
        },
    );
    let flat = Tank::Horizontal {
        length: 0.0,
        diameter: 10.0,
    };
    l(
        "§4.2.2 y §4.2.3",
        Reason::Dimensions,
        Input { tank: flat, ..ok },
    );
    let vacuum = Vents {
        min: -40.0,
        ..ok.vents
    };
    l(
        "§4.2.5",
        bad(),
        Input {
            vents: vacuum,
            ..ok
        },
    );
    l(
        "§4.2.6",
        bad(),
        Input {
            vapor_weight: 0.0,
            ..ok
        },
    );
    l(
        "§4.3.2",
        bad(),
        Input {
            movement: Movement::Throughput(-1.0),
            ..ok
        },
    );
    l(
        "§4.2.4",
        bad(),
        Input {
            pressure: values(-1.0, None),
            ..ok
        },
    );
    l(
        "§4.2.5",
        bad(),
        Input {
            pressure: values(1.0, Some((0.5, 0.9))),
            ..ok
        },
    );
    l(
        "§4.2.5",
        Reason::NeedsExtremes,
        Input {
            pressure: values(1.0, None),
            ..ok
        },
    );
    l(
        "§1",
        Reason::Boiling,
        Input {
            pressure: values(14.7, None),
            ..ok
        },
    );
}

#[test]
fn reconciliation_23_1() {
    use mpms23_1::*;
    let n = Norm::Mpms23_1;
    let bad = || Reason::Invalid;
    let p = Period {
        opening: 1.0,
        receipts: 0.0,
        closing: 1.0,
        deliveries: 1.0,
    };
    check(n, "§4.2", bad(), loss_gain(p, Basis::Receipts));
    check(n, "§4.10", Reason::at_least(0, 1), cumulative(&[]));
    check(n, "§4.10", bad(), cumulative(&[(0.0, 1.0)]));
    check(n, "§4.4.5", Reason::at_least(1, 2), control_limits(&[0.1]));
    check(n, "§4.4.5", bad(), control_limits(&[0.1, NAN]));
    check(
        n,
        "§4.6.4",
        Reason::at_least(1, 2),
        moving_range_limits(&[1.0]),
    );
    check(n, "§4.6.4", bad(), moving_range_unrounded(&[1.0, 0.0]));
    check(n, "§4.6.4", bad(), meter_factor_limits(&[1.0, 0.0]));
    check(n, "§4.6.3", bad(), meter_factor_limits(&[0.0; 24]));
    check(
        n,
        "§A.2",
        Reason::at_least(1, 2),
        least_squares(&[(1.0, 2.0)]),
    );
    check(n, "§A.2", bad(), least_squares(&[(1.0, 2.0), (1.0, 3.0)]));
}
