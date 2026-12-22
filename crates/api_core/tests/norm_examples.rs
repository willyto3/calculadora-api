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
