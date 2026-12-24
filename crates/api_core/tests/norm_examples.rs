// Valores copiados tal como los imprime la norma (más cifras de las que cabe en un f64).
#![allow(clippy::excessive_precision, clippy::type_complexity)]
//! Pruebas con los ejemplos publicados en las normas.
//!
//! - API MPMS 11.1-2004: §11.1.5.4 (redondeo), §11.1.6.1 (Tipo 1), §11.1.6.2 (Tipo 2),
//!   §11.1.7.2 (Tipo 2M). §11.1.5 pide coincidir al menos en 8 cifras significativas;
//!   aquí se exige un error relativo ≤ 5×10⁻⁹, igual que `vcf_11_1.py --test`.
//! - ASTM D1298-24 §10.4: ejemplos 1, 2 y 3 (los mismos que `d1298_calc.py --test`).

use api_core::calculator::{self, ObservedInput, ReadingKind, TempUnit, VcfInput};
use api_core::d1298::{self, Base, ReadingUnit};
use api_core::mpms11_1::{self as m, Group, PressureUnit};

fn close(name: &str, a: f64, b: f64, rel: f64) {
    let tol = rel * b.abs().max(1e-12);
    assert!((a - b).abs() <= tol, "{name}: {a:?} != {b:?} (tol {tol:e})");
}

fn near(name: &str, a: f64, b: f64) {
    close(name, a, b, 5e-9);
}

fn to_kgm3(d: f64, unit: &str) -> f64 {
    match unit {
        "api" => m::api_to_kgm3(d),
        "dr" => m::dr_to_kgm3(d),
        _ => d,
    }
}

// ---------- §11.1.5.4 ----------
#[test]
fn rounding_examples_11_1_5_4() {
    near("5.34 → 5.35", m::round_increment(5.34, 0.05), 5.35);
    near("-5.34 → -5.35", m::round_increment(-5.34, 0.05), -5.35);
    near(
        "10.05 → 10.0 (mitad al par)",
        m::round_increment(10.05, 0.1),
        10.0,
    );
}

// ---------- §11.1.6.1 Tipo 1 ----------
#[test]
fn type1_examples_11_1_6_1() {
    let cases = [
        (
            1,
            Group::Crude,
            -27.7,
            0.0,
            17.785,
            "api",
            1.033011591958,
            0.305779891997,
            1.033011591958,
        ),
        (
            2,
            Group::Crude,
            301.93,
            1500.0,
            -10.0,
            "api",
            0.938051116886,
            0.427958509999,
            0.944111726603,
        ),
        (
            3,
            Group::Product,
            48.04,
            -7.3,
            19.4,
            "api",
            1.004858068990,
            0.384339609206,
            1.004858068990,
        ),
        (
            4,
            Group::Product,
            85.0,
            247.3,
            0.7943,
            "dr",
            0.986832406683,
            0.664706197066,
            0.988457250925,
        ),
        (
            5,
            Group::Product,
            55.9,
            350.0,
            48.0015,
            "api",
            1.002182725702,
            0.608111538634,
            1.004320311396,
        ),
    ];
    for (n, g, t, p, d, u, ctl, fp, ctpl) in cases {
        let r = m::type1(to_kgm3(d, u), t, p, g, None).unwrap();
        near(&format!("6.1 ej{n} CTL"), r.ctl, ctl);
        near(&format!("6.1 ej{n} Fp"), r.fp_psi, fp);
        near(&format!("6.1 ej{n} CTPL"), r.ctpl, ctpl);
    }
    near(
        "6.1 ej1 t*",
        m::type1(946.918739324112, -27.7, 0.0, Group::Crude, None)
            .unwrap()
            .t68,
        -27.712499233089,
    );
    near(
        "6.1 ej4 CTPL redondeado",
        m::type1(to_kgm3(0.7943, "dr"), 85.0, 247.3, Group::Product, None)
            .unwrap()
            .ctpl_rounded,
        0.98846,
    );
}

#[test]
fn type1_lubricant_and_special_examples() {
    let r = m::type1(m::api_to_kgm3(42.9), 129.3, 138.8, Group::Lubricant, None).unwrap();
    near("6.1 ej8 α60", r.alpha60, 0.000430296571);
    near("6.1 ej8 CTPL", r.ctpl, 0.970909629855);
}

// ---------- §11.1.6.2 Tipo 2 ----------
#[test]
fn type2_examples_11_1_6_2() {
    let cases = [
        (1, Group::Crude, 80.3, -5.0, 823.7, "kgm3", 832.048516184234),
        (
            2,
            Group::Crude,
            -57.95,
            113.5,
            0.72332,
            "dr",
            663.445062852402,
        ),
        (
            3,
            Group::Product,
            68.0,
            11.0,
            0.8665,
            "dr",
            868.722680008428,
        ),
        (
            4,
            Group::Product,
            72.0,
            375.0,
            41.4,
            "api",
            820.670624131605,
        ),
        (
            5,
            Group::Product,
            25.3,
            267.0,
            803.141,
            "kgm3",
            787.507922593917,
        ),
        (
            6,
            Group::Product,
            139.0,
            100.0,
            0.7322,
            "dr",
            770.349794252060,
        ),
        (
            9,
            Group::Lubricant,
            302.0,
            1499.97,
            62.0,
            "api",
            801.061124838869,
        ),
    ];
    for (n, g, t, p, d, u, rho60) in cases {
        let r = m::type2(to_kgm3(d, u), t, p, g, None).unwrap();
        assert!(r.converged, "6.2 ej{n} no convergió");
        near(&format!("6.2 ej{n} ρ60"), r.rho60, rho60);
    }
    near(
        "6.2 ej1 CTPL",
        m::type2(823.7, 80.3, 0.0, Group::Crude, None)
            .unwrap()
            .factors
            .ctpl_rounded,
        0.98997,
    );
    let r = m::type2(853.7, 84.5, 573.0, Group::Crude, Some(0.00057634)).unwrap();
    near("6.2 ej7 ρ60", r.rho60, 863.403098613648);
    near("6.2 ej7 CTPL", r.factors.ctpl_rounded, 0.98876);
}

#[test]
fn type2_out_of_range_examples_10_and_11() {
    assert!(m::type2(m::api_to_kgm3(169.16), -58.05, 0.0, Group::Crude, None).is_err());
    assert!(m::type2(m::api_to_kgm3(-13.88), 302.08, 1500.12, Group::Crude, None).is_err());
}

/// §11.1.6.2 pasos 6 y 7: si la iteración deja ρ60 fuera del rango del grupo (recortado al
/// límite, sin converger), el resultado es un error y no el límite del grupo.
#[test]
fn type2_clipped_rho60_is_an_error() {
    // Lubricante: 714.3 kg/m³ observados a 97.4 °F llevaría ρ60 por debajo de 800.9 kg/m³.
    let r = m::type2(714.3, 97.4, 0.0, Group::Lubricant, None);
    assert!(
        matches!(
            r,
            Err(m::OutOfRange(m::RangeError::Rho60Limit { limit, group: Group::Lubricant }))
                if limit == 800.9
        ),
        "se esperaba error de rango, salió {r:?}"
    );
    // Un caso normal del mismo grupo sigue convergiendo.
    let ok = m::type2(880.0, 97.4, 0.0, Group::Lubricant, None).unwrap();
    assert!(ok.converged);
}

// ---------- §11.1.7.2 Tipo 2M ----------
#[test]
fn type2m_examples_11_1_7_2() {
    let r = m::type2m(
        721.1,
        82.35,
        15.0,
        10005.0,
        PressureUnit::Kpa,
        Group::Product,
        None,
    )
    .unwrap();
    near("7.2 ej1 ρ15", r.rho_base, 770.842780077632);
    near("7.2 ej1 CTPL", r.ctpl, 0.935469615495);
    let r = m::type2m(
        823.7,
        26.8,
        15.0,
        -5.0,
        PressureUnit::Kpa,
        Group::Crude,
        None,
    )
    .unwrap();
    near("7.2 ej2 ρ15", r.rho_base, 832.434018321149);
    near("7.2 ej2 CTPL", r.ctpl_rounded, 0.98951);
    let r = m::type2m(
        722.6,
        -50.0,
        15.0,
        115.0,
        PressureUnit::Kpa,
        Group::Crude,
        None,
    )
    .unwrap();
    near("7.2 ej3 CTPL", r.ctpl, 1.087624553315);
    let r = m::type2m(
        865.6,
        20.0,
        15.0,
        11.25,
        PressureUnit::Bar,
        Group::Product,
        None,
    )
    .unwrap();
    near("7.2 ej4 ρ15", r.rho_base, 868.425929024799);
    near("7.2 ej4 CTPL", r.ctpl_rounded, 0.99675);
    let r = m::type2m(
        817.59,
        22.25,
        15.0,
        2587.3,
        PressureUnit::Kpa,
        Group::Product,
        None,
    )
    .unwrap();
    near("7.2 ej5 CTPL", r.ctpl_rounded, 0.99573);
    let r = m::type2m(
        798.9,
        1.85,
        15.0,
        1835.0,
        PressureUnit::Kpa,
        Group::Product,
        None,
    )
    .unwrap();
    near("7.2 ej6 CTPL", r.ctpl_rounded, 1.01408);
    let r = m::type2m(
        853.7,
        29.18,
        15.0,
        395.0,
        PressureUnit::Kpa,
        Group::Crude,
        Some(0.0005763),
    )
    .unwrap();
    near("7.2 ej8 ρ15", r.rho_base, 866.235845849433);
    near("7.2 ej8 CTPL", r.ctpl_rounded, 0.98553);
    let r = m::type2m(
        1204.6,
        -49.97,
        15.0,
        31.1,
        PressureUnit::Bar,
        Group::Lubricant,
        None,
    )
    .unwrap();
    near("7.2 ej9 CTPL", r.ctpl_rounded, 1.03570);
}

// ---------- ASTM D1298-24 §10.4 ----------
fn d1298_input(reading: f64, unit: ReadingUnit, t: f64, base: Base) -> d1298::Input {
    d1298::Input {
        reading,
        unit,
        t,
        base,
        meniscus: 0.0,
        cert_correction: 0.0,
        group: Group::Crude,
        scale_ref: None,
    }
}

#[test]
fn d1298_example_1_api_60f() {
    let s = d1298::calculate(&d1298_input(33.2, ReadingUnit::Api, 77.0, Base::F60)).unwrap();
    close("paso 1", s.step1_kgm3, 858.2924347298, 1e-12);
    close("paso 2 HYC", s.step2_hyc, 0.999780948, 1e-9);
    close("paso 3", s.step3_kgm3_hyc, 858.104424227, 1e-11);
    close("paso 4a", s.step4a_dr.unwrap(), 0.858949631, 2e-9);
    close("paso 4b DR60", s.step4b_dr60.unwrap(), 0.865678279, 2e-9);
    close("paso 4c °API", s.step4c_api60.unwrap(), 31.955643312, 1e-7);
    assert_eq!(
        format!("{:.1}", calculator::report::api(s.step4c_api60.unwrap())),
        "32.0"
    );
}

#[test]
fn d1298_example_2_kgm3_15c() {
    let s = d1298::calculate(&d1298_input(858.29, ReadingUnit::KgM3, 25.0, Base::C15)).unwrap();
    close("paso 2 HYC (Ec. 5)", s.step2_hyc, 0.999768, 1e-12);
    close("paso 3", s.step3_kgm3_hyc, 858.090876720, 1e-11);
    close(
        "paso 5 ρ15",
        s.step5_kgm3_base.unwrap(),
        865.207470082,
        2e-9,
    );
    assert_eq!(
        format!(
            "{:.1}",
            calculator::report::kgm3(s.step5_kgm3_base.unwrap())
        ),
        "865.2"
    );
}

#[test]
fn d1298_example_3_dr_60f() {
    let s = d1298::calculate(&d1298_input(
        0.859138,
        ReadingUnit::RelativeDensity,
        77.0,
        Base::F60,
    ))
    .unwrap();
    close("paso 1", s.step1_kgm3, 858.292608208, 1e-11);
    close("paso 3", s.step3_kgm3_hyc, 858.104597667, 1e-11);
    close("paso 4a", s.step4a_dr.unwrap(), 0.858949804, 2e-9);
    close("paso 4b DR60", s.step4b_dr60.unwrap(), 0.865678451, 2e-9);
    assert_eq!(
        format!("{:.4}", calculator::report::dr(s.step4b_dr60.unwrap())),
        "0.8657"
    );
}

#[test]
fn d1298_values_from_11_1_software() {
    // Valores que D1298 §10.4 obtiene del software de MPMS 11.1 (vcf_11_1.py --test).
    let r = m::type2(0.858949631 * m::RHO_W60, 77.0, 0.0, Group::Crude, None).unwrap();
    close("D1298 ej1 DR60", m::kgm3_to_dr(r.rho60), 0.865678279, 2e-9);
    let r = m::type2m(
        858.090876720,
        25.0,
        15.0,
        0.0,
        PressureUnit::Kpa,
        Group::Crude,
        None,
    )
    .unwrap();
    close("D1298 ej2 ρ15", r.rho_base, 865.207470082, 2e-9);
    let r = m::type2(0.858949804 * m::RHO_W60, 77.0, 0.0, Group::Crude, None).unwrap();
    close("D1298 ej3 DR60", m::kgm3_to_dr(r.rho60), 0.865678451, 2e-9);
}

// ---------- Operaciones de la interfaz ----------
#[test]
fn calculator_matches_d1298_example_1_with_celsius_input() {
    // 77 °F = 25 °C: la interfaz acepta °C y la pasa a °F para la escala °API.
    let r = calculator::observed_to_base(&ObservedInput {
        kind: ReadingKind::Api,
        value: 33.2,
        t: 25.0,
        t_final: None,
        t_unit: TempUnit::C,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.0,
        thermometer_correction: 0.0,
        glass_hydrometer: true,
        scale_ref: None,
    })
    .unwrap();
    close("°API", r.api60, 31.955643312, 1e-7);
    assert_eq!(r.base, Base::F60);
    // ρ15 a partir de ρ60 debe ser coherente con el Tipo 2M de la misma ρ60.
    assert!(r.rho15 > r.rho60 && r.rho20 < r.rho15);
}

#[test]
fn calculator_without_glass_correction_is_plain_11_1() {
    let r = calculator::observed_to_base(&ObservedInput {
        kind: ReadingKind::Density15,
        value: 823.7,
        t: 26.8,
        t_final: None,
        t_unit: TempUnit::C,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.0,
        thermometer_correction: 0.0,
        glass_hydrometer: false,
        scale_ref: None,
    })
    .unwrap();
    // §11.1.7.2 ej. 2 a 0 kPa (la presión negativa del ejemplo se fuerza a 0).
    near("ρ15", r.rho15, 832.434018321149);
    near("VCF", r.vcf_observed_rounded, 0.98951);
}

#[test]
fn volume_correction_matches_type1_and_type1m() {
    // Base 60 °F = Tipo 1 (§11.1.6.1 ej. 4).
    let rho60 = m::dr_to_kgm3(0.7943);
    let v = calculator::volume_correction(&VcfInput {
        rho60,
        group: Group::Product,
        t: 85.0,
        t_unit: TempUnit::F,
        p: 247.3,
        p_unit: PressureUnit::Psig,
        base: Base::F60,
    })
    .unwrap();
    near("CTL", v.ctl, 0.986832406683);
    near("CTPL", v.ctpl, 0.988457250925);
    // Base 15 °C: mismo resultado que el Tipo 1M partiendo de ρ15.
    let t1m = m::type1m(
        865.2,
        15.0,
        40.0,
        500.0,
        PressureUnit::Kpa,
        Group::Crude,
        None,
    )
    .unwrap();
    let v = calculator::volume_correction(&VcfInput {
        rho60: t1m.rho60,
        group: Group::Crude,
        t: 40.0,
        t_unit: TempUnit::C,
        p: 500.0,
        p_unit: PressureUnit::Kpa,
        base: Base::C15,
    })
    .unwrap();
    close("CTL vs 1M", v.ctl, t1m.ctl, 1e-12);
    close("CTPL vs 1M", v.ctpl, t1m.ctpl, 1e-12);
}

#[test]
fn volume_correction_rejects_out_of_range() {
    let base = VcfInput {
        rho60: 850.0,
        group: Group::Crude,
        t: 160.0,
        t_unit: TempUnit::C,
        p: 0.0,
        p_unit: PressureUnit::Kpa,
        base: Base::C15,
    };
    assert!(calculator::volume_correction(&base).is_err());
    assert!(
        calculator::volume_correction(&VcfInput {
            t: 30.0,
            p: 2000.0,
            p_unit: PressureUnit::Psig,
            ..base
        })
        .is_err()
    );
}

#[test]
fn certificate_corrections_add_to_reading_and_temperature() {
    // D1298 §10: el certificado del termómetro corrige la temperatura (paso 1) y el del
    // hidrómetro corrige la lectura (paso 4). Deben equivaler a ingresar los valores ya
    // corregidos: 33.1 °API a 77.4 °F + (+0.1 °API, −0.4 °F) = 33.2 °API a 77 °F.
    let base = ObservedInput {
        kind: ReadingKind::Api,
        value: 33.2,
        t: 77.0,
        t_final: None,
        t_unit: TempUnit::F,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.0,
        thermometer_correction: 0.0,
        glass_hydrometer: true,
        scale_ref: None,
    };
    let reference = calculator::observed_to_base(&base).unwrap();
    let corrected = calculator::observed_to_base(&ObservedInput {
        value: 33.1,
        t: 77.4,
        cert_correction: 0.1,
        thermometer_correction: -0.4,
        ..base
    })
    .unwrap();
    close("°API", corrected.api60, reference.api60, 1e-9);
    close("t usada", corrected.t_used, 77.0, 1e-12);
    assert_eq!(calculator::report::api(corrected.api60), 32.0);
    // En °C la corrección va en °C: 25.3 °C − 0.3 °C = 25 °C = 77 °F.
    let c = calculator::observed_to_base(&ObservedInput {
        t: 25.3,
        t_unit: TempUnit::C,
        thermometer_correction: -0.3,
        ..base
    })
    .unwrap();
    close("°API (°C)", c.api60, reference.api60, 1e-9);
}

#[test]
fn initial_and_final_temperatures_are_averaged_after_correction() {
    // 76.8 °F y 77.0 °F con +0.1 °F de certificado → (76.9 + 77.1) / 2 = 77.0 °F.
    let input = ObservedInput {
        kind: ReadingKind::Api,
        value: 33.2,
        t: 76.8,
        t_final: Some(77.0),
        t_unit: TempUnit::F,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.0,
        thermometer_correction: 0.1,
        glass_hydrometer: true,
        scale_ref: None,
    };
    let r = calculator::observed_to_base(&input).unwrap();
    close("t usada", r.t_used, 77.0, 1e-12);
    assert_eq!(calculator::report::api(r.api60), 32.0);
    // 0.2 °F = 0.111 °C: pasa del límite de 0.05 °C de D1298 §9.
    let spread = r.t_spread_c.unwrap();
    close("diferencia °C", spread, 0.2 / 1.8, 1e-9);
    assert!(spread > calculator::T_SPREAD_LIMIT_C);
    // Sin temperatura final no hay diferencia que revisar.
    let single = calculator::observed_to_base(&ObservedInput {
        t_final: None,
        ..input
    })
    .unwrap();
    assert!(single.t_spread_c.is_none());
}

/// ASTM D1298-24 §10 paso 1: el promedio de las dos temperaturas se registra a 0.1 °C (en °F,
/// supuesto nuestro: a 0.1 °F). Una mitad exacta va al par (MPMS 11.1-2004 §11.1.5.4).
/// Una sola temperatura no se redondea.
#[test]
fn averaged_temperature_is_recorded_to_one_decimal() {
    let base = ObservedInput {
        kind: ReadingKind::Density15,
        value: 858.29,
        t: 25.0,
        t_final: None,
        t_unit: TempUnit::C,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.0,
        thermometer_correction: 0.0,
        glass_hydrometer: true,
        scale_ref: None,
    };
    let t_used = |t: f64, t2: Option<f64>, corr: f64| {
        calculator::observed_to_base(&ObservedInput {
            t,
            t_final: t2,
            thermometer_correction: corr,
            ..base
        })
        .unwrap()
        .t_used
    };
    // 25.0 y 25.15 °C → 25.075 → 25.1 °C.
    close("25.075 → 25.1", t_used(25.0, Some(25.15), 0.0), 25.1, 1e-12);
    // Mitades exactas, al par: 25.05 → 25.0 y 25.15 → 25.2.
    close("25.05 → 25.0", t_used(25.0, Some(25.1), 0.0), 25.0, 1e-12);
    close("25.15 → 25.2", t_used(25.1, Some(25.2), 0.0), 25.2, 1e-12);
    // El certificado del termómetro va antes del promedio: (24.93 + 25.08) − 0.05… → 25.0.
    close(
        "certificado antes",
        t_used(24.98, Some(25.13), -0.05),
        25.0,
        1e-12,
    );
    // Una sola temperatura no cambia.
    close("una sola", t_used(25.07, None, 0.0), 25.07, 1e-12);
    // En °F: 76.9 y 77.05 °F → 76.975 → 77.0 °F.
    let f = calculator::observed_to_base(&ObservedInput {
        kind: ReadingKind::Api,
        value: 33.2,
        t: 76.9,
        t_final: Some(77.05),
        t_unit: TempUnit::F,
        ..base
    })
    .unwrap();
    close("°F", f.t_used, 77.0, 1e-12);
    assert_eq!(calculator::report::api(f.api60), 32.0);
    // El resultado es el mismo que con 25.1 °C escrita sola.
    let a = calculator::observed_to_base(&ObservedInput {
        t_final: Some(25.15),
        ..base
    })
    .unwrap();
    let b = calculator::observed_to_base(&ObservedInput { t: 25.1, ..base }).unwrap();
    close("ρ15 igual a una sola de 25.1 °C", a.rho15, b.rho15, 1e-12);
}

/// La pantalla VCF puede entrar con cualquier densidad base (MPMS 11.1-2004 §11.1.6.1 y
/// §11.1.7.1). Partiendo del resultado de una lectura, cada forma de escribirla da la misma
/// ρ60 y, por tanto, el mismo VCF.
#[test]
fn base_density_entries_give_the_same_rho60() {
    use api_core::calculator::{BaseKind, rho60_from_base};
    let r = calculator::observed_to_base(&ObservedInput {
        kind: ReadingKind::Api,
        value: 33.2,
        t: 77.0,
        t_final: None,
        t_unit: TempUnit::F,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.0,
        thermometer_correction: 0.0,
        glass_hydrometer: true,
        scale_ref: None,
    })
    .unwrap();
    for (kind, x) in [
        (BaseKind::Api60, r.api60),
        (BaseKind::Rd60, r.dr60),
        (BaseKind::D60, r.rho60),
        (BaseKind::D15, r.rho15),
        (BaseKind::D20, r.rho20),
    ] {
        let b = rho60_from_base(kind, x, Group::Crude).unwrap();
        assert!(b.converged, "{kind:?}");
        close(&format!("{kind:?}"), b.rho60, r.rho60, 1e-6);
    }
    // Con el valor reportado (865.2 kg/m³ a 15 °C) la ρ60 sale a 0.1 kg/m³ de la reportada.
    let b = rho60_from_base(BaseKind::D15, 865.2, Group::Crude).unwrap();
    close(
        "ρ60 de 865.2 a 15 °C",
        calculator::report::kgm3(b.rho60),
        864.8,
        1e-9,
    );
    assert!(rho60_from_base(BaseKind::Api60, -200.0, Group::Crude).is_err());
}

/// Sin hidrómetro de vidrio el resultado no cambia (no hay HYC) y quedan los pasos que sí se
/// hacen: lectura corregida y densidad observada en kg/m³, para el Tipo 2 o 2M.
#[test]
fn without_glass_hydrometer_keeps_its_steps() {
    let input = ObservedInput {
        kind: ReadingKind::Api,
        value: 40.0,
        t: 100.0,
        t_final: None,
        t_unit: TempUnit::F,
        group: Group::Crude,
        meniscus: 0.0,
        cert_correction: 0.1,
        thermometer_correction: 0.0,
        glass_hydrometer: false,
        scale_ref: None,
    };
    let r = calculator::observed_to_base(&input).unwrap();
    assert!(r.d1298.is_none());
    let s = r.direct.expect("pasos sin vidrio");
    close("lectura corregida", s.corrected_reading, 40.1, 1e-12);
    close(
        "kg/m³ observada",
        s.rho_obs,
        d1298::api_to_kgm3(40.1),
        1e-12,
    );
    // Mismo ρ60 que el Tipo 2 directo con esa densidad (§11.1.6.2).
    let t2 = m::type2(s.rho_obs, 100.0, 0.0, Group::Crude, None).unwrap();
    close("ρ60", r.rho60, t2.rho60, 1e-12);
    // Con vidrio hay pasos de D1298 y no los directos.
    let g = calculator::observed_to_base(&ObservedInput {
        glass_hydrometer: true,
        scale_ref: None,
        ..input
    })
    .unwrap();
    assert!(g.d1298.is_some() && g.direct.is_none());
}

/// Calculadora de densidad en línea: los ejemplos de MPMS 11.1-2004 §11.1.6.2 y §11.1.7.2
/// salen igual por `line_to_base` (unidad, temperatura y presión como en la norma).
#[test]
fn line_density_matches_type2_and_type2m_examples() {
    use api_core::calculator::{LineInput, line_to_base};
    let run = |value, unit, t, t_unit, p, p_unit, group, base| {
        line_to_base(&LineInput {
            value,
            unit,
            t,
            t_unit,
            p,
            p_unit,
            group,
            base,
            meter: None,
        })
        .unwrap()
    };
    // §11.1.6.2 ej. 1: 823.7 kg/m³ a 80.3 °F y −5 psig (cuenta como 0), crudo.
    let r = run(
        823.7,
        ReadingUnit::KgM3,
        80.3,
        TempUnit::F,
        -5.0,
        PressureUnit::Psig,
        Group::Crude,
        Base::F60,
    );
    near("6.2 ej1 ρ60", r.rho60, 832.048516184234);
    near("6.2 ej1 CTPL", r.ctpl_rounded, 0.98997);
    assert_eq!(r.rho_base, r.rho60);
    // §11.1.6.2 ej. 4: 41.4 °API a 72 °F y 375 psig, productos.
    let r = run(
        41.4,
        ReadingUnit::Api,
        72.0,
        TempUnit::F,
        375.0,
        PressureUnit::Psig,
        Group::Product,
        Base::F60,
    );
    near("6.2 ej4 ρ60", r.rho60, 820.670624131605);
    // §11.1.6.2 ej. 3: DR 0.8665 a 68 °F y 11 psig, productos.
    let r = run(
        0.8665,
        ReadingUnit::RelativeDensity,
        68.0,
        TempUnit::F,
        11.0,
        PressureUnit::Psig,
        Group::Product,
        Base::F60,
    );
    near("6.2 ej3 ρ60", r.rho60, 868.722680008428);
    // §11.1.7.2 ej. 1: 721.1 kg/m³ a 82.35 °C y 10005 kPa, productos, a 15 °C.
    let r = run(
        721.1,
        ReadingUnit::KgM3,
        82.35,
        TempUnit::C,
        10005.0,
        PressureUnit::Kpa,
        Group::Product,
        Base::C15,
    );
    near("7.2 ej1 ρ15", r.rho_base, 770.842780077632);
    near("7.2 ej1 CTPL", r.ctpl, 0.935469615495);
    close("ρ15 = rho15", r.rho15, r.rho_base, 1e-12);
    // §11.1.7.2 ej. 2: 823.7 kg/m³ a 26.8 °C y −5 kPa, crudo.
    let r = run(
        823.7,
        ReadingUnit::KgM3,
        26.8,
        TempUnit::C,
        -5.0,
        PressureUnit::Kpa,
        Group::Crude,
        Base::C15,
    );
    near("7.2 ej2 ρ15", r.rho_base, 832.434018321149);
    near("7.2 ej2 CTPL", r.ctpl_rounded, 0.98951);
    // §11.1.7.2 ej. 4: 865.6 kg/m³ a 20 °C y 11.25 bar, productos.
    let r = run(
        865.6,
        ReadingUnit::KgM3,
        20.0,
        TempUnit::C,
        11.25,
        PressureUnit::Bar,
        Group::Product,
        Base::C15,
    );
    near("7.2 ej4 ρ15", r.rho_base, 868.425929024799);
    near("7.2 ej4 CTPL", r.ctpl_rounded, 0.99675);
    // Con base 20 °C la densidad a la base es ρ60·CTL(68 °F) (§11.1.3.6).
    let r = run(
        823.7,
        ReadingUnit::KgM3,
        26.8,
        TempUnit::C,
        0.0,
        PressureUnit::Kpa,
        Group::Crude,
        Base::C20,
    );
    close("ρ20", r.rho_base, r.rho20, 1e-12);
    // Fuera de rango (§11.1.6.2 ej. 10): no se calcula.
    assert!(
        line_to_base(&LineInput {
            value: 169.16,
            unit: ReadingUnit::Api,
            t: -58.05,
            t_unit: TempUnit::F,
            p: 0.0,
            p_unit: PressureUnit::Psig,
            group: Group::Crude,
            base: Base::F60,
            meter: None,
        })
        .is_err()
    );
}

// ---------- §11.1.6.3 Tipo 3 ----------
#[test]
fn type3_examples_11_1_6_3() {
    // (ej, grupo, α60, ρ obs, unidad, to °F, Po psig, t °F, P psig,
    //  ρ60, CTPL,o, CTL, CPL, CTPL, CTPL redondeado, ρ a t y P)
    #[allow(clippy::type_complexity)]
    let cases: &[(
        u8,
        Group,
        Option<f64>,
        f64,
        &str,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    )] = &[
        (
            1,
            Group::Crude,
            None,
            823.7,
            "kgm3",
            80.25,
            -5.0,
            -57.9,
            0.0,
            832.028099977475,
            0.989990602513,
            1.056966235844,
            1.0,
            1.056966235844,
            1.05697,
            879.425608949795,
        ),
        (
            2,
            Group::Crude,
            None,
            0.7233,
            "dr",
            -57.95,
            113.5,
            301.95,
            1342.0,
            663.423272118035,
            1.089181376610,
            0.805983918837,
            1.060408035597,
            0.854671824096,
            0.85467,
            567.009178129011,
        ),
        (
            3,
            Group::Product,
            None,
            0.8665,
            "dr",
            68.02,
            11.0,
            150.3,
            534.0,
            868.730481427765,
            0.996451008114,
            0.959034901244,
            1.003385106716,
            0.962281336729,
            0.96228,
            835.963128925946,
        ),
        (
            4,
            Group::Product,
            None,
            41.4,
            "api",
            72.04,
            375.0,
            -58.0,
            47.75,
            820.686533964218,
            0.996223043130,
            1.056751557035,
            1.000171507890,
            1.056932798265,
            1.05693,
            867.410514841381,
        ),
        (
            5,
            Group::Product,
            None,
            790.53,
            "kgm3",
            35.34,
            38.4,
            127.98,
            121.8,
            779.174880755919,
            1.014573262475,
            0.959835974243,
            1.001018993536,
            0.960814040896,
            0.96081,
            748.642165743914,
        ),
        (
            6,
            Group::Product,
            None,
            602.6,
            "kgm3",
            74.33,
            2.0,
            -50.0,
            -2.33,
            610.620806310613,
            0.986864505365,
            1.097026730683,
            1.0,
            1.097026730683,
            1.09703,
            669.867346834158,
        ),
        (
            7,
            Group::Crude,
            Some(0.00057634),
            853.7,
            "kgm3",
            84.5,
            157.0,
            97.4,
            0.0,
            865.279061018129,
            0.986618119472,
            0.978305995393,
            1.0,
            0.978305995393,
            0.97831,
            846.507693082447,
        ),
        (
            8,
            Group::Lubricant,
            None,
            -14.1,
            "api",
            -57.9,
            233.0,
            60.0,
            245.0,
            1162.81779744,
            1.035497647478,
            1.000000000001,
            1.000670651388,
            1.000670651389,
            1.00067,
            1163.59764281,
        ),
        (
            9,
            Group::Lubricant,
            None,
            36.43,
            "api",
            302.0,
            1499.97,
            98.65,
            568.33,
            917.505498028854,
            0.917470101411,
            0.985240961815,
            1.002649703018,
            0.987851557765,
            0.98785,
            906.359235485755,
        ),
        (
            12,
            Group::Crude,
            None,
            -9.1,
            "api",
            89.08,
            0.43,
            97.06,
            27.75,
            1163.45298090,
            0.992655673734,
            0.990633258118,
            1.000081252422,
            0.990713749470,
            0.99071,
            1152.64886504,
        ),
        (
            13,
            Group::Crude,
            None,
            105.3,
            "api",
            87.9,
            172.34,
            237.8,
            0.0,
            610.603878491534,
            0.977659505442,
            0.832034523163,
            1.0,
            0.832034523163,
            0.83203,
            508.043506882197,
        ),
        (
            18,
            Group::Lubricant,
            None,
            -14.15,
            "api",
            -57.95,
            233.7,
            60.0,
            245.66,
            1163.31178744,
            1.035498945797,
            1.000000000001,
            1.000672064910,
            1.000672064911,
            1.00067,
            1164.09360847,
        ),
    ];
    for &(ex, g, a, d, u, to, po, t, p, rho60, ctpl_o, ctl, cpl, ctpl, ctpl_r, rho_tp) in cases {
        let r = m::type3(to_kgm3(d, u), to, po, t, p, g, a).unwrap();
        let rel = 5e-9;
        close(&format!("6.3 ej{ex} ρ60"), r.rho60, rho60, rel);
        near(&format!("6.3 ej{ex} CTPL,o"), r.observed.ctpl, ctpl_o);
        near(&format!("6.3 ej{ex} CTL"), r.alternate.ctl, ctl);
        near(&format!("6.3 ej{ex} CPL"), r.alternate.cpl, cpl);
        near(&format!("6.3 ej{ex} CTPL"), r.alternate.ctpl, ctpl);
        assert_eq!(
            r.alternate.ctpl_rounded, ctpl_r,
            "6.3 ej{ex} CTPL redondeado"
        );
        close(&format!("6.3 ej{ex} ρ a t y P"), r.rho_tp, rho_tp, rel);
    }
}

#[test]
fn type3_out_of_range_examples_10_11_14_to_17() {
    // (ej, grupo, ρ obs, unidad, to °F, Po psig, t °F, P psig)
    let cases: &[(u8, Group, f64, &str, f64, f64, f64, f64)] = &[
        (10, Group::Crude, 169.16, "api", -58.05, -5.0, -58.05, -5.0),
        (
            11,
            Group::Crude,
            -13.87,
            "api",
            302.08,
            1500.43,
            302.06,
            0.0,
        ),
        (14, Group::Product, 470.17, "kgm3", -58.05, 0.0, -58.05, 0.0),
        (
            15,
            Group::Product,
            1209.56,
            "kgm3",
            302.08,
            1500.5,
            302.05,
            0.0,
        ),
        (
            16,
            Group::Lubricant,
            -10.05,
            "api",
            -58.05,
            0.0,
            -58.05,
            0.0,
        ),
        (
            17,
            Group::Lubricant,
            45.08,
            "api",
            302.05,
            1500.5,
            302.05,
            0.0,
        ),
    ];
    for &(ex, g, d, u, to, po, t, p) in cases {
        assert!(
            m::type3(to_kgm3(d, u), to, po, t, p, g, None).is_err(),
            "6.3 ej{ex} debe salir de rango"
        );
    }
    // Solo la condición alterna fuera de los límites de §11.1.2.3 (ejemplo propio).
    assert!(m::type3(823.7, 80.25, 0.0, 302.1, 0.0, Group::Crude, None).is_err());
    assert!(m::type3(823.7, 80.25, 0.0, 80.0, 1500.1, Group::Crude, None).is_err());
    assert!(m::type3(823.7, 80.25, 0.0, 302.0, 1500.0, Group::Crude, None).is_ok());
}

// ---------- §11.1.7.3 Tipo 3M ----------
#[test]
fn type3m_examples_11_1_7_3() {
    // (ej, grupo, α60, ρ obs kg/m³, to °C, Po, t °C, P, unidad P, base °C,
    //  ρ60, CTPL,o redondeado, CTL, CPL, CTPL, CTPL redondeado, ρ a t y P)
    #[allow(clippy::type_complexity)]
    let cases: &[(
        u8,
        Group,
        Option<f64>,
        f64,
        f64,
        f64,
        f64,
        f64,
        PressureUnit,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    )] = &[
        (
            1,
            Group::Crude,
            None,
            823.687,
            26.82,
            -5.0,
            90.0,
            0.0,
            PressureUnit::Kpa,
            15.0,
            832.025846221517,
            0.98949,
            0.932371562866,
            1.0,
            0.932371562866,
            0.93237,
            776.139511645102,
        ),
        (
            2,
            Group::Crude,
            None,
            758.7,
            -40.0,
            2.15,
            90.0,
            24.35,
            PressureUnit::Bar,
            15.0,
            711.744696439390,
            1.06525,
            0.907158012893,
            1.005795323575,
            0.912415287111,
            0.91242,
            649.844027971673,
        ),
        (
            3,
            Group::Crude,
            None,
            823.687,
            26.82,
            -5.0,
            68.45,
            0.0,
            PressureUnit::Kpa,
            20.0,
            832.025846221517,
            0.99390,
            0.956254897955,
            1.0,
            0.956254897955,
            0.95625,
            792.488117922186,
        ),
        (
            4,
            Group::Product,
            None,
            817.55,
            22.25,
            2585.0,
            102.35,
            3505.0,
            PressureUnit::Kpa,
            15.0,
            820.654110634883,
            0.99573,
            0.921427460327,
            1.004908884069,
            0.925950640907,
            0.92595,
            760.257920070010,
        ),
        (
            5,
            Group::Product,
            None,
            799.0,
            1.85,
            1835.0,
            45.95,
            10342.0,
            PressureUnit::Kpa,
            20.0,
            787.495951332206,
            1.01896,
            0.974768180331,
            1.011597508944,
            0.986073063021,
            0.98607,
            773.214087124006,
        ),
        (
            6,
            Group::Product,
            None,
            779.6,
            5.45,
            1708.0,
            -44.95,
            348.0,
            PressureUnit::Kpa,
            15.0,
            769.455206492347,
            1.01253,
            1.067555939919,
            1.000215226551,
            1.067785706302,
            1.06779,
            822.140705395444,
        ),
        (
            7,
            Group::Crude,
            Some(0.00057634),
            853.7,
            29.2,
            395.0,
            55.05,
            6505.0,
            PressureUnit::Kpa,
            15.0,
            865.756106602179,
            0.98551,
            0.958004304551,
            1.005692042841,
            0.963457306095,
            0.96346,
            834.599824066622,
        ),
        (
            8,
            Group::Lubricant,
            None,
            1204.65,
            -49.95,
            31.1,
            67.65,
            13.65,
            PressureUnit::Bar,
            15.0,
            1162.79156929,
            1.03569,
            0.971351374304,
            1.000644899286,
            0.971977798112,
            0.97198,
            1130.54665144,
        ),
    ];
    for &(ex, g, a, d, to, po, t, p, pu, base, rho60, ctpl_o_r, ctl, cpl, ctpl, ctpl_r, rho_tp) in
        cases
    {
        let r = m::type3m(d, to, po, t, p, pu, base, g, a).unwrap();
        let rel = 5e-9;
        close(&format!("7.3 ej{ex} ρ60"), r.rho60, rho60, rel);
        assert_eq!(r.ctpl_obs_rounded, ctpl_o_r, "7.3 ej{ex} CTPL,o redondeado");
        near(&format!("7.3 ej{ex} CTL"), r.ctl, ctl);
        near(&format!("7.3 ej{ex} CPL"), r.cpl, cpl);
        near(&format!("7.3 ej{ex} CTPL"), r.ctpl, ctpl);
        assert_eq!(r.ctpl_rounded, ctpl_r, "7.3 ej{ex} CTPL redondeado");
        close(&format!("7.3 ej{ex} ρ a t y P"), r.rho_tp, rho_tp, rel);
    }
}

#[test]
fn type3m_out_of_range_examples_9_to_13() {
    // (ej, grupo, ρ obs, to °C, Po, t °C, P, unidad P)
    let cases: &[(u8, Group, f64, f64, f64, f64, f64, PressureUnit)] = &[
        (
            9,
            Group::Lubricant,
            734.29,
            35.8,
            140.0,
            150.0,
            10340.0,
            PressureUnit::Kpa,
        ),
        (
            10,
            Group::Crude,
            470.27,
            -50.05,
            0.0,
            -50.05,
            0.0,
            PressureUnit::Kpa,
        ),
        (
            11,
            Group::Crude,
            1201.85,
            150.03,
            103.425,
            150.03,
            103.425,
            PressureUnit::Bar,
        ),
        (
            12,
            Group::Product,
            1209.56,
            150.02,
            10342.5,
            150.02,
            10342.5,
            PressureUnit::Kpa,
        ),
        (
            13,
            Group::Lubricant,
            1208.52,
            25.56,
            10342.5,
            36.85,
            0.0,
            PressureUnit::Kpa,
        ),
    ];
    for &(ex, g, d, to, po, t, p, pu) in cases {
        assert!(
            m::type3m(d, to, po, t, p, pu, 15.0, g, None).is_err(),
            "7.3 ej{ex} debe salir de rango"
        );
    }
}

#[test]
fn line_density_with_meter_matches_type3_and_type3m_examples() {
    use api_core::calculator::{LineInput, MeterCondition, line_to_base};
    // §11.1.6.3 ej. 4: 41.4 °API a 72.04 °F y 375 psig; medidor a −58 °F y 47.75 psig.
    let r = line_to_base(&LineInput {
        value: 41.4,
        unit: ReadingUnit::Api,
        t: 72.04,
        t_unit: TempUnit::F,
        p: 375.0,
        p_unit: PressureUnit::Psig,
        group: Group::Product,
        base: Base::F60,
        meter: Some(MeterCondition { t: -58.0, p: 47.75 }),
    })
    .unwrap();
    near("6.3 ej4 ρ60", r.rho60, 820.686533964218);
    let mr = r.meter.unwrap();
    near("6.3 ej4 CTPL", mr.ctpl, 1.056932798265);
    assert_eq!(mr.ctpl_rounded, 1.05693);
    near("6.3 ej4 ρ medidor", mr.rho, 867.410514841381);
    // §11.1.7.3 ej. 2: 758.7 kg/m³ a −40 °C y 2.15 bar; medidor a 90 °C y 24.35 bar; base 15 °C.
    let r = line_to_base(&LineInput {
        value: 758.7,
        unit: ReadingUnit::KgM3,
        t: -40.0,
        t_unit: TempUnit::C,
        p: 2.15,
        p_unit: PressureUnit::Bar,
        group: Group::Crude,
        base: Base::C15,
        meter: Some(MeterCondition { t: 90.0, p: 24.35 }),
    })
    .unwrap();
    near("7.3 ej2 ρ60", r.rho60, 711.744696439390);
    let mr = r.meter.unwrap();
    near("7.3 ej2 CTL", mr.ctl, 0.907158012893);
    near("7.3 ej2 CPL", mr.cpl, 1.005795323575);
    near("7.3 ej2 CTPL", mr.ctpl, 0.912415287111);
    assert_eq!(mr.ctpl_rounded, 0.91242);
    near("7.3 ej2 ρ medidor", mr.rho, 649.844027971673);
    // Sin medidor queda igual que antes; el medidor fuera de límites da error.
    let base = LineInput {
        value: 758.7,
        unit: ReadingUnit::KgM3,
        t: -40.0,
        t_unit: TempUnit::C,
        p: 2.15,
        p_unit: PressureUnit::Bar,
        group: Group::Crude,
        base: Base::C15,
        meter: None,
    };
    let sin = line_to_base(&base).unwrap();
    assert!(sin.meter.is_none());
    near("ρ60 igual con y sin medidor", sin.rho60, 711.744696439390);
    for (t, p) in [(150.1, 0.0), (-50.1, 0.0), (20.0, 103.5)] {
        let mut i = base.clone();
        i.meter = Some(MeterCondition { t, p });
        assert!(line_to_base(&i).is_err(), "medidor a {t} °C y {p} bar");
    }
    let mut i = base.clone();
    i.meter = Some(MeterCondition { t: 150.0, p: 103.4 });
    assert!(line_to_base(&i).is_ok());
}

// ---------- Paso 9: volumen a la base y densidad a t y P ----------
// Valores de la Adenda 2 (2019) a MPMS 11.1-2004: el volumen final se calcula con el CTPL sin
// redondear (§11.1.3.9). La columna anterior (CTPL redondeado) también se comprueba.

#[test]
fn type1_examples_11_1_6_1_volume_and_density() {
    use api_core::calculator::volume_at_base;
    // (ej, grupo, base, unidad, t °F, P psig, V a t y P,
    //  CTPL, CTPL redondeado, V base, ρ a t y P, °API o DR a t y P)
    #[allow(clippy::type_complexity)]
    let cases: &[(
        u8,
        Group,
        f64,
        &str,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        Option<f64>,
    )] = &[
        (
            1,
            Group::Crude,
            17.785,
            "api",
            -27.7,
            0.0,
            987.99,
            1.033011591958,
            1.03301,
            1020.605122738520,
            978.178034364001,
            Some(13.014351205924),
        ),
        (
            2,
            Group::Crude,
            -10.0,
            "api",
            301.93,
            1500.0,
            285.5,
            0.944111726603,
            0.94411,
            269.543897945183,
            1098.439135588250,
            Some(-2.807604199393),
        ),
        (
            3,
            Group::Product,
            19.4,
            "api",
            48.04,
            -7.3,
            12002.0,
            1.004858068990,
            1.00486,
            12060.306544023900,
            941.335350192585,
            Some(18.670461537516),
        ),
        (
            4,
            Group::Product,
            0.7943,
            "dr",
            85.0,
            247.3,
            1000.0,
            0.988457250925,
            0.98846,
            988.457250925006,
            784.359024920833,
            Some(0.785131594410),
        ),
        (
            5,
            Group::Product,
            48.0015,
            "api",
            55.9,
            350.0,
            10000.0,
            1.004320311396,
            1.00432,
            10043.2031139630,
            790.920892135717,
            Some(47.229333623094),
        ),
        (
            6,
            Group::Product,
            657.3,
            "kgm3",
            27.3,
            1234.5,
            14.72,
            1.039221991267,
            1.03922,
            15.297347711445,
            683.080614859578,
            None,
        ),
        (
            8,
            Group::Lubricant,
            42.9,
            "api",
            129.3,
            138.8,
            99.98,
            0.970909629855,
            0.97091,
            97.071544792923,
            786.975499147299,
            Some(48.125368455774),
        ),
        (
            15,
            Group::Crude,
            100.0,
            "api",
            200.0,
            0.0,
            1000.0,
            0.868288296907,
            0.86829,
            868.288296906632,
            530.202578932960,
            Some(135.116515303434),
        ),
    ];
    for &(ex, g, d, u, t, p, v, ctpl, ctpl_r, vb, rho, scale) in cases {
        let r = calculator::volume_correction(&VcfInput {
            rho60: to_kgm3(d, u),
            group: g,
            t,
            t_unit: TempUnit::F,
            p,
            p_unit: PressureUnit::Psig,
            base: Base::F60,
        })
        .unwrap();
        near(&format!("6.1 ej{ex} CTPL"), r.ctpl, ctpl);
        assert_eq!(r.ctpl_rounded, ctpl_r, "6.1 ej{ex} CTPL redondeado");
        near(
            &format!("6.1 ej{ex} V base"),
            volume_at_base(v, r.ctpl).unwrap(),
            vb,
        );
        near(&format!("6.1 ej{ex} ρ a t y P"), r.rho_tp, rho);
        if let Some(x) = scale {
            let got = if u == "dr" {
                m::kgm3_to_dr(r.rho_tp)
            } else {
                m::kgm3_to_api(r.rho_tp)
            };
            near(&format!("6.1 ej{ex} escala a t y P"), got, x);
        }
    }
    // Ej. 1 y 2 con el CTPL redondeado: la columna de antes de la Adenda 2.
    near(
        "6.1 ej1 V con CTPL redondeado",
        volume_at_base(987.99, 1.03301).unwrap(),
        1020.6035499,
    );
    near(
        "6.1 ej2 V con CTPL redondeado",
        volume_at_base(285.5, 0.94411).unwrap(),
        269.543405,
    );
    // Ej. 7: α60 dado (aplicaciones especiales), solo en el núcleo.
    let r = m::type1(
        m::dr_to_kgm3(1.0537),
        97.7,
        287.4,
        Group::Crude,
        Some(0.000732185),
    )
    .unwrap();
    near("6.1 ej7 CTPL", r.ctpl, 0.973142764735);
    assert_eq!(r.ctpl_rounded, 0.97314);
    near(
        "6.1 ej7 V base",
        volume_at_base(203.85, r.ctpl).unwrap(),
        198.375152591264,
    );
    near("6.1 ej7 ρ a t y P", r.rho_tp, 1024.39153707874);
    near(
        "6.1 ej7 DR a t y P",
        m::kgm3_to_dr(r.rho_tp),
        1.025400531201,
    );
    // Ej. 9 a 14: fuera de los límites de §11.1.2.3.
    let errs: &[(u8, Group, f64, f64, f64)] = &[
        (9, Group::Crude, 100.0, -58.05, 0.0),
        (10, Group::Crude, 100.0, 302.05, 0.0),
        (11, Group::Crude, 100.0, 92.0, 1501.0),
        (12, Group::Crude, 100.06, 72.0, 0.0),
        (13, Group::Product, -10.08, 302.0, 0.0),
        (14, Group::Lubricant, 45.08, 0.0, 0.0),
    ];
    for &(ex, g, api, t, p) in errs {
        let r = calculator::volume_correction(&VcfInput {
            rho60: m::api_to_kgm3(api),
            group: g,
            t,
            t_unit: TempUnit::F,
            p,
            p_unit: PressureUnit::Psig,
            base: Base::F60,
        });
        assert!(r.is_err(), "6.1 ej{ex} debe salir de rango");
    }
    // Volumen negativo o no escrito: error, no se calcula.
    assert!(volume_at_base(-1.0, 1.0).is_err());
    assert!(volume_at_base(f64::NAN, 1.0).is_err());
    assert_eq!(volume_at_base(0.0, 1.03301).unwrap(), 0.0);
}

#[test]
fn type1m_examples_11_1_7_1_volume() {
    use api_core::calculator::volume_at_base;
    // (ej, grupo, ρ base kg/m³, base °C, t °C, P, unidad P, V a t y P,
    //  CTPL, CTPL redondeado, V base)
    #[allow(clippy::type_complexity)]
    let cases: &[(
        u8,
        Group,
        f64,
        f64,
        f64,
        f64,
        PressureUnit,
        f64,
        f64,
        f64,
        f64,
    )] = &[
        (
            1,
            Group::Crude,
            772.3,
            15.0,
            -32.8,
            24.6,
            PressureUnit::Bar,
            9885.0,
            1.050152596978,
            1.05015,
            10380.7584211291,
        ),
        (
            2,
            Group::Crude,
            772.3,
            20.0,
            -32.8,
            24.65,
            PressureUnit::Bar,
            397498.0,
            1.055035081947,
            1.05504,
            419374.335003641,
        ),
        (
            3,
            Group::Product,
            865.6,
            15.0,
            87.32,
            75.0,
            PressureUnit::Kpa,
            48.75,
            0.940490975260,
            0.94049,
            45.848935043908,
        ),
        (
            4,
            Group::Product,
            793.5,
            15.0,
            27.37,
            17.05,
            PressureUnit::Bar,
            200.2,
            0.989880764627,
            0.98988,
            198.174129078352,
        ),
        (
            5,
            Group::Product,
            772.3,
            20.0,
            -36.0,
            8.6,
            PressureUnit::Bar,
            1502.3,
            1.060733253446,
            1.06073,
            1593.53956665203,
        ),
        (
            6,
            Group::Product,
            657.3,
            15.0,
            27.35,
            1235.0,
            PressureUnit::Kpa,
            1000.0,
            0.984119864783,
            0.98412,
            984.119864783435,
        ),
    ];
    // ρ a t y P de la Adenda 2: ρT · CTPL sin redondear (antes, con el CTPL redondeado).
    let rho7 = [
        811.032850646233,
        814.803593787420,
        814.088988184753,
        785.470386731631,
        819.204291636398,
        646.861987122152,
    ];
    for &(ex, g, rho_b, base, t, p, pu, v, ctpl, ctpl_r, vb) in cases {
        let r = m::type1m(rho_b, base, t, p, pu, g, None).unwrap();
        near(&format!("7.1 ej{ex} CTPL"), r.ctpl, ctpl);
        assert_eq!(r.ctpl_rounded, ctpl_r, "7.1 ej{ex} CTPL redondeado");
        near(
            &format!("7.1 ej{ex} V base"),
            volume_at_base(v, r.ctpl).unwrap(),
            vb,
        );
        near(
            &format!("7.1 ej{ex} ρ a t y P"),
            r.rho_tp,
            rho7[ex as usize - 1],
        );
    }
    // Ej. 7: α60 dado, solo en el núcleo.
    let r = m::type1m(
        641.8,
        15.0,
        89.9,
        45.35,
        PressureUnit::Bar,
        Group::Crude,
        Some(0.000446759),
    )
    .unwrap();
    near("7.1 ej7 CTPL", r.ctpl, 0.956939054283);
    assert_eq!(r.ctpl_rounded, 0.95694);
    near(
        "7.1 ej7 V base",
        volume_at_base(47.85, r.ctpl).unwrap(),
        45.789533747419,
    );
    near("7.1 ej7 ρ a t y P", r.rho_tp, 614.163485038521);
    // Ej. 8 a 11: fuera de los límites.
    let errs: &[(u8, Group, f64, f64, f64, PressureUnit)] = &[
        (8, Group::Crude, 610.46, -50.025, -5.0, PressureUnit::Kpa),
        (
            9,
            Group::Product,
            1163.55,
            150.025,
            10343.0,
            PressureUnit::Kpa,
        ),
        (
            10,
            Group::Lubricant,
            800.849,
            -50.025,
            0.0,
            PressureUnit::Kpa,
        ),
        (
            11,
            Group::Lubricant,
            1163.55,
            150.025,
            103.43,
            PressureUnit::Bar,
        ),
    ];
    for &(ex, g, rho_b, t, p, pu) in errs {
        assert!(
            m::type1m(rho_b, 15.0, t, p, pu, g, None).is_err(),
            "7.1 ej{ex} debe salir de rango"
        );
    }
}

#[test]
fn type3_and_type3m_examples_volumes() {
    use api_core::calculator::volume_at_base;
    // §11.1.6.3: (ej, grupo, α60, ρ obs, unidad, to, Po, t, P, Vo, V base, V a t y P).
    #[allow(clippy::type_complexity)]
    let c3: &[(
        u8,
        Group,
        Option<f64>,
        f64,
        &str,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    )] = &[
        (
            1,
            Group::Crude,
            None,
            823.7,
            "kgm3",
            80.25,
            -5.0,
            -57.9,
            0.0,
            1000.0,
            989.990602512848,
            936.634084363292,
        ),
        (
            2,
            Group::Crude,
            None,
            0.7233,
            "dr",
            -57.95,
            113.5,
            301.95,
            1342.0,
            9988.7,
            10879.5060165477,
            12729.4544055576,
        ),
        (
            3,
            Group::Product,
            None,
            0.8665,
            "dr",
            68.02,
            11.0,
            150.3,
            534.0,
            285.45,
            284.436940266107,
            295.586050990898,
        ),
        (
            4,
            Group::Product,
            None,
            41.4,
            "api",
            72.04,
            375.0,
            -58.0,
            47.75,
            14.95,
            14.893534494788,
            14.091278574412,
        ),
        (
            5,
            Group::Product,
            None,
            790.53,
            "kgm3",
            35.34,
            38.4,
            127.98,
            121.8,
            99998.0,
            101455.297101008,
            105593.062530991,
        ),
        (
            6,
            Group::Product,
            None,
            602.6,
            "kgm3",
            74.33,
            2.0,
            -50.0,
            -2.33,
            501.7,
            495.109922341430,
            451.319834324387,
        ),
        (
            7,
            Group::Crude,
            Some(0.00057634),
            853.7,
            "kgm3",
            84.5,
            157.0,
            97.4,
            0.0,
            10000.0,
            9866.18119471803,
            10084.9644601740,
        ),
        (
            8,
            Group::Lubricant,
            None,
            -14.1,
            "api",
            -57.9,
            233.0,
            60.0,
            245.0,
            251.2,
            260.117009046524,
            259.942678128494,
        ),
        (
            9,
            Group::Lubricant,
            None,
            36.43,
            "api",
            302.0,
            1499.97,
            98.65,
            568.33,
            999.6,
            917.103113370660,
            928.381502424912,
        ),
        (
            12,
            Group::Crude,
            None,
            -9.1,
            "api",
            89.08,
            0.43,
            97.06,
            27.75,
            1000.0,
            992.655673734276,
            1001.96012648983,
        ),
        (
            13,
            Group::Crude,
            None,
            105.3,
            "api",
            87.9,
            172.34,
            237.8,
            0.0,
            1000.0,
            977.659505441647,
            1175.02276434999,
        ),
        (
            18,
            Group::Lubricant,
            None,
            -14.15,
            "api",
            -57.95,
            233.7,
            60.0,
            245.66,
            1000.0,
            1035.49894579718,
            1034.80349068147,
        ),
    ];
    for &(ex, g, a, d, u, to, po, t, p, vo, vb, va) in c3 {
        let r = m::type3(to_kgm3(d, u), to, po, t, p, g, a).unwrap();
        let v60 = volume_at_base(vo, r.observed.ctpl).unwrap();
        near(&format!("6.3 ej{ex} V base"), v60, vb);
        near(&format!("6.3 ej{ex} V a t y P"), v60 / r.alternate.ctpl, va);
        // Un volumen medido en la condición alterna (el medidor) vuelve a la base con su CTPL.
        near(
            &format!("6.3 ej{ex} V medidor → base"),
            volume_at_base(va, r.alternate.ctpl).unwrap(),
            vb,
        );
    }
    // §11.1.7.3: (ej, grupo, α60, ρ obs, to °C, Po, t °C, P, unidad P, base °C, Vo, V base, V a t y P).
    #[allow(clippy::type_complexity)]
    let c3m: &[(
        u8,
        Group,
        Option<f64>,
        f64,
        f64,
        f64,
        f64,
        f64,
        PressureUnit,
        f64,
        f64,
        f64,
        f64,
    )] = &[
        (
            1,
            Group::Crude,
            None,
            823.687,
            26.82,
            -5.0,
            90.0,
            0.0,
            PressureUnit::Kpa,
            15.0,
            1247.65,
            1234.53727908176,
            1324.08293887418,
        ),
        (
            2,
            Group::Crude,
            None,
            758.7,
            -40.0,
            2.15,
            90.0,
            24.35,
            PressureUnit::Bar,
            15.0,
            1000.0,
            1065.25481274655,
            1167.51092161033,
        ),
        (
            3,
            Group::Crude,
            None,
            823.687,
            26.82,
            -5.0,
            68.45,
            0.0,
            PressureUnit::Kpa,
            20.0,
            243.85,
            242.362757386791,
            253.449951373001,
        ),
        (
            4,
            Group::Product,
            None,
            817.55,
            22.25,
            2585.0,
            102.35,
            3505.0,
            PressureUnit::Kpa,
            15.0,
            9987.5,
            9944.84454329600,
            10740.1454288640,
        ),
        (
            5,
            Group::Product,
            None,
            799.0,
            1.85,
            1835.0,
            45.95,
            10342.0,
            PressureUnit::Kpa,
            20.0,
            15.85,
            16.150478106258,
            16.378581579726,
        ),
        (
            6,
            Group::Product,
            None,
            779.6,
            5.45,
            1708.0,
            -44.95,
            348.0,
            PressureUnit::Kpa,
            15.0,
            201.5,
            204.025679340181,
            191.073619112863,
        ),
        (
            7,
            Group::Crude,
            Some(0.00057634),
            853.7,
            29.2,
            395.0,
            55.05,
            6505.0,
            PressureUnit::Kpa,
            15.0,
            1000.0,
            985.506440925726,
            1022.88543009788,
        ),
        (
            8,
            Group::Lubricant,
            None,
            1204.65,
            -49.95,
            31.1,
            67.65,
            13.65,
            PressureUnit::Bar,
            15.0,
            200.04,
            207.178930937679,
            213.151916988322,
        ),
    ];
    for &(ex, g, a, d, to, po, t, p, pu, base, vo, vb, va) in c3m {
        let r = m::type3m(d, to, po, t, p, pu, base, g, a).unwrap();
        let vt = volume_at_base(vo, r.ctpl_obs).unwrap();
        near(&format!("7.3 ej{ex} V base"), vt, vb);
        near(&format!("7.3 ej{ex} V a t y P"), vt / r.ctpl, va);
        near(
            &format!("7.3 ej{ex} V medidor → base"),
            volume_at_base(va, r.ctpl).unwrap(),
            vb,
        );
    }
}

#[test]
fn type2_and_type2m_examples_volume() {
    use api_core::calculator::volume_at_base;
    // §11.1.6.2: (ej, grupo, ρ obs, unidad, t °F, P psig, Vo, CTPL, CTPL redondeado, V60).
    #[allow(clippy::type_complexity)]
    let c2: &[(u8, Group, f64, &str, f64, f64, f64, f64, f64, f64)] = &[
        (
            1,
            Group::Crude,
            823.7,
            "kgm3",
            80.3,
            -5.0,
            1000.0,
            0.989966310837,
            0.98997,
            989.966310837071,
        ),
        (
            2,
            Group::Crude,
            0.72332,
            "dr",
            -57.95,
            113.5,
            637483.0,
            1.089175718656,
            1.08918,
            694331.004655808,
        ),
        (
            3,
            Group::Product,
            0.8665,
            "dr",
            68.0,
            11.0,
            28.45,
            0.996459956576,
            0.99646,
            28.349285764593,
        ),
        (
            4,
            Group::Product,
            41.4,
            "api",
            72.0,
            375.0,
            200.5,
            0.996242356288,
            0.99624,
            199.746592435773,
        ),
        (
            5,
            Group::Product,
            803.141,
            "kgm3",
            25.3,
            267.0,
            9998.7,
            1.019851328373,
            1.01985,
            10197.1874770065,
        ),
        (
            6,
            Group::Product,
            0.7322,
            "dr",
            139.0,
            100.0,
            1000.0,
            0.949542039808,
            0.94954,
            949.542039808338,
        ),
        (
            8,
            Group::Lubricant,
            23.6,
            "api",
            78.7,
            128.0,
            2500.0,
            0.993432272113,
            0.99343,
            2483.58068028317,
        ),
        (
            9,
            Group::Lubricant,
            62.0,
            "api",
            302.0,
            1499.97,
            989.4,
            0.911973582698,
            0.91197,
            902.306662720965,
        ),
    ];
    for &(ex, g, d, u, t, p, vo, ctpl, ctpl_r, vb) in c2 {
        let r = m::type2(to_kgm3(d, u), t, p, g, None).unwrap();
        near(&format!("6.2 ej{ex} CTPL"), r.factors.ctpl, ctpl);
        assert_eq!(r.factors.ctpl_rounded, ctpl_r, "6.2 ej{ex} CTPL redondeado");
        near(
            &format!("6.2 ej{ex} V60"),
            volume_at_base(vo, r.factors.ctpl).unwrap(),
            vb,
        );
    }
    // Ej. 7: α60 dado, solo en el núcleo.
    let r = m::type2(853.7, 84.5, 573.0, Group::Crude, Some(0.00057634)).unwrap();
    near("6.2 ej7 CTPL", r.factors.ctpl, 0.988761797787);
    near(
        "6.2 ej7 V60",
        volume_at_base(5000.0, r.factors.ctpl).unwrap(),
        4943.80898893649,
    );
    // Ej. 10 a 16: fuera de rango.
    let e2: &[(u8, Group, f64, &str, f64, f64)] = &[
        (10, Group::Crude, 169.16, "api", -58.05, 0.0),
        (11, Group::Crude, -13.88, "api", 302.08, 1500.12),
        (12, Group::Product, 470.17, "kgm3", -58.05, 0.0),
        (13, Group::Product, 1209.52, "kgm3", 302.08, 1500.05),
        (14, Group::Lubricant, -14.53, "api", 60.0, 0.0),
        (15, Group::Lubricant, 66.48, "api", 72.32, 0.0),
        (16, Group::Lubricant, -14.51, "api", -57.97, 240.7),
    ];
    for &(ex, g, d, u, t, p) in e2 {
        assert!(
            m::type2(to_kgm3(d, u), t, p, g, None).is_err(),
            "6.2 ej{ex} debe salir de rango"
        );
    }

    // §11.1.7.2 (base 15 °C): (ej, grupo, ρ obs, t °C, P, unidad, Vo, ρ60, CTPL, CTPL redondeado, V15).
    #[allow(clippy::type_complexity)]
    let c2m: &[(
        u8,
        Group,
        f64,
        f64,
        f64,
        PressureUnit,
        f64,
        f64,
        f64,
        f64,
        f64,
    )] = &[
        (
            1,
            Group::Product,
            721.1,
            82.35,
            10005.0,
            PressureUnit::Kpa,
            10000.0,
            770.349118751609,
            0.935469615495,
            0.93547,
            9354.69615495167,
        ),
        (
            2,
            Group::Crude,
            823.7,
            26.8,
            -5.0,
            PressureUnit::Kpa,
            1000.0,
            832.024016649536,
            0.989507855128,
            0.98951,
            989.507855127724,
        ),
        (
            3,
            Group::Crude,
            722.6,
            -50.0,
            115.0,
            PressureUnit::Kpa,
            145902.0,
            663.869868377549,
            1.087624553315,
            1.08762,
            158686.597577785,
        ),
        (
            4,
            Group::Product,
            865.6,
            20.0,
            11.25,
            PressureUnit::Bar,
            99873.0,
            868.036119189528,
            0.996745918181,
            0.99675,
            99548.0050864555,
        ),
        (
            5,
            Group::Product,
            817.59,
            22.25,
            2587.3,
            PressureUnit::Kpa,
            400.15,
            820.692469224813,
            0.995731337103,
            0.99573,
            398.441894541839,
        ),
        (
            6,
            Group::Product,
            798.9,
            1.85,
            1835.0,
            PressureUnit::Kpa,
            1998.7,
            787.383920775576,
            1.014084776732,
            1.01408,
            2026.85124325365,
        ),
        (
            7,
            Group::Product,
            779.6,
            5.47,
            1710.0,
            PressureUnit::Kpa,
            89987.0,
            769.471465004491,
            1.012513015157,
            1.01251,
            91113.0086949391,
        ),
        (
            9,
            Group::Lubricant,
            1204.6,
            -49.97,
            31.1,
            PressureUnit::Bar,
            100.0,
            1162.72940184,
            1.035699886134,
            1.03570,
            103.569988613388,
        ),
        (
            10,
            Group::Lubricant,
            734.3,
            150.0,
            100.0,
            PressureUnit::Kpa,
            987.37,
            820.630280570930,
            0.894419840177,
            0.89442,
            883.123317595915,
        ),
    ];
    for &(ex, g, d, t, p, pu, vo, rho60, ctpl, ctpl_r, vb) in c2m {
        let r = m::type2m(d, t, 15.0, p, pu, g, None).unwrap();
        near(&format!("7.2 ej{ex} ρ60"), r.rho60, rho60);
        near(&format!("7.2 ej{ex} CTPL"), r.ctpl, ctpl);
        assert_eq!(r.ctpl_rounded, ctpl_r, "7.2 ej{ex} CTPL redondeado");
        near(
            &format!("7.2 ej{ex} V15"),
            volume_at_base(vo, r.ctpl).unwrap(),
            vb,
        );
    }
    // Ej. 8: α60 dado, solo en el núcleo.
    let r = m::type2m(
        853.7,
        29.18,
        15.0,
        395.0,
        PressureUnit::Kpa,
        Group::Crude,
        Some(0.0005763),
    )
    .unwrap();
    near("7.2 ej8 ρ60", r.rho60, 865.736878409727);
    near("7.2 ej8 CTPL", r.ctpl, 0.985528368620);
    near(
        "7.2 ej8 V15",
        volume_at_base(8501.3, r.ctpl).unwrap(),
        8378.27232014771,
    );
    // Ej. 11 a 17: fuera de rango (el 17 porque ρ60 queda recortado en el límite del grupo).
    let e2m: &[(u8, Group, f64, f64, f64, PressureUnit)] = &[
        (11, Group::Crude, 470.27, -50.05, 0.0, PressureUnit::Kpa),
        (
            12,
            Group::Crude,
            1201.85,
            150.03,
            103.425,
            PressureUnit::Bar,
        ),
        (13, Group::Product, 470.17, -50.05, 0.0, PressureUnit::Kpa),
        (
            14,
            Group::Product,
            1209.56,
            150.02,
            10342.5,
            PressureUnit::Kpa,
        ),
        (
            15,
            Group::Lubricant,
            1208.52,
            15.56,
            10342.5,
            PressureUnit::Kpa,
        ),
        (16, Group::Lubricant, 714.245, 22.42, 0.0, PressureUnit::Kpa),
        (17, Group::Lubricant, 723.45, 0.42, 0.0, PressureUnit::Kpa),
    ];
    for &(ex, g, d, t, p, pu) in e2m {
        assert!(
            m::type2m(d, t, 15.0, p, pu, g, None).is_err(),
            "7.2 ej{ex} debe salir de rango"
        );
    }
}

/// Intermedios de §11.1.6.1 y §11.1.7.1 tal como los imprimen los ejemplos de la norma
/// (t*, ρ*, α60, Δt, CTL, Fp, CPL, CTPL y, en métrico, ρ60 y CTL de 60 °F a la base). Son los
/// valores que la pantalla muestra en «Pasos del cálculo».
#[test]
fn vcf_intermediates_11_1_6_1_and_11_1_7_1() {
    use api_core::calculator::{BaseKind, rho60_from_base, volume_correction};
    let c61 = [
        (
            1,
            Group::Crude,
            BaseKind::Api60,
            17.785_f64,
            -27.7_f64,
            0_f64,
            [
                -27.712499233089,
                946.921215770785,
                0.000380407044,
                -87.719374133089,
                1.033011591958,
                0.305779891997,
                1.000000000000,
                1.033011591958,
            ],
        ),
        (
            2,
            Group::Crude,
            BaseKind::Api60,
            -10_f64,
            301.93_f64,
            1500_f64,
            [
                301.993163042978,
                1.16346509372e+03,
                0.000251982006,
                241.986288142978,
                0.938051116886,
                0.427958509999,
                1.006460852301,
                0.944111726603,
            ],
        ),
        (
            3,
            Group::Product,
            BaseKind::Api60,
            19.4_f64,
            48.04_f64,
            -7.3_f64,
            [
                48.043878159606,
                936.787006219757,
                0.000406689168,
                -11.962996740394,
                1.004858068990,
                0.384339609206,
                1.000000000000,
                1.004858068990,
            ],
        ),
        (
            4,
            Group::Product,
            BaseKind::Rd60,
            0.7943_f64,
            85_f64,
            247.3_f64,
            [
                85.013358222928,
                793.521270459968,
                0.000524557068,
                25.006483322928,
                0.986832406683,
                0.664706197066,
                1.001646525013,
                0.988457250925,
            ],
        ),
        (
            5,
            Group::Product,
            BaseKind::Api60,
            48.0015_f64,
            55.9_f64,
            350_f64,
            [
                55.905838569594,
                787.521450184768,
                0.000532585048,
                -4.101036330406,
                1.002182725702,
                0.608111538634,
                1.002132930093,
                1.004320311396,
            ],
        ),
        (
            6,
            Group::Product,
            BaseKind::D60,
            657.3_f64,
            27.3_f64,
            1234.5_f64,
            [
                27.298898616759,
                657.303689061482,
                0.000816362130,
                -32.707976283241,
                1.026475833518,
                0.993527440282,
                1.012417396817,
                1.039221991267,
            ],
        ),
        (
            8,
            Group::Lubricant,
            BaseKind::Api60,
            42.9_f64,
            129.3_f64,
            138.8_f64,
            [
                129.325201088023,
                810.557237278501,
                0.000430296571,
                69.318326188023,
                0.969922293864,
                0.732650236105,
                1.001017953704,
                0.970909629855,
            ],
        ),
        (
            15,
            Group::Crude,
            BaseKind::Api60,
            100_f64,
            200_f64,
            0_f64,
            [
                200.043348977974,
                610.633490386188,
                0.000914776512,
                140.036474077974,
                0.868288296907,
                4.092820997603,
                1.000000000000,
                0.868288296907,
            ],
        ),
    ];
    for (ex, g, kind, x, t, p, w) in c61 {
        let rho60 = rho60_from_base(kind, x, g).unwrap().rho60;
        let v = volume_correction(&VcfInput {
            rho60,
            group: g,
            t,
            t_unit: TempUnit::F,
            p,
            p_unit: PressureUnit::Psig,
            base: Base::F60,
        })
        .unwrap();
        let a = &v.alt;
        let dt = a.t68 - m::T60_68;
        for (name, got, want) in [
            ("t*", a.t68, w[0]),
            ("ρ*", a.rho60_68, w[1]),
            ("α60", a.alpha60, w[2]),
            ("Δt", dt, w[3]),
            ("CTL", v.ctl, w[4]),
            ("Fp", a.fp_psi, w[5]),
            ("CPL", v.cpl, w[6]),
            ("CTPL", v.ctpl, w[7]),
        ] {
            near(&format!("6.1 ej{ex} {name}"), got, want);
        }
        assert_eq!(v.ctl_base, None);
    }
    let c71 = [
        (
            1,
            Group::Crude,
            15,
            PressureUnit::Bar,
            772.3_f64,
            -32.8_f64,
            24.6_f64,
            [
                771.858049874826,
                1.000572579894,
                -27.052381115706,
                771.861087987332,
                0.000572529607,
                -87.059256015706,
                1.049020399586,
                0.462386457487,
                1.001652488031,
                1.050753893241,
                1.048420095319,
                1.050152596978,
            ],
        ),
        (
            2,
            Group::Crude,
            20,
            PressureUnit::Bar,
            772.3_f64,
            -32.8_f64,
            24.65_f64,
            [
                775.822887700255,
                0.995459159873,
                -27.052381115706,
                775.825910286592,
                0.000566692787,
                -87.059256015706,
                1.048529743821,
                0.456638589390,
                1.001635234957,
                1.050244336311,
                1.053312668251,
                1.055035081947,
            ],
        ),
        (
            3,
            Group::Product,
            15,
            PressureUnit::Kpa,
            865.6_f64,
            87.32_f64,
            75_f64,
            [
                865.209799447010,
                1.000450989521,
                189.216725285673,
                865.212481716614,
                0.000450934025,
                129.209850385673,
                0.940840865293,
                0.725556454792,
                1.000078931033,
                0.940915126834,
                0.940416747194,
                0.940490975260,
            ],
        ),
        (
            4,
            Group::Product,
            15,
            PressureUnit::Bar,
            793.5_f64,
            27.37_f64,
            17.05_f64,
            [
                793.083483971112,
                1.000525185891,
                81.278374938351,
                793.086347200399,
                0.000525132553,
                21.271500038351,
                0.988793028121,
                0.656392797417,
                1.001625828532,
                0.990400636038,
                0.988274000560,
                0.989880764627,
            ],
        ),
        (
            5,
            Group::Product,
            20,
            PressureUnit::Bar,
            772.3_f64,
            -36_f64,
            8.6_f64,
            [
                776.056458538058,
                0.995159555056,
                -32.813394933532,
                776.059681241792,
                0.000604029957,
                -92.820269833532,
                1.055011702151,
                0.445919193636,
                1.000556515516,
                1.055598832533,
                1.060143267269,
                1.060733253446,
            ],
        ),
        (
            6,
            Group::Product,
            15,
            PressureUnit::Kpa,
            657.3_f64,
            27.35_f64,
            1235_f64,
            [
                656.763156816252,
                1.000817407583,
                81.242365479576,
                656.766847523136,
                0.000817393835,
                21.235490579576,
                0.982555008412,
                1.342969568596,
                1.002411349381,
                0.984924291823,
                0.981752516460,
                0.984119864783,
            ],
        ),
    ];
    for (ex, g, bt, pu, rho_b, t, p, w) in c71 {
        let (kind, base) = if bt == 15 {
            (BaseKind::D15, Base::C15)
        } else {
            (BaseKind::D20, Base::C20)
        };
        let rho60 = rho60_from_base(kind, rho_b, g).unwrap().rho60;
        let v = volume_correction(&VcfInput {
            rho60,
            group: g,
            t,
            t_unit: TempUnit::C,
            p,
            p_unit: pu,
            base,
        })
        .unwrap();
        let a = &v.alt;
        for (name, got, want) in [
            ("ρ60", rho60, w[0]),
            ("CTL,60", v.ctl_base.unwrap(), w[1]),
            ("t*", a.t68, w[2]),
            ("ρ*", a.rho60_68, w[3]),
            ("α60", a.alpha60, w[4]),
            ("Δt", a.t68 - m::T60_68, w[5]),
            ("CTL*", a.ctl, w[6]),
            ("Fp", a.fp_psi, w[7]),
            ("CPL", v.cpl, w[8]),
            ("CTPL*", a.ctpl, w[9]),
            ("CTL", v.ctl, w[10]),
            ("CTPL", v.ctpl, w[11]),
        ] {
            near(&format!("7.1 ej{ex} {name}"), got, want);
        }
    }
}

// ---------- ASTM D1298-24 §10.5, Ec. 10 ----------
// La norma no trae un ejemplo numérico de la Ec. 10: se comprueba la ecuación tal como está
// impresa y que entra antes del HYC.
#[test]
fn d1298_eq10_scale_reference() {
    let mut i = d1298_input(858.29, ReadingUnit::KgM3, 25.0, Base::C15);
    let plain = d1298::calculate(&i).unwrap();
    // Escala a la misma temperatura de la base: no cambia nada.
    i.scale_ref = Some(15.0);
    let same = d1298::calculate(&i).unwrap();
    assert_eq!(same.scale_corrected, Some(858.29));
    assert_eq!(same.step5_kgm3_base, plain.step5_kgm3_base);
    // Escala de 20 °C para reportar a 15 °C: 858,29 / (1 − (23e−6·5 − 2e−8·25)).
    i.scale_ref = Some(20.0);
    let s = d1298::calculate(&i).unwrap();
    let want = 858.29 / (1.0 - (23e-6 * 5.0 - 2e-8 * 25.0));
    assert!((s.scale_corrected.unwrap() - want).abs() < 1e-9);
    assert_eq!(s.step1_kgm3, s.scale_corrected.unwrap());
    assert!((s.step3_kgm3_hyc - want * s.step2_hyc).abs() < 1e-9);
    // Solo con lecturas en kg/m³ y base métrica.
    let mut api = d1298_input(33.2, ReadingUnit::Api, 77.0, Base::F60);
    api.scale_ref = Some(20.0);
    assert!(d1298::calculate(&api).is_err());
}
