//! Ejemplos de API MPMS 2.2A (2019): Tabla A.2, Anexo B (cinta, circunferencias, anillos),
//! §19.8 y Anexo D. Al final, resultados de una segunda implementación en Python (unidades
//! coherentes en pulgadas), congelados.

use api_core::mpms2_2a::*;
use api_core::mpms11_5::round_half_up as r;

/// Tabla A.2: los cuatro tanques.
#[test]
fn table_a2_intervals() {
    for (vl1, vh1, vl2, vh2, shift, calc, years) in [
        (4429.75, 65089.96, 4395.00, 65063.22, 0.013, 27.83, 25),
        (14382.68, 187931.69, 15098.44, 188807.28, 0.092, 14.67, 15),
        (2015.86, 18644.54, 2019.04, 18664.37, 0.100, 13.33, 13),
        (4887.65, 28104.39, 4876.09, 28130.99, 0.164, 2.67, 5),
    ] {
        let x = recalibration(vl1, vh1, vl2, vh2).unwrap();
        assert_eq!(x.shift_reported, shift);
        assert_eq!(r(x.raw_years, 0.01), calc);
        assert_eq!(x.years, years);
    }
}

/// Límites de la Tabla A.1: 0,030 % da 25 años y 0,150 % da 5; un corrimiento negativo cuenta
/// por su valor absoluto.
#[test]
fn interval_limits() {
    let years = |s: f64| recalibration(0.0, 100_000.0, 0.0, 100_000.0 + 1000.0 * s);
    assert_eq!(years(0.0).unwrap().years, 25);
    assert_eq!(years(0.030).unwrap().years, 25);
    assert_eq!(years(0.031).unwrap().years, 25);
    assert_eq!(years(0.033).unwrap().years, 24);
    assert_eq!(years(0.149).unwrap().years, 5);
    assert_eq!(years(0.150).unwrap().years, 5);
    assert_eq!(years(-0.100).unwrap().years, 13);
    assert_eq!(recalibration(10.0, 10.0, 0.0, 5.0), None);
    assert_eq!(recalibration(-1.0, 10.0, 0.0, 5.0), None);
    assert_eq!(recalibration(f64::NAN, 10.0, 0.0, 5.0), None);
}

/// B.1.1 y B.1.2: la cinta de trabajo lee 0,0154 ft de más.
#[test]
fn annex_b_working_tape() {
    let x = tape_correction(210.6900, 210.68, 100.0026, 68.0).unwrap();
    assert_eq!(r(x.master_certified, 1e-4), 210.6855);
    assert_eq!(r(x.factor, 1e-7), 0.9999484);
    assert_eq!(r(x.master_60, 1e-4), 210.6746);
    assert_eq!(x.correction, 0.0154);
}

/// §7.3 c), ejemplos 1 y 2: las dos cintas a la misma temperatura y la maestra sin error.
#[test]
fn section_7_3_working_tape() {
    let c = |working: f64| {
        tape_correction(working, 314.515, 100.0, 60.0)
            .unwrap()
            .correction
    };
    assert_eq!((c(314.475), c(314.590)), (-0.040, 0.075));
}

const BUTT_1: TapeRise = TapeRise::ButtStrap {
    count: 14.0,
    rise: 1.0,
    width: 13.0,
};
const BUTT_2: TapeRise = TapeRise::ButtStrap {
    count: 14.0,
    rise: 0.75,
    width: 10.0,
};
const LAP_3: TapeRise = TapeRise::LapJoint {
    count: 14.0,
    rise: 0.3125,
};
const LAP_4: TapeRise = TapeRise::LapJoint {
    count: 14.0,
    rise: 0.25,
};

/// Tabla B.2: las siete circunferencias, con cada corrección (B.1.3 a B.1.5).
#[test]
fn table_b2_circumferences() {
    for (measured, rise, liquid, t, w_rise, w_head, w_plate, internal) in [
        (210.690, BUTT_1, None, 0.5, 0.1474, 0.0, 0.2618, 210.2654),
        (
            210.665,
            BUTT_2,
            Some(31.2917),
            0.4375,
            0.0930,
            0.0904,
            0.2291,
            210.2371,
        ),
        (
            210.630,
            LAP_3,
            Some(23.3334),
            0.3125,
            0.0068,
            0.0944,
            0.1636,
            210.3498,
        ),
        (
            210.610,
            LAP_4,
            Some(15.2084),
            0.25,
            0.0048,
            0.0769,
            0.1309,
            210.3820,
        ),
        (
            210.605,
            LAP_4,
            Some(7.2501),
            0.25,
            0.0048,
            0.0366,
            0.1309,
            210.4173,
        ),
        (
            210.590,
            LAP_4,
            Some(0.8835),
            0.25,
            0.0048,
            0.0045,
            0.1309,
            210.4344,
        ),
        (
            210.575,
            TapeRise::None,
            None,
            0.25,
            0.0,
            0.0,
            0.1309,
            210.4287,
        ),
    ] {
        let x = correct_circumference(&Strapped {
            measured,
            tape: 0.0154,
            rise,
            diameter: Some(804.0),
            liquid: liquid.map(|h| (1.0, h)),
            thickness: t,
            service: None,
        })
        .unwrap();
        assert_eq!((x.rise, x.head, x.plate), (w_rise, w_head, w_plate));
        assert_eq!(r(x.internal, 1e-4), internal);
        assert_eq!(x.full, None);
    }
}

/// B.1.6: las mismas circunferencias con el anillo lleno de un líquido de 60 °API. La E y la C
/// se comprueban con la suma: la norma imprime «10.4173 + 0.0037 = 10.4210» sin el 2 inicial.
#[test]
fn annex_b16_ring_full() {
    for (internal, h, t, stretch, full) in [
        (210.2371, 7.9583, 0.4375, 0.0169, 210.2540),
        (210.3498, 8.125, 0.3125, 0.0242, 210.3740),
        (210.3820, 7.9583, 0.25, 0.0297, 210.4117),
        (210.4173, 1.0, 0.25, 0.0037, 210.4210),
        (210.4344, 1.5917, 0.25, 0.0059, 210.4405),
        (210.4287, 1.6084, 0.25, 0.0060, 210.4347),
    ] {
        let s = r(head_stretch(0.7389, h, internal, t), 1e-4);
        assert_eq!(s, stretch);
        // F imprime 210,4405; la suma de sus propios datos da 210,4403.
        let sum = r(internal + s, 1e-4);
        assert!((sum - full).abs() < 0.00025, "{sum} {full}");
    }
    let x = correct_circumference(&Strapped {
        measured: 210.665,
        tape: 0.0154,
        rise: BUTT_2,
        diameter: Some(804.0),
        liquid: Some((1.0, 31.2917)),
        thickness: 0.4375,
        service: Some((0.7389, 7.9583)),
    })
    .unwrap();
    let (s, full) = x.full.unwrap();
    assert_eq!((s, r(full, 1e-4)), (0.0169, 210.2540));
}

const RINGS: [Ring; 6] = [
    ring(210.3658, 0.5, 95.5),
    ring(210.1874, 0.4375, 95.5),
    ring(210.4583, 0.3125, 97.5),
    ring(210.4164, 0.25, 95.5),
    ring(210.4405, 0.25, 95.5),
    ring(210.4347, 0.25, 96.5),
];

const fn ring(circumference: f64, thickness: f64, height: f64) -> Ring {
    Ring {
        circumference,
        thickness,
        height,
    }
}

/// B.1.7 y B.1.8: radio, volumen por pulgada y crecimiento de los seis anillos.
#[test]
fn annex_b17_b18_rings() {
    let x = shell(&RINGS, 0.7389).unwrap();
    assert_eq!(r(x.diameter, 1e-4), 66.9673);
    for (i, (radius, v, growth, below)) in [
        (401.7691, 52.2687, 0.0074, 0.0),
        (401.4284, 52.1801, 0.0084, 0.0074),
        (401.9457, 52.3147, 0.0120, 0.0158),
        (401.8657, 52.2938, 0.0147, 0.0278),
        (401.9117, 52.3058, 0.0147, 0.0425),
        (401.9007, 52.3029, 0.0, 0.0572),
    ]
    .iter()
    .enumerate()
    {
        let y = &x.rings[i];
        assert!((y.radius - radius).abs() < 1.5e-4, "{} {radius}", y.radius);
        assert_eq!((y.per_inch, y.growth), (*v, *growth));
        assert_eq!(r(y.below, 1e-4), *below);
    }
    // Hoja de cálculo B.3A sin los accesorios (deadwood): anillo 2, 52,1784 + 0,0091.
    assert_eq!(r(x.rings[1].net, 1e-4), r(52.1784 + 0.0091, 1e-4));
}

/// Anexo D.3, casos 1 y 2.
#[test]
fn annex_d_shell_temperature() {
    let a = shell_correction(100_000.0, 300.0, Some(70.0), None).unwrap();
    assert_eq!(a.ts, 271.25);
    assert_eq!(r(a.factor, 1e-8), 1.00279801);
    assert_eq!(r(a.volume, 0.01), 100_279.80);
    let b = shell_correction(100_279.80, 200.0, Some(70.0), Some(300.0)).unwrap();
    assert_eq!(r(b.table.unwrap().1, 1e-8), 1.00279801);
    assert_eq!(r(b.volume_60, 0.01), 100_000.00);
    assert_eq!(b.ts, 183.75);
    assert_eq!(r(b.factor, 1e-8), 1.00159576);
    assert_eq!(r(b.volume, 0.01), 100_159.58);
    // Aislado: la lámina toma la temperatura del líquido (§19.7.1.2).
    let c = shell_correction(1000.0, 60.0, None, None).unwrap();
    assert_eq!((c.ts, c.factor, c.volume), (60.0, 1.0, 1000.0));
    // B.3B: factor de 60 °F a 59 °F.
    assert_eq!(r(shell_factor(59.0), 1e-7), 0.9999876);
}

/// §19.8: tres renglones de la tabla de inclinación y el límite de 1 en 70.
#[test]
fn tilt_table() {
    for (m, pct) in [
        (1.4, 0.0098),
        (1.6, 0.0128),
        (1.8, 0.0162),
        (2.0, 0.0200),
        (2.2, 0.0242),
        (2.4, 0.0288),
        (2.6, 0.0338),
    ] {
        assert_eq!(r(tilt_percent(m).unwrap(), 1e-4), pct);
    }
    assert!(!tilt_applies(1.4) && tilt_applies(1.43));
    assert_eq!(tilt_percent(-1.0), None);
}

/// Datos que no sirven: sin diámetro para el salto de cinta, espesor cero, medida menor que las
/// correcciones y anillos vacíos.
#[test]
fn bad_data() {
    let good = Strapped {
        measured: 210.0,
        tape: 0.0,
        rise: LAP_3,
        diameter: Some(804.0),
        liquid: None,
        thickness: 0.3,
        service: None,
    };
    assert!(correct_circumference(&good).is_some());
    for bad in [
        Strapped {
            diameter: None,
            ..good
        },
        Strapped {
            thickness: 0.0,
            ..good
        },
        Strapped {
            measured: 0.01,
            ..good
        },
        Strapped {
            liquid: Some((-1.0, 3.0)),
            ..good
        },
        Strapped {
            service: Some((1.0, -3.0)),
            ..good
        },
    ] {
        assert_eq!(correct_circumference(&bad), None);
    }
    assert_eq!(shell(&[], 1.0), None);
    assert_eq!(shell(&[ring(210.0, 0.0, 95.0)], 1.0), None);
}

/// Congelado de la segunda implementación (Python, todo en pulgadas): el tanque del Anexo B
/// completo y otro de 120 ft con crudo.
#[test]
fn frozen_against_second_implementation() {
    let x = shell(&RINGS, 0.7389).unwrap();
    assert!((x.volume - 30_126.515_95).abs() < 1e-4, "{}", x.volume);
    let y = shell(
        &[
            ring(376.95, 0.75, 96.0),
            ring(377.01, 0.5625, 96.0),
            ring(377.08, 0.375, 96.0),
        ],
        0.865,
    )
    .unwrap();
    assert!((y.volume - FROZEN_120FT).abs() < 1e-4, "{}", y.volume);
}

const FROZEN_120FT: f64 = 48_360.739_2;
