//! API MPMS 11.4.1 (2018): Tabla 1, ejemplos de §8 y algunas filas del Anexo A.

use api_core::calculator::TempUnit;
use api_core::mpms11_4_1::{
    WaterBase, WaterInput, WaterPressureUnit, WaterWarning, ctdw, density, water,
};
use api_core::mpms11_5::round_half_up;

fn r3(x: f64) -> f64 {
    round_half_up(x, 0.001)
}

#[test]
fn table_1_reference_densities() {
    assert_eq!(r3(density((60.0 - 32.0) / 1.8)), WaterBase::F60.density());
    assert_eq!(r3(density(15.0)), WaterBase::C15.density());
    assert_eq!(r3(density(20.0)), WaterBase::C20.density());
}

#[test]
fn annex_a_sample_rows() {
    // Valores representativos del Anexo A (de 1 °C en 1 °C), solo unas filas.
    for (t, rho) in [
        (1.0, 999.901),
        (4.0, 999.974),
        (12.0, 999.500),
        (25.0, 997.046),
        (40.0, 992.215),
    ] {
        assert_eq!(r3(density(t)), rho, "{t} °C");
    }
}

#[test]
fn example_8_1_usc() {
    // 78,0 °F, 284,0 psig, barómetro 13,696 psia, base 60 °F.
    let r = water(&WaterInput {
        t: 78.0,
        t_unit: TempUnit::F,
        p_gauge: 284.0,
        p_baro: Some(13.696),
        p_unit: WaterPressureUnit::Psi,
        base: WaterBase::F60,
        volume: Some(100.0),
    })
    .unwrap();
    assert_eq!(r.t_c, 25.55);
    assert_eq!(r.dp_kpa, 1951.0);
    assert_eq!(r.rho_t, 996.903);
    assert_eq!(r.ctl, 0.997885);
    assert!((r.f - 4.51e-7).abs() < 5e-10, "F = {}", r.f);
    assert_eq!(r.cpl, 1.000880);
    assert_eq!(r.ctpl, 0.998763);
    assert_eq!(r.rho_tp, 997.780);
    assert!((r.volume_base.unwrap() - 99.8763).abs() < 1e-9);
    assert!(r.warnings.is_empty() || r.warnings.len() == 1);
}

#[test]
fn example_8_3_si() {
    // 12,00 °C, 1405,0 kPa man., barómetro 96,325 kPa, base 15 °C.
    let r = water(&WaterInput {
        t: 12.0,
        t_unit: TempUnit::C,
        p_gauge: 1405.0,
        p_baro: Some(96.325),
        p_unit: WaterPressureUnit::Kpa,
        base: WaterBase::C15,
        volume: None,
    })
    .unwrap();
    assert_eq!(r.dp_kpa, 1400.0);
    assert_eq!(r.rho_t, 999.500);
    assert_eq!(r.ctl, 1.000398);
    assert!((r.f - 4.743e-7).abs() < 5e-11, "F = {}", r.f);
    assert_eq!(r.cpl, 1.000664);
    assert_eq!(r.ctpl, 1.001063);
    assert_eq!(r.rho_tp, 1000.164);
}

#[test]
fn example_8_2_ctdw_usc() {
    // Probador a 80,7 °F y medida de prueba a 83,0 °F. La norma imprime ρp = 999,500,
    // errata: el CTDW impreso (0,999633) sale de ρp = 996,500.
    let c = ctdw(80.7, 83.0, TempUnit::F).unwrap();
    assert_eq!(c.t_prover_c, 27.05);
    assert_eq!(c.t_measure_c, 28.35);
    assert_eq!(c.rho_measure, 996.134);
    assert_eq!(c.rho_prover, 996.500);
    assert_eq!(c.ctdw, 0.999633);
}

#[test]
fn example_8_4_ctdw_si() {
    let c = ctdw(19.0, 18.4, TempUnit::C).unwrap();
    assert_eq!(c.rho_measure, 998.523);
    assert_eq!(c.rho_prover, 998.407);
    assert_eq!(c.ctdw, 1.000116);
}

/// Fuera de 0 a 100 °C el agua no es líquida a presión atmosférica: error, no solo aviso.
#[test]
fn water_outside_0_to_100_c_is_an_error() {
    let at = |t: f64| {
        water(&WaterInput {
            t,
            t_unit: TempUnit::C,
            p_gauge: 0.0,
            p_baro: None,
            p_unit: WaterPressureUnit::Kpa,
            base: WaterBase::C15,
            volume: None,
        })
    };
    assert!(at(-5.0).is_err());
    assert!(at(120.0).is_err());
    assert!(at(45.0).is_ok());
}

/// El CTDW tiene el mismo límite que la densidad: 0 a 100 °C. Antes, −50 y 200 °C daban 1,281800.
#[test]
fn ctdw_outside_0_to_100_c_is_an_error() {
    assert!(ctdw(-50.0, 200.0, TempUnit::C).is_err());
    assert!(ctdw(200.0, 20.0, TempUnit::C).is_err());
    assert!(ctdw(20.0, -0.5, TempUnit::C).is_err());
    assert!(ctdw(31.0, 60.0, TempUnit::F).is_err());
    // Entre 40 y 100 °C sigue el aviso de §5.
    assert!(ctdw(45.0, 20.0, TempUnit::C).unwrap().out_of_range);
    assert!(!ctdw(20.0, 21.0, TempUnit::C).unwrap().out_of_range);
}

/// El sesgo de §6.4 se mira en Δp: 1013,25 mbar escritos en kPa avisan. Más de diez veces los
/// 10 000 kPa de §5 no dan un CPL sin sentido.
#[test]
fn water_pressure_warnings_and_limit() {
    let at = |p_gauge: f64, p_baro: Option<f64>| {
        water(&WaterInput {
            t: 20.0,
            t_unit: TempUnit::C,
            p_gauge,
            p_baro,
            p_unit: WaterPressureUnit::Kpa,
            base: WaterBase::C15,
            volume: None,
        })
    };
    let bias = [WaterWarning::PressureBias];
    let r = at(0.0, Some(1013.25)).unwrap();
    assert_eq!((r.dp_kpa, &r.warnings[..]), (912.0, &bias[..]));
    assert!(at(800.0, None).unwrap().warnings.is_empty());
    assert_eq!(at(1405.0, Some(96.325)).unwrap().warnings, bias);
    assert_eq!(at(10_000.0, None).unwrap().warnings, bias);
    let range = [WaterWarning::PressureRange];
    assert_eq!(at(10_001.0, None).unwrap().warnings, range);
    assert!(at(1e12, None).is_err());
}
