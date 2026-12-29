//! Ejemplos de API MPMS 12.2.5 (2001, R2016) §13: juego I de cada uno. Los 135 cálculos de los
//! doce juegos se comprobaron aparte. Con agua sale lo impreso; con crudo y gasolina la norma usa
//! las tablas de 1980 y aquí van CTL y CPL de MPMS 11.1-2004, así que los factores cambian a lo
//! sumo en 0,000003 y los volúmenes en 0,0002 bbl.

use api_core::Group;
use api_core::calculator::{BaseKind, rho60_from_base};
use api_core::mpms12_2_5::*;
use api_core::norm::Cited;

fn near(x: f64, want: f64, tol: f64) {
    assert!((x - want).abs() <= tol * 1.001, "{x} contra {want}");
}

fn oil(group: Group, api: f64) -> Liquid {
    Liquid::Hydrocarbon {
        group,
        rho60: rho60_from_base(BaseKind::Api60, api, group).unwrap().rho60,
    }
}

fn steel(gc: f64, id: f64, wt: f64, e: f64) -> Steel {
    Steel {
        expansion: Expansion::Cubical(gc),
        wall: Wall::Single { id, wt, e },
    }
}

fn at(t: f64, p: f64) -> State {
    State { t, p }
}

/// Temperatura en el probador, pulsos y temperatura en el medidor: ejemplos 1 y 4.
const RUNS: [(f64, f64, f64); 5] = [
    (71.1, 28402.0, 71.2),
    (71.1, 28405.0, 71.2),
    (71.2, 28404.0, 71.3),
    (71.3, 28404.0, 71.3),
    (71.3, 28403.0, 71.3),
];

fn crude_runs() -> Vec<MasterRun> {
    RUNS.iter()
        .map(|(tp, pulses, tm)| MasterRun {
            bpv: 3.38126,
            pulses: *pulses,
            prover: at(*tp, 94.0),
            td: None,
            meter: at(*tm, 100.0),
        })
        .collect()
}

/// §13.1.1: factor de cada corrida con crudo y su promedio; §13.4.1: promedio de los datos.
#[test]
fn master_meter_factor_with_crude() {
    let s = steel(26.5e-6, 10.020, 0.365, 28e6);
    let l = oil(Group::Crude, 40.7);
    let want = [1.000422, 1.000315, 1.000354, 1.000306, 1.000342];
    let mut all = Vec::new();
    for (r, w) in crude_runs().iter().zip(want) {
        let x = master_run(l, &s, 8400.0, r).unwrap();
        near(x.mmf, w, 3e-6);
        all.push(x.mmf);
        assert_eq!(
            x.cite().to_string(),
            "API MPMS 12.2.5 (2001, R2016) §12.1.1"
        );
    }
    let first = master_run(l, &s, 8400.0, &crude_runs()[0]).unwrap();
    assert_eq!(first.prover.cts, 1.000294);
    assert_eq!(first.prover.cps, 1.000092);
    assert_eq!(first.iv, 3.38119);
    near(first.prover.ccf, 0.995287, 3e-6);
    near(mean_factor(&all).unwrap(), 1.000348, 3e-6);
    assert!(within(range_percent(&all).unwrap()));

    let a = average_run(&crude_runs()).unwrap();
    assert_eq!((a.prover.t, a.meter.t), (71.2, 71.3));
    near(a.pulses, 28403.6, 1e-9);
    near(master_run(l, &s, 8400.0, &a).unwrap().mmf, 1.000369, 3e-6);
}

/// §13.1.1: corridas del probador de campo y BPV de los tres juegos.
#[test]
fn field_prover_with_crude() {
    let mmf = mean_factor(&[1.000348, 1.000197]).unwrap();
    assert_eq!(mmf, 1.000273);
    near(drift_percent(1.000348, 1.000197), 0.0151, 1e-9);
    let s = steel(18.6e-6, 19.25, 0.375, 30e6);
    let mut all = Vec::new();
    for (n, tm, tp, w) in [
        (262_612.0, 71.4, 71.2, 31.2595),
        (262_590.0, 71.6, 71.4, 31.2568),
        (262_604.0, 71.8, 71.6, 31.2584),
    ] {
        let x = FieldPass {
            pulses: n,
            meter: at(tm, 100.0),
            prover: at(tp, 88.0),
        };
        let y = field_pass(oil(Group::Crude, 40.7), &s, 8400.0, mmf, &x).unwrap();
        near(y.vb, w, 2e-4);
        all.push(y.vb);
    }
    near(mean_volume(&all).unwrap(), 31.2582, 2e-4);
    for (sets, bpv) in [
        ([31.2582, 31.2571, 31.2597], 31.2583),
        ([125.0919, 125.0868, 125.0858], 125.0882),
        ([31.2479, 31.2466, 31.2457], 31.2467),
        ([31.2587, 31.2571, 31.2606], 31.2588),
    ] {
        assert_eq!(mean_volume(&sets), Some(bpv));
        assert!(within(range_percent(&sets).unwrap()));
    }
}

/// §13.2.1: gasolina y probador maestro de volumen pequeño con detectores externos.
#[test]
fn small_volume_master_prover() {
    let s = Steel {
        expansion: Expansion::External {
            area: 12e-6,
            linear: 0.8e-6,
        },
        wall: Wall::Single {
            id: 12.25,
            wt: 0.875,
            e: 28.5e6,
        },
    };
    let r = MasterRun {
        bpv: 0.357249,
        pulses: 749.965,
        prover: at(52.0, 95.0),
        td: Some(57.0),
        meter: at(52.2, 100.0),
    };
    let x = master_run(oil(Group::Product, 57.2), &s, 2100.0, &r).unwrap();
    assert_eq!((x.prover.cts, x.prover.cps), (0.999902, 1.000047));
    near(x.mmf, 1.000393, 3e-6);
}

/// §13.3.1: agua, con un tanque como probador maestro.
#[test]
fn water_and_open_tank() {
    let tank = Steel {
        expansion: Expansion::Cubical(18.6e-6),
        wall: Wall::Balanced,
    };
    let mut all = Vec::new();
    for (tp, n, tm, w) in [
        (71.1, 200_014.0, 71.2, 1.000034),
        (71.1, 200_035.0, 71.2, 0.999929),
        (71.2, 200_028.0, 71.3, 0.999966),
        (71.3, 200_028.0, 71.3, 0.999954),
        (71.3, 200_021.0, 71.3, 0.999992),
    ] {
        let r = MasterRun {
            bpv: 23.8095,
            pulses: n,
            prover: at(tp, 0.0),
            td: None,
            meter: at(tm, 35.0),
        };
        let x = master_run(Liquid::Water, &tank, 8400.0, &r).unwrap();
        near(x.mmf, w, 1e-9);
        all.push(x.mmf);
    }
    assert_eq!(mean_factor(&all), Some(0.999975));
    let x = FieldPass {
        pulses: 262_612.0,
        meter: at(71.4, 100.0),
        prover: at(71.2, 88.0),
    };
    let y = field_pass(
        Liquid::Water,
        &steel(18.6e-6, 19.25, 0.375, 30e6),
        8400.0,
        0.999894,
        &x,
    )
    .unwrap();
    assert_eq!((y.isv, y.vb), (31.2692, 31.2492));
    assert_eq!((y.meter.ccf, y.prover.ccf), (1.000189, 1.000641));
}

#[test]
fn rounding_and_problems() {
    // Tabla 9: 0.xxxxxx, A.xxxxx y AB.xxxx.
    assert_eq!(round_volume(0.3572491), 0.357249);
    assert_eq!(round_volume(3.381264), 3.38126);
    assert_eq!(round_volume(31.25825), 31.2583);
    assert!(!within(0.0206) && within(0.0204));
    let s = steel(26.5e-6, 10.0, 0.0, 28e6);
    let r = crude_runs()[0];
    let l = oil(Group::Crude, 40.7);
    assert!(master_run(l, &s, 8400.0, &r).is_err());
    let ok = steel(26.5e-6, 10.0, 0.365, 28e6);
    assert!(master_run(l, &ok, 0.0, &r).is_err());
    assert!(master_run(l, &ok, 8400.0, &MasterRun { bpv: -1.0, ..r }).is_err());
    assert_eq!(average_run(&[]), None);
}
