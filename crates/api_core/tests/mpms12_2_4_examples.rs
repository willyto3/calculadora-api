//! Ejemplos 1 y 2 de API MPMS 12.2.4 (1997, R2022), §13.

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
