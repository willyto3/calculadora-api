//! Ejemplos de API MPMS 11.5.1 y 11.5.3 (2009): gasolina de 58,61 °API y de 743,57 kg/m³ a
//! 15 °C. Solo valores sueltos de los ejemplos, no tablas.

use api_core::mpms11_1::Group;
use api_core::mpms11_5::{
    Densities, DensityBasis, GAL_L, QtyUnit, air_density, convert, densities, factors,
    round_half_up, significant, vacuum_density,
};

/// Posición de una unidad en el resultado de `convert`.
fn at(u: QtyUnit) -> usize {
    QtyUnit::ALL.iter().position(|x| *x == u).unwrap()
}

#[test]
fn example_11_5_1_gasoline_58_61_api() {
    let d = densities(58.61, DensityBasis::Api60, Group::Product).unwrap();
    // §4.3: VCF de la tabla 6B a 59 °F y D15.
    assert_eq!(d.vcf, 1.00068);
    assert!(!d.vcf_from_15);
    assert_eq!(round_half_up(d.kgm3_15, 0.01), 744.08);
    // §4.4 a §4.20: factores en vacío, con las 10 cifras de la norma.
    let f = factors(&d, false);
    for (name, x, want) in [
        ("lb/gal §4.4", f.lb_per_gal, "6.205421857"),
        ("gal/lb §4.5", f.gal_per_lb, "0.1611493986"),
        ("ST/bbl §4.8", f.st_per_bbl, "0.1303138590"),
        ("LT/bbl §4.12", f.lt_per_bbl, "0.1163516598"),
        ("MT/bbl §4.15", f.mt_per_bbl, "0.1182187443"),
        ("L15/bbl60 §4.20", f.l15_per_bbl60, "158.8792570"),
    ] {
        assert_eq!(significant(x, 10), want, "{name}");
    }
    // ST/1000 gal (§4.6) y LT/1000 gal (§4.10), por las libras de cada tonelada; MT/1000 gal
    // (§4.14), con los litros de un galón, y bbl/ST (§4.9).
    assert_eq!(
        significant(f.lb_per_gal * 1000.0 / 2000.0, 10),
        "3.102710928"
    );
    assert_eq!(
        significant(f.lb_per_gal * 1000.0 / 2240.0, 10),
        "2.770277615"
    );
    assert_eq!(significant(d.kgm3_60 / 1000.0 * GAL_L, 10), "2.814732007");
    assert_eq!(significant(1.0 / f.st_per_bbl, 10), "7.673780883");
    assert_eq!(significant(f.l15_per_bbl60 / 42.0, 10), "3.782839453");
    // §4.4: 24 386 gal = 151 325 lb; §4.8 y §4.15: 361 901 bbl = 47 160,7159 ST y
    // 42 783,4818 MT.
    let q = convert(&d, 24386.0, QtyUnit::Gal60, false).unwrap();
    assert_eq!(round_half_up(q[at(QtyUnit::Lb)], 0.1), 151325.4);
    let q = convert(&d, 361901.0, QtyUnit::Bbl60, false).unwrap();
    assert_eq!(round_half_up(q[at(QtyUnit::St)], 0.0001), 47160.7159);
    assert_eq!(round_half_up(q[at(QtyUnit::Mt)], 0.0001), 42783.4818);
    // Ida y vuelta: las 42 783,48 MT vuelven a ser 361 901 bbl.
    let back = convert(&d, q[at(QtyUnit::Mt)], QtyUnit::Mt, false).unwrap();
    assert!((back[at(QtyUnit::Bbl60)] - 361901.0).abs() < 1e-6);
}

#[test]
fn example_11_5_3_gasoline_743_57_at_15c() {
    let d = densities(743.57, DensityBasis::Kgm3At15, Group::Product).unwrap();
    // §4.2: VCF de la tabla 54B a 60 °F, D60 y °API.
    assert_eq!(d.vcf, 0.99932);
    assert!(d.vcf_from_15);
    assert_eq!(round_half_up(d.kgm3_60, 0.01), 743.06);
    assert_eq!(round_half_up(d.api60, 0.01), 58.74);
    // §4.5 y §4.6: densidad en aire y su inversa.
    assert_eq!(round_half_up(air_density(743.57), 0.01), 742.48);
    assert_eq!(round_half_up(vacuum_density(742.48), 0.01), 743.57);
    // 10 L a 15 °C pesan 7,4248 kg en báscula, 10,9 g menos que en vacío.
    let air = convert(&d, 10.0, QtyUnit::LAt15, true).unwrap();
    let vac = convert(&d, 10.0, QtyUnit::LAt15, false).unwrap();
    assert_eq!(round_half_up(air[at(QtyUnit::Kg)], 0.0001), 7.4248);
    assert_eq!(
        round_half_up((vac[at(QtyUnit::Kg)] - air[at(QtyUnit::Kg)]) * 1000.0, 0.1),
        10.9
    );
    // §4.7: m³ a 15 °C por tonelada métrica, en vacío.
    assert_eq!(significant(factors(&d, false).m3_per_mt, 10), "1.344863295");
}

#[test]
fn relative_density_and_crude_paths_agree() {
    // DR 60/60 °F (11.5.2) da lo mismo que su °API (11.5.1).
    let a = densities(32.0, DensityBasis::Api60, Group::Crude).unwrap();
    let r = densities(a.rd60, DensityBasis::Rd60, Group::Crude).unwrap();
    assert!((a.kgm3_15 - r.kgm3_15).abs() < 1e-9);
    // En vacío, un volumen a 60 °F y su equivalente a 15 °C dan la misma masa.
    let q = convert(&a, 1000.0, QtyUnit::Bbl60, false).unwrap();
    let q2 = convert(&a, q[at(QtyUnit::M3At15)], QtyUnit::M3At15, false).unwrap();
    assert!((q[at(QtyUnit::Mt)] - q2[at(QtyUnit::Mt)]).abs() < 1e-9);
    // Una densidad fuera de MPMS 11.1 no tiene VCF.
    assert!(densities(400.0, DensityBasis::Kgm3At15, Group::Crude).is_err());
}

/// Un valor pequeño negativo redondea a 0,00 sin signo («-0,00» antes).
#[test]
fn rounding_has_no_negative_zero() {
    let z = api_core::mpms11_5::round_half_up(-0.001, 0.01);
    assert_eq!(format!("{z:.2}"), "0.00");
    assert_eq!(api_core::mpms11_5::round_half_up(-2.675, 0.01), -2.68);
}

/// Los factores de §4 de cada parte que da la app, impresos en la norma: lb/gal, gal/lb, ST/bbl,
/// LT/bbl, MT/bbl, bbl/MT y L15/bbl60. Con las constantes de 10 cifras de §5.1 salen todos hasta
/// la última; con las unidades exactas bbl/MT daba 8,458895465.
#[test]
fn factors_match_every_printed_digit() {
    let g = Group::Product;
    let check = |d: &Densities, want: [&str; 7]| {
        let f = factors(d, false);
        let got = [
            f.lb_per_gal,
            f.gal_per_lb,
            f.st_per_bbl,
            f.lt_per_bbl,
            f.mt_per_bbl,
            f.bbl_per_mt,
            f.l15_per_bbl60,
        ];
        for (x, w) in got.iter().zip(want) {
            if !w.is_empty() {
                assert_eq!(significant(*x, 10), w);
            }
        }
    };
    // 11.5.1, 58,61 °API.
    let api = densities(58.61, DensityBasis::Api60, g).unwrap();
    check(
        &api,
        [
            "6.205421857",
            "0.1611493986",
            "0.1303138590",
            "0.1163516598",
            "0.1182187443",
            "8.458895467",
            "158.8792570",
        ],
    );
    // 11.5.2, DR 0,74431.
    let rd = densities(0.74431, DensityBasis::Rd60, g).unwrap();
    check(
        &rd,
        [
            "6.205455805",
            "0.1611485170",
            "0.1303145719",
            "0.1163522964",
            "0.1182193910",
            "8.458849191",
            "158.8792570",
        ],
    );
    // 11.5.3, 743,57 kg/m³ a 15 °C (no imprime MT/bbl ni L/bbl).
    let d15 = densities(743.57, DensityBasis::Kgm3At15, g).unwrap();
    check(
        &d15,
        [
            "6.201172722",
            "0.1612598205",
            "0.1302246272",
            "0.1162719885",
            "",
            "8.464691627",
            "",
        ],
    );
    // Inversos que imprime la norma: bbl/ST (§4.9) y bbl/LT (§4.13).
    let inv = |d: &Densities| {
        let f = factors(d, false);
        [f.st_per_bbl, f.lt_per_bbl].map(|x| significant(1.0 / x, 10))
    };
    assert_eq!(inv(&api), ["7.673780883", "8.594634588"]);
    assert_eq!(inv(&rd), ["7.673738903", "8.594587570"]);
    assert_eq!(inv(&d15), ["7.679039071", "8.600523759"]);
}

/// Cantidades impresas de 11.5.1, 11.5.2 y 11.5.3 que faltaban: LT, y m³ por ST y LT.
#[test]
fn printed_quantities_of_the_three_parts() {
    let g = Group::Product;
    let api = densities(58.61, DensityBasis::Api60, g).unwrap();
    let rd = densities(0.74431, DensityBasis::Rd60, g).unwrap();
    let d15 = densities(743.57, DensityBasis::Kgm3At15, g).unwrap();
    use QtyUnit::*;
    for (d, q, from, to, want) in [
        // 11.5.1 §4.11, §4.12, §4.13, §4.17 y §4.18.
        (&api, 361901.0, Bbl60, Lt, 42107.7820),
        (&api, 42107.7821, Lt, Bbl60, 361901.0),
        (&api, 47160.7159, St, M3At15, 57498.562),
        (&api, 42107.7821, Lt, M3At15, 57498.562),
        // 11.5.2.
        (&rd, 361901.0, Bbl60, St, 47160.9739),
        (&rd, 361901.0, Bbl60, Lt, 42108.0124),
        (&rd, 361901.0, Bbl60, Mt, 42783.7158),
        (&rd, 42783.7158, Mt, Bbl60, 361901.0),
        (&rd, 47160.9739, St, M3At15, 57498.562),
        (&rd, 42108.0124, Lt, M3At15, 57498.562),
        // 11.5.3 §4.7, §4.8, §4.9 y los barriles y galones.
        (&d15, 42783.4816, Mt, M3At15, 57537.934),
        (&d15, 47160.7157, St, M3At15, 57537.934),
        (&d15, 42107.7819, Lt, M3At15, 57537.934),
        (&d15, 57537.934, M3At15, Lt, 42107.7818),
        (&d15, 361902.72, Bbl60, St, 47128.6468),
        (&d15, 42079.1489, Lt, Bbl60, 361902.72),
        (&d15, 57498.808, M3At15, Bbl60, 361902.72),
    ] {
        let got = convert(d, q, from, false).unwrap()[at(to)];
        assert_eq!(round_half_up(got, to.increment()), want, "{q} {from:?}");
    }
}

/// En aire desde °API o DR, los m³ a 15 °C salen con las Ec. 31 y 33 de 11.5.1 y 11.5.2: la
/// densidad en aire a 60 °F por el VCF. Antes se usaba la densidad en aire a 15 °C de 11.5.3
/// (57 582,749 m³). La norma no trae ejemplo numérico en aire: el esperado es su ecuación.
#[test]
fn in_air_from_api_follows_eq_31() {
    let d = densities(58.61, DensityBasis::Api60, Group::Product).unwrap();
    let q = convert(&d, 47160.7159, QtyUnit::St, true).unwrap();
    let per_st = (1.0 / 1.00068) / ((141.3819577 / (58.61 + 131.5) - 0.001199407795) * 1.102311311);
    assert!((q[at(QtyUnit::M3At15)] - 47160.7159 * per_st).abs() < 1e-3);
    assert_eq!(round_half_up(q[at(QtyUnit::M3At15)], 1e-3), 57582.812);
    // Un volumen a 60 °F y su equivalente a 15 °C pesan ahora lo mismo en aire.
    let q = convert(&d, 1000.0, QtyUnit::Bbl60, true).unwrap();
    let back = convert(&d, q[at(QtyUnit::M3At15)], QtyUnit::M3At15, true).unwrap();
    assert!((q[at(QtyUnit::Mt)] - back[at(QtyUnit::Mt)]).abs() < 1e-9);
    assert!((factors(&d, true).mt_per_m3 * 1000.0 - d.air_15()).abs() < 1e-9);
    // Desde kg/m³ a 15 °C (11.5.3) no cambia.
    let d = densities(743.57, DensityBasis::Kgm3At15, Group::Product).unwrap();
    assert_eq!(d.air_15(), air_density(743.57));
}
