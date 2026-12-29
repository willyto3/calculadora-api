//! Ejemplos de API MPMS 4.9.4 (2010, R2021): Anexo B (SI), Anexo C (USC) y Anexo F (tanque).

use api_core::mpms4_9_4::*;
use api_core::mpms12_2_4::range_percent;
use api_core::mpms12_2_5::{Expansion, Steel, Wall};
use api_core::norm::Cited;

fn near(x: f64, want: f64, tol: f64) {
    assert!((x - want).abs() <= tol * 1.001, "{x} contra {want}");
}

const RUNS: [(f64, f64); 3] = [(150_698.0, 25.0), (150_694.0, 26.0), (150_690.0, 27.0)];

fn usc() -> Setup {
    Setup {
        system: System::Usc,
        elevation: 1440.0,
        reference: 7.84,
        weights: 7.20,
        steel: Steel {
            expansion: Expansion::External {
                area: 1.92e-5,
                linear: 6.2e-6,
            },
            wall: Wall::Single {
                id: 20.501,
                wt: 2.525,
                e: 2.8e7,
            },
        },
    }
}

fn si(area: f64, linear: f64) -> Setup {
    Setup {
        system: System::Si,
        elevation: 438.9,
        reference: 7.84,
        weights: 7.20,
        steel: Steel {
            expansion: Expansion::External { area, linear },
            wall: Wall::Single {
                id: 520.73,
                wt: 64.12,
                e: 1.93e8,
            },
        },
    }
}

fn passes(s: &Setup) -> Vec<PassResult> {
    let (air, t, p) = match s.system {
        System::Usc => (77.0, 68.0, 34.0),
        System::Si => (25.0, 20.0, 234.0),
    };
    RUNS.iter()
        .map(|(mass, conductivity)| {
            pass(
                s,
                &Pass {
                    mass: *mass,
                    air,
                    shaft: Some(air),
                    t,
                    p,
                    conductivity: *conductivity,
                },
            )
            .unwrap()
        })
        .collect()
}

fn volumes(x: &[PassResult]) -> Vec<f64> {
    x.iter().map(|x| x.volume).collect()
}

/// Anexo C: cada renglón impreso.
#[test]
fn annex_c_usc() {
    let x = passes(&usc());
    let f = x[0];
    assert_eq!((f.air, f.cbw), (0.001130, 1.000990));
    assert_eq!((f.cts, f.ctsp), (1.000259, 0.999741));
    assert_eq!((f.cpsp, f.cplp), (1.000010, 1.000109));
    for (x, w) in x.iter().zip([
        (0.998220, 150847.191, 151116.200, 151077.061, 151059.085),
        (0.998220, 150843.187, 151112.105, 151072.967, 151054.991),
        (0.998221, 150839.183, 151108.010, 151068.873, 151050.898),
    ]) {
        near(x.water, w.0, 5e-7);
        near(x.true_mass, w.1, 1e-9);
        near(x.dispensed, w.2, 1e-9);
        near(x.wd, w.3, 1e-9);
        near(x.volume, w.4, 1e-9);
    }
    let b = bpv(&volumes(&x)).unwrap();
    near(b, 151054.991, 1e-9);
    near(b / ML_PER_BBL, 0.950107, 5e-7);
    near(b / ML_PER_GAL, 39.9045, 5e-5);
    near(range_percent(&volumes(&x)).unwrap(), 0.0054, 5e-5);
    assert_eq!(f.cite().to_string(), "API MPMS 4.9.4 (2010, R2021) Anexo A");
}

/// Anexo B: el CTS impreso (1,000284) sale con los coeficientes del Anexo C por 1,8. Con los del
/// Anexo B, que están redondeados, da 1,000285 y el volumen baja 0,15 mL (0,0001 %).
#[test]
fn annex_b_si() {
    let x = passes(&si(1.92e-5 * 1.8, 6.2e-6 * 1.8));
    assert_eq!((x[0].air, x[0].cbw), (0.001130, 1.000990));
    assert_eq!((x[0].cts, x[0].ctsp), (1.000284, 0.999716));
    assert_eq!((x[0].cpsp, x[0].cplp), (1.000010, 1.000109));
    for (x, w) in x.iter().zip([151055.307, 151051.214, 151047.120]) {
        near(x.volume, w, 1e-9);
    }
    near(bpv(&volumes(&x)).unwrap(), 151051.214, 1e-9);
    near(range_percent(&volumes(&x)).unwrap(), 0.0054, 5e-5);

    let y = passes(&si(3.46e-5, 1.12e-5));
    assert_eq!(y[0].cts, 1.000285);
    near(bpv(&volumes(&y)).unwrap(), 151051.214 - 0.151, 2e-3);
}

/// Densidades de los Anexos B y C, iguales en los dos sistemas.
#[test]
fn water_densities() {
    for (s, t) in [(System::Si, 20.0), (System::Usc, 68.0)] {
        near(distilled_density(s, t), 0.998206, 5e-7);
        near(seawater_density(s, t), 1.024763, 5e-7);
        near(seawater_conductivity(s, t), 47934.0, 0.5);
        assert_eq!(water_density(s, t, 0.0), 0.998206);
    }
}

/// Anexo F, llenado 1, con agua destilada: factores y masa impresos. El volumen impreso,
/// 151 116,13 mL, no sale de los propios datos del anexo (y el llenado 2 repite los resultados
/// del 1 con otra masa): la diferencia es de 0,1 mL.
#[test]
fn annex_f_tank() {
    let s = Setup {
        steel: Steel {
            expansion: Expansion::Cubical(1.86e-6),
            wall: Wall::Balanced,
        },
        ..usc()
    };
    let x = pass(
        &s,
        &Pass {
            mass: 150_698.0,
            air: 77.0,
            shaft: None,
            t: 68.0,
            p: 0.0,
            conductivity: 0.0,
        },
    )
    .unwrap();
    assert_eq!((x.air, x.water, x.cbw), (0.001130, 0.998206, 1.000990));
    assert_eq!((x.cts, x.ctsp), (1.000015, 0.999985));
    assert_eq!((x.cpsp, x.cplp), (1.0, 1.0));
    near(x.true_mass, 150847.2, 0.05);
    near(x.volume, 151116.13, 0.11);
}

#[test]
fn rejects_impossible_data() {
    let x = Pass {
        mass: 150_698.0,
        air: 77.0,
        shaft: None,
        t: 68.0,
        p: 34.0,
        conductivity: 0.0,
    };
    assert!(pass(&usc(), &x).is_ok());
    assert!(pass(&usc(), &Pass { mass: 0.0, ..x }).is_err());
    assert!(
        pass(
            &usc(),
            &Pass {
                conductivity: -1.0,
                ..x
            }
        )
        .is_err()
    );
    assert!(
        pass(
            &Setup {
                weights: 0.0,
                ..usc()
            },
            &x
        )
        .is_err()
    );
    assert_eq!(bpv(&[]), None);
}
