//! Ejemplos 1, 2 y 4 de API MPMS 12.2.4 (1997, R2022), §13.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms12_2_4::*;

fn run(
    bmv: &[f64],
    fills: &[(f64, f64, f64)],
    g: f64,
    tp: f64,
    pp: f64,
    k: (f64, f64, f64, f64),
) -> PassResult {
    let (gc, id, e, wt) = k;
    pass(&PassInput {
        fills: bmv
            .iter()
            .zip(fills)
            .map(|(b, (sr, ttm, ctdw))| Fill {
                bmv: *b,
                sr: *sr,
                ttm: *ttm,
                gcm: g,
                ctdw: *ctdw,
            })
            .collect(),
        tp,
        pp,
        gc,
        id,
        e,
        wt,
        tb: 60.0,
        f: F_USC,
        double_wall: false,
    })
}

#[test]
fn example_1_unidirectional() {
    // Probador de acero al carbono; medidas de prueba de inoxidable 316.
    let k = (0.0000186, 5.761, 30e6, 0.432);
    let bmv = [6931.27, 1155.23, 11551.50, 1155.23];
    let g = 0.0000265;
    let passes = [
        (
            86.0,
            [
                (-4.0, 86.4, 0.999932),
                (0.0, 86.5, 0.999915),
                (69.0, 86.4, 0.999932),
                (11.5, 86.5, 0.999915),
            ],
            20869.8200,
        ),
        (
            86.5,
            [
                (-5.0, 87.0, 0.999915),
                (-0.5, 87.0, 0.999915),
                (70.0, 87.0, 0.999915),
                (12.5, 87.0, 0.999915),
            ],
            20870.1460,
        ),
        (
            87.5,
            [
                (-6.0, 87.7, 0.999965),
                (0.0, 87.8, 0.999948),
                (72.0, 87.9, 0.999931),
                (11.0, 87.9, 0.999931),
            ],
            20870.7816,
        ),
    ];
    let mut v = Vec::new();
    for (tp, fills, want) in passes {
        let p = run(&bmv, &fills, g, tp, 39.0, k);
        assert_eq!((p.cpsp, p.cplp), (1.000017, 1.000125));
        assert_eq!(p.wdzb, want);
        v.push(p.wdzb);
    }
    assert_eq!(r(range_percent(&v).unwrap(), 0.001), 0.005);
    let b = bpv(&v).unwrap();
    assert_eq!(b, 20870.2492);
    assert_eq!(r(b / 231.0, 1e-4), 90.3474);
    assert_eq!(r(b / 9702.0, 1e-5), 2.15113);
    assert_eq!(r(b * 0.016387064 * cts(59.0, 60.0, k.0), 0.001), 341.996);
}

#[test]
fn example_2_bidirectional() {
    // Probador bidireccional de inoxidable 316: el volumen es la suma de ida y vuelta.
    let k = (0.0000265, 10.020, 28e6, 0.365);
    let bmv = [4845.87, 11547.80, 4845.87];
    let g = 0.0000265;
    let passes = [
        (
            55.8,
            [
                (2.0, 55.6, 1.000014),
                (-48.0, 55.6, 1.000014),
                (-10.5, 55.6, 1.000014),
            ],
            21179.6724,
        ),
        (
            56.1,
            [
                (2.0, 55.8, 1.000022),
                (-11.0, 55.9, 1.000015),
                (-20.0, 55.6, 1.000036),
            ],
            21207.2762,
        ),
        (
            56.2,
            [
                (2.0, 56.2, 1.000000),
                (-46.0, 56.2, 1.000000),
                (-10.0, 55.6, 1.000043),
            ],
            21182.1331,
        ),
        (
            56.2,
            [
                (1.0, 56.2, 1.000000),
                (-19.0, 56.2, 1.000000),
                (-9.5, 55.6, 1.000043),
            ],
            21208.6287,
        ),
        (
            56.4,
            [
                (3.5, 56.2, 1.000015),
                (-50.0, 56.5, 0.999993),
                (-7.5, 55.6, 1.000058),
            ],
            21182.1628,
        ),
        (
            56.5,
            [
                (-8.0, 56.3, 1.000015),
                (-19.0, 56.6, 0.999993),
                (-1.5, 55.6, 1.000066),
            ],
            21207.7040,
        ),
    ];
    let mut w = Vec::new();
    for (tp, fills, want) in passes {
        let p = run(&bmv, &fills, g, tp, 40.0, k);
        assert_eq!(p.wdzb, want, "pasada a {tp} °F");
        w.push(p.wdzb);
    }
    let trips: Vec<f64> = w.chunks(2).map(|c| r(c[0] + c[1], 1e-4)).collect();
    assert_eq!(trips, vec![42386.9486, 42390.7618, 42389.8668]);
    let one_way: Vec<f64> = w.iter().step_by(2).copied().collect();
    let back: Vec<f64> = w.iter().skip(1).step_by(2).copied().collect();
    assert_eq!(r(range_percent(&one_way).unwrap(), 0.001), 0.012);
    assert_eq!(r(range_percent(&back).unwrap(), 0.001), 0.006);
    assert_eq!(r(range_percent(&trips).unwrap(), 0.001), 0.009);
    assert_eq!(bpv(&trips).unwrap(), 42389.1924);
    assert_eq!(r(bpv(&trips).unwrap() / 9702.0, 1e-5), 4.36912);
}

/// Ejemplo 4 (§13.4): tanque abierto de acero al carbono con dos medidas de 500 gal de distinto
/// acero (cada una con su Gcm). Dos corridas para el BPV y una más tras ajustar las escalas.
#[test]
fn example_4_open_tank() {
    let tank = |tp: f64, fills: [(f64, f64, f64, f64, f64); 2]| {
        pass(&PassInput {
            fills: fills
                .iter()
                .map(|&(bmv, sr, ttm, ctdw, gcm)| Fill {
                    bmv,
                    sr,
                    ttm,
                    gcm,
                    ctdw,
                })
                .collect(),
            tp,
            pp: 0.0,
            gc: 0.0000186,
            id: 0.0,
            e: 1.0,
            wt: 1.0,
            tb: 60.0,
            f: F_USC,
            double_wall: true,
        })
    };
    let (a, b) = ((116202.20, 0.0000186), (115502.50, 0.0000265));
    let runs = [
        tank(
            70.2,
            [
                (a.0, -300.0, 70.4, 0.999976, a.1),
                (b.0, -280.0, 70.6, 0.999951, b.1),
            ],
        ),
        tank(
            72.5,
            [
                (a.0, -300.0, 72.6, 0.999987, a.1),
                (b.0, -490.0, 72.8, 0.999961, b.1),
            ],
        ),
        tank(
            73.6,
            [
                (a.0, -300.0, 73.8, 0.999973, a.1),
                (b.0, -345.0, 74.0, 0.999947, b.1),
            ],
        ),
    ];
    let w: Vec<f64> = runs.iter().map(|x| x.wdzb).collect();
    assert_eq!(w, vec![231127.1048, 230921.0146, 231064.5187]);
    assert_eq!((runs[0].cpsp, runs[0].cplp), (1.0, 1.0));
    let gal = |x: f64| x * IN3_PER_GAL;
    let cpv = |w: f64, srl: f64| tank_cpv(w, gal(1000.60), gal(srl), gal(1000.0));
    let v = [cpv(w[0], -0.20), cpv(w[1], 0.60)];
    assert_eq!(v.map(|x| r(x, 0.1)), [230942.3, 230921.0]);
    assert_eq!(r(range_percent(&v).unwrap(), 0.001), 0.009);
    let mean = bpv(&v).unwrap();
    assert_eq!(r(mean, 0.1), 230931.7);
    assert_eq!(r((mean / gal(1000.0) - 1.0) * 100.0, 0.001), -0.030);
    // Corrida de comprobación con las escalas ya ajustadas.
    assert_eq!(r(cpv(w[2], 0.40), 0.1), 231018.3);
}

/// Tabla 8: los decimales del BPV dependen de su tamaño (ejemplo 3: 0,358776 bbl).
#[test]
fn table_8_decimals() {
    let e3 = 3480.8480;
    let bbl = e3 / IN3_PER_BBL;
    assert_eq!(r(bbl, 10f64.powi(-(bbl_decimals(bbl) as i32))), 0.358776);
    assert_eq!([0.5, 2.2, 23.8, 238.0].map(bbl_decimals), [6, 5, 4, 4]);
    assert_eq!([5.0, 90.3, 183.5, 1000.0].map(gal_decimals), [5, 4, 3, 2]);
}
