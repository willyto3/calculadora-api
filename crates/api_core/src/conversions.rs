//! Conversiones de unidades de API MPMS 11.1-2004 §11.1.5.1 y paso de temperatura
//! ITS-90 → IPTS-68 (§11.1.5.3).
//!
//! Solo cambian la unidad: no llevan una densidad de una temperatura a otra. Las densidades
//! son en vacío y a 60 °F (agua a 60 °F: 999,016 kg/m³). Usan las funciones de
//! [`crate::mpms11_1`], sin repetir sus factores.

use crate::calculator::TempUnit;
use crate::d1298::ReadingUnit;
use crate::mpms11_1::{
    self as m, OutOfRange, PressureUnit, RangeError, Result, alpha_per_c_to_per_f,
    alpha_per_f_to_per_c, c_to_f, f_to_c, its90_to_ipts68_f,
};

/// Una temperatura ITS-90 en las dos unidades y su equivalente IPTS-68 (§11.1.5.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature {
    pub c: f64,
    pub f: f64,
    pub ipts68_f: f64,
    pub ipts68_c: f64,
    /// IPTS-68 − ITS-90, en °F.
    pub shift_f: f64,
    /// Dentro de −50 a 150 °C (§11.1.2.3).
    pub in_limits: bool,
}

pub fn temperature(value: f64, unit: TempUnit) -> Result<Temperature> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let f = unit.to_f(value);
    let ipts68_f = its90_to_ipts68_f(f);
    Ok(Temperature {
        c: f_to_c(f),
        f,
        ipts68_f,
        ipts68_c: f_to_c(ipts68_f),
        shift_f: ipts68_f - f,
        in_limits: (-58.0..=302.0).contains(&f),
    })
}

/// Una presión manométrica en las tres unidades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pressure {
    pub psig: f64,
    pub kpa: f64,
    pub bar: f64,
    /// Dentro de 0 a 1500 psig (§11.1.2.3).
    pub in_limits: bool,
}

pub fn pressure(value: f64, unit: PressureUnit) -> Result<Pressure> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let psig = unit.to_psig(value);
    Ok(Pressure {
        psig,
        kpa: PressureUnit::Kpa.from_psig(psig),
        bar: PressureUnit::Bar.from_psig(psig),
        in_limits: (0.0..=1500.0).contains(&psig),
    })
}

/// Una densidad a 60 °F, en vacío, en las tres escalas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density60 {
    pub kgm3: f64,
    pub dr: f64,
    pub api: f64,
    /// Dentro de 610,6 a 1163,5 kg/m³ a 60 °F, el rango más amplio de §11.1.2.3 (crudo y
    /// productos; lubricantes desde 800,9).
    pub in_limits: bool,
}

pub fn density60(value: f64, unit: ReadingUnit) -> Result<Density60> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let kgm3 = match unit {
        ReadingUnit::Api if value <= -131.5 => {
            return Err(OutOfRange(RangeError::InvalidReading));
        }
        ReadingUnit::Api => m::api_to_kgm3(value),
        ReadingUnit::RelativeDensity => m::dr_to_kgm3(value),
        ReadingUnit::KgM3 => value,
    };
    if kgm3 <= 0.0 {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    Ok(Density60 {
        kgm3,
        dr: m::kgm3_to_dr(kgm3),
        api: m::kgm3_to_api(kgm3),
        in_limits: (610.6..=1163.5).contains(&kgm3),
    })
}

/// El coeficiente de expansión térmica a 60 °F en 1/°F y en 1/°C.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alpha60 {
    pub per_f: f64,
    pub per_c: f64,
    /// Dentro de 230×10⁻⁶ a 930×10⁻⁶ 1/°F (§11.1.2.3).
    pub in_limits: bool,
}

/// `per_c`: el valor viene en 1/°C (si no, en 1/°F).
pub fn alpha60(value: f64, per_c: bool) -> Result<Alpha60> {
    if !value.is_finite() {
        return Err(OutOfRange(RangeError::MissingValue));
    }
    let per_f = if per_c {
        alpha_per_c_to_per_f(value)
    } else {
        value
    };
    Ok(Alpha60 {
        per_f,
        per_c: alpha_per_f_to_per_c(per_f),
        in_limits: (230e-6..=930e-6).contains(&per_f),
    })
}

/// Celsius de un valor en °F; útil para mostrar.
pub fn to_c(f: f64) -> f64 {
    f_to_c(f)
}

/// Fahrenheit de un valor en °C; útil para mostrar.
pub fn to_f(c: f64) -> f64 {
    c_to_f(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(what: &str, a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() <= tol, "{what}: {a} ≠ {b}");
    }

    /// §11.1.5.2, tabla de datos: °C → °F y su t* en IPTS-68 (4 decimales en la norma).
    #[test]
    fn temperatures_of_11_1_5_2() {
        let rows = [
            (14.9, 58.82, 58.8266),
            (15.9, 60.62, 60.6270),
            (20.2, 68.36, 68.3690),
            (25.0, 77.00, 77.0113),
            (29.6, 85.28, 85.2934),
            (32.9, 91.22, 91.2350),
            (35.4, 95.72, 95.7362),
            (40.2, 104.36, 104.3785),
            (42.0, 107.60, 107.6194),
            (44.9, 112.82, 112.8408),
        ];
        for (c, f, f68) in rows {
            let t = temperature(c, TempUnit::C).unwrap();
            close(&format!("{c} °C en °F"), t.f, f, 1e-9);
            close(&format!("{c} °C en IPTS-68"), t.ipts68_f, f68, 5e-5);
            assert!(t.in_limits);
        }
    }

    /// 60 °F en ITS-90 es 60,0068749 °F en IPTS-68 (la base de §11.1.6.1 paso 5).
    #[test]
    fn sixty_f_to_ipts68() {
        let t = temperature(60.0, TempUnit::F).unwrap();
        // La norma da 60,0068749 °F a 7 decimales.
        close("60 °F", t.ipts68_f, m::T60_68, 5e-8);
        close("diferencia", t.shift_f, 0.0068749, 5e-8);
    }

    #[test]
    fn round_trips() {
        for c in [-50.0, -12.3, 0.0, 15.0, 87.32, 150.0] {
            let t = temperature(c, TempUnit::C).unwrap();
            close(
                "°C ida y vuelta",
                temperature(t.f, TempUnit::F).unwrap().c,
                c,
                1e-12,
            );
        }
        for psig in [0.0, 14.7, 356.792849987316, 1500.0] {
            let p = pressure(psig, PressureUnit::Psig).unwrap();
            close(
                "kPa",
                pressure(p.kpa, PressureUnit::Kpa).unwrap().psig,
                psig,
                1e-9,
            );
            close(
                "bar",
                pressure(p.bar, PressureUnit::Bar).unwrap().psig,
                psig,
                1e-9,
            );
        }
        for api in [-10.0, 0.0, 17.785, 32.0, 100.0] {
            let d = density60(api, ReadingUnit::Api).unwrap();
            close(
                "°API",
                density60(d.kgm3, ReadingUnit::KgM3).unwrap().api,
                api,
                1e-9,
            );
            close(
                "DR",
                density60(d.dr, ReadingUnit::RelativeDensity).unwrap().api,
                api,
                1e-9,
            );
        }
        let a = alpha60(500e-6, false).unwrap();
        close("α60", alpha60(a.per_c, true).unwrap().per_f, 500e-6, 1e-18);
    }

    /// Límites equivalentes de §11.1.2.3 en otras unidades.
    #[test]
    fn limits_of_11_1_2_3() {
        // 0 a 1500 psig = 0 a 1,034×10⁴ kPa = 0 a 103,4 bar.
        let p = pressure(1500.0, PressureUnit::Psig).unwrap();
        close("1500 psig en kPa", p.kpa, 10342.1, 0.1);
        close("1500 psig en bar", p.bar, 103.42, 0.01);
        assert!(p.in_limits && !pressure(1501.0, PressureUnit::Psig).unwrap().in_limits);
        // −58 a 302 °F = −50 a 150 °C.
        assert!(temperature(-50.0, TempUnit::C).unwrap().in_limits);
        assert!(!temperature(150.1, TempUnit::C).unwrap().in_limits);
        // 610,6 a 1163,5 kg/m³ = 100,0 a −10,0 °API aproximadamente.
        let lo = density60(610.6, ReadingUnit::KgM3).unwrap();
        let hi = density60(1163.5, ReadingUnit::KgM3).unwrap();
        close("610,6 kg/m³ en °API", lo.api, 100.0, 0.05);
        close("1163,5 kg/m³ en °API", hi.api, -10.0, 0.05);
        close("1163,5 kg/m³ en DR", hi.dr, 1.16464, 5e-5);
        assert!(
            lo.in_limits && hi.in_limits && !density60(600.0, ReadingUnit::KgM3).unwrap().in_limits
        );
        // α60: 230×10⁻⁶ a 930×10⁻⁶ 1/°F = 414×10⁻⁶ a 1674×10⁻⁶ 1/°C.
        close(
            "230e-6 1/°F en 1/°C",
            alpha60(230e-6, false).unwrap().per_c,
            414e-6,
            1e-12,
        );
        close(
            "930e-6 1/°F en 1/°C",
            alpha60(930e-6, false).unwrap().per_c,
            1674e-6,
            1e-12,
        );
    }

    #[test]
    fn invalid_inputs() {
        assert!(temperature(f64::NAN, TempUnit::C).is_err());
        assert!(density60(-131.5, ReadingUnit::Api).is_err());
        assert!(density60(0.0, ReadingUnit::KgM3).is_err());
    }
}
