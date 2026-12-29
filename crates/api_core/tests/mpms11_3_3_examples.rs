//! API MPMS 11.3.3 (2019): ejemplos de §4.1, §4.2 y del Anexo E.

use api_core::calculator::TempUnit;
use api_core::mpms11_1::PressureUnit;
use api_core::mpms11_3_3::{EthanolBase, EthanolGrade, EthanolInput, cpl, ethanol, fs};
use api_core::mpms11_5::round_half_up;

fn input(
    grade: EthanolGrade,
    t: f64,
    unit: TempUnit,
    p: f64,
    pu: PressureUnit,
    base: EthanolBase,
) -> EthanolInput {
    EthanolInput {
        grade,
        t,
        t_unit: unit,
        p,
        p_unit: pu,
        base,
        volume: None,
        density_base: None,
        density_observed: None,
    }
}

#[test]
fn section_4_vcf_at_zero_pressure() {
    let cases = [
        (
            EthanolGrade::Plus99,
            85.0,
            TempUnit::F,
            EthanolBase::F60,
            0.98496,
        ),
        (
            EthanolGrade::Plus99,
            30.0,
            TempUnit::C,
            EthanolBase::C15,
            0.98377,
        ),
        (
            EthanolGrade::From95To99,
            85.0,
            TempUnit::F,
            EthanolBase::F60,
            0.98485,
        ),
        (
            EthanolGrade::From95To99,
            30.0,
            TempUnit::C,
            EthanolBase::C15,
            0.98366,
        ),
    ];
    for (g, t, u, b, vcf) in cases {
        let r = ethanol(&input(g, t, u, 0.0, PressureUnit::Psig, b)).unwrap();
        assert_eq!(r.ctl, vcf, "{g:?} {t}");
        assert_eq!(r.ctpl, vcf, "{g:?} {t}");
    }
}

#[test]
fn section_4_volume_and_density() {
    // 10 000 gal de 99+ % a 85 °F → 9850 gal; 793,51 kg/m³ a 15 °C → 780,63 a 30 °C;
    // 780,09 kg/m³ a 30 °C (95-99 %) → 793,05 a 15 °C.
    let mut i = input(
        EthanolGrade::Plus99,
        85.0,
        TempUnit::F,
        0.0,
        PressureUnit::Psig,
        EthanolBase::F60,
    );
    i.volume = Some(10_000.0);
    assert_eq!(
        round_half_up(ethanol(&i).unwrap().volume_base.unwrap(), 1.0),
        9850.0
    );
    let mut i = input(
        EthanolGrade::Plus99,
        30.0,
        TempUnit::C,
        0.0,
        PressureUnit::Psig,
        EthanolBase::C15,
    );
    i.density_base = Some(793.51);
    assert_eq!(
        round_half_up(ethanol(&i).unwrap().density_tp.unwrap(), 0.01),
        780.63
    );
    let mut i = input(
        EthanolGrade::From95To99,
        30.0,
        TempUnit::C,
        0.0,
        PressureUnit::Psig,
        EthanolBase::C15,
    );
    i.density_observed = Some(780.09);
    assert_eq!(
        round_half_up(ethanol(&i).unwrap().density_base.unwrap(), 0.01),
        793.05
    );
}

#[test]
fn annex_e_pressure() {
    assert_eq!(round_half_up(fs(86.0, TempUnit::F), 1e-4), 0.7569);
    assert_eq!(round_half_up(cpl(86.0, TempUnit::F, 725.0), 1e-6), 1.005518);
    assert_eq!(round_half_up(fs(30.0, TempUnit::C), 0.01), 1097.84);
    // 5 MPa man. = 725,19 psig.
    let p_psig = 5.0 / 6.894_757e-3;
    assert_eq!(
        round_half_up(cpl(30.0, TempUnit::C, p_psig), 1e-6),
        1.005519
    );
    assert_eq!(
        round_half_up(cpl(85.0, TempUnit::F, 1500.0), 1e-6),
        1.011444
    );
}

#[test]
fn annex_e_ctpl_examples() {
    // 10 000 gal de 99+ % a 85 °F y 1500 psig: la norma da CTPL 0,996232 con CTL y CPL
    // redondeados; con la cadena sin redondear, el CTPL a 5 decimales es 0,99623.
    let r = ethanol(&input(
        EthanolGrade::Plus99,
        85.0,
        TempUnit::F,
        1500.0,
        PressureUnit::Psig,
        EthanolBase::F60,
    ))
    .unwrap();
    assert_eq!(r.ctpl, 0.99623);
    // Sin redondear da 0,996228: la norma multiplica CTL 0,98496 por CPL 1,011444.
    assert!((r.ctpl_raw - 0.996232).abs() < 5e-6, "{}", r.ctpl_raw);
    // 40,00 m³ a 30 °C y 10 MPa man. (base 15 °C): CTPL 0,99469.
    let r = ethanol(&input(
        EthanolGrade::Plus99,
        30.0,
        TempUnit::C,
        100.0,
        PressureUnit::Bar,
        EthanolBase::C15,
    ))
    .unwrap();
    assert_eq!(r.ctpl, 0.99469);
}

/// Volumen 0 da 0; una presión absurda (CPL ≤ 0) es error y no un volumen negativo.
#[test]
fn zero_volume_and_huge_pressure() {
    let mut i = input(
        EthanolGrade::Plus99,
        20.0,
        TempUnit::C,
        0.0,
        PressureUnit::Kpa,
        EthanolBase::C15,
    );
    i.volume = Some(0.0);
    assert_eq!(ethanol(&i).unwrap().volume_base, Some(0.0));
    i.p = 1.0e9;
    assert!(ethanol(&i).is_err());
}

/// Los demás ejemplos de §4.1, §4.2 y del Anexo E: volúmenes, y densidades en lb/gal y kg/m³. En
/// §4.2 el último imprime 793,005 kg/m³: es errata de 793,05 (780,09 / 0,98366).
#[test]
fn remaining_printed_examples() {
    use EthanolGrade::{From95To99, Plus99};
    let at = |g, usc: bool, p: f64| {
        if usc {
            input(
                g,
                85.0,
                TempUnit::F,
                p,
                PressureUnit::Psig,
                EthanolBase::F60,
            )
        } else {
            input(g, 30.0, TempUnit::C, p, PressureUnit::Bar, EthanolBase::C15)
        }
    };
    for (g, usc, gsv) in [
        (Plus99, false, 9838.0),
        (From95To99, true, 9849.0),
        (From95To99, false, 9837.0),
    ] {
        let mut i = at(g, usc, 0.0);
        i.volume = Some(10_000.0);
        let v = ethanol(&i).unwrap().volume_base.unwrap();
        assert_eq!(round_half_up(v, 1.0), gsv, "{g:?} {usc}");
    }
    // Densidad a la base y a 85 °F o 30 °C, en los dos sentidos.
    for (g, usc, base, hot, inc) in [
        (Plus99, true, 6.6322, 6.5325, 1e-4),
        (Plus99, false, 793.51, 780.63, 0.01),
        (From95To99, true, 6.6183, 6.5180, 1e-4),
        (From95To99, false, 793.05, 780.09, 0.01),
    ] {
        let mut i = at(g, usc, 0.0);
        i.density_base = Some(base);
        i.density_observed = Some(hot);
        let r = ethanol(&i).unwrap();
        assert_eq!(
            round_half_up(r.density_tp.unwrap(), inc),
            hot,
            "{g:?} {usc}"
        );
        assert_eq!(
            round_half_up(r.density_base.unwrap(), inc),
            base,
            "{g:?} {usc}"
        );
    }
    // Anexo E: 40,00 m³ a 30 °C y 10 MPa → 39,7876 m³ a 15 °C.
    let mut i = at(Plus99, false, 100.0);
    i.volume = Some(40.0);
    let v = ethanol(&i).unwrap().volume_base.unwrap();
    assert_eq!(round_half_up(v, 1e-4), 39.7876);
    // Densidad a la saturación por el CPL: 6,5173 lb/gal a 725 psig y 780,945 kg/m³ a 5 MPa.
    let lb = 6.5173 * cpl(86.0, TempUnit::F, 725.0);
    assert_eq!(round_half_up(lb, 1e-4), 6.5533);
    let kg = 780.945 * cpl(30.0, TempUnit::C, 5.0 / 6.894_757e-3);
    assert_eq!(round_half_up(kg, 1e-3), 785.255);
}

/// §1.2: sin presión vale cualquier temperatura; con presión, −40 a 60 °C y 0 a 2200 psi.
#[test]
fn annex_e_limits() {
    let out = |t: f64, p: f64| {
        let i = input(
            EthanolGrade::Plus99,
            t,
            TempUnit::C,
            p,
            PressureUnit::Psig,
            EthanolBase::C15,
        );
        ethanol(&i).unwrap().outside_annex_e
    };
    assert!(!out(80.0, 0.0));
    assert!(out(80.0, 100.0));
    assert!(!out(20.0, 2190.0) && !out(20.0, 2200.0));
    assert!(out(20.0, 2201.0));
}
