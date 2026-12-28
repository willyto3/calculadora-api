//! Ejemplos de API MPMS 14.5 (GPA 2172), Anexos B y C. Las tablas de propiedades de GPA 2145 no
//! se copian aquí: los ejemplos B.1 a B.9, con los catorce componentes, se comprobaron aparte.
//! Aquí la mezcla entra como un solo componente con las sumas que imprime la norma, que es lo
//! mismo para la compresibilidad, la densidad relativa y el poder calorífico.

use api_core::mpms14_5::*;
use api_core::norm::Cited;

fn near(x: f64, want: f64, tol: f64) {
    assert!((x - want).abs() <= tol, "{x} contra {want}");
}

/// Las sumas de B.1 a B.8 (base seca, 14,696 psia y 60 °F).
fn mixture() -> [Component; 1] {
    [Component {
        x: 1.0,
        hv: 1180.83,
        g: 0.69980,
        b: 0.01480,
        ratio: None,
    }]
}

/// B.1 y B.2: gas seco a 14,696 y 14,65 psia.
#[test]
fn dry_gas() {
    let a = gas(Units::Usc, &mixture(), 14.696, Water::Dry).unwrap();
    near(a.z, 0.9968, 5e-5);
    near(a.z_air, 0.9996, 5e-5);
    near(a.g, 0.7018, 5e-5);
    near(a.hv, 1184.6, 0.06);
    let b = gas(Units::Usc, &mixture(), 14.65, Water::Dry).unwrap();
    near(b.z, 0.99679, 5e-6);
    near(b.hv, 1180.9, 0.06);
    assert_eq!(a.total_liquid(), None);
    assert_eq!(a.cite().to_string(), "API MPMS 14.5 (2009, R2020) §7");
}

/// B.3 y B.4: saturado a la base.
#[test]
fn saturated_at_base() {
    let a = gas(Units::Usc, &mixture(), 14.696, Water::SaturatedAtBase).unwrap();
    near(a.water, 0.01744, 1e-5);
    near(a.z, 0.9964, 5e-5);
    near(a.g, 0.7007, 5e-5);
    near(a.hv, 1164.4, 0.06);
    let b = gas(Units::Usc, &mixture(), 14.65, Water::SaturatedAtBase).unwrap();
    near(b.water, 0.01750, 1e-5);
    near(b.hv, 1160.7, 0.06);
    // Tablas 1 y 2: 0,9825 a 14,65 psia y 0,9832 a 15 °C.
    near(1.0 - b.water, 0.9825, 5e-5);
    near(1.0 - 1.7058 / 101.325, 0.9832, 5e-5);
}

/// B.5 a B.8: agua a las condiciones de flujo, 76 °F y 28 psia, calculada o medida.
#[test]
fn saturated_at_flowing_conditions() {
    let w = Water::SaturatedAt { t: 76.0, p: 28.0 };
    let a = gas(Units::Usc, &mixture(), 14.696, w).unwrap();
    near(a.pounds.unwrap(), 768.3, 0.05);
    near(a.water, 0.01618, 5e-6);
    near(a.hv, 1165.9, 0.06);
    let b = gas(Units::Usc, &mixture(), 14.65, w).unwrap();
    near(b.water, 0.01623, 5e-6);
    near(b.hv, 1162.2, 0.06);
    let c = gas(Units::Usc, &mixture(), 14.696, Water::Pounds(768.0)).unwrap();
    near(c.water, 0.01618, 5e-6);
    near(c.hv, 1165.9, 0.06);
}

/// B.9: en SI, saturado a la base. Sumas secas de la tabla húmeda, sin el agua.
#[test]
fn si_units() {
    let k = 1.0 - 1.7058 / 101.325;
    let dry = [Component {
        x: 1.0,
        hv: 43.342 / k,
        g: (0.6985 - 0.01047) / k,
        b: (0.00597 - 0.00042) / k,
        ratio: None,
    }];
    let a = gas(Units::Si, &dry, 101.325, Water::SaturatedAtBase).unwrap();
    near(a.water, 0.01683, 1e-5);
    near(a.z, 0.9964, 5e-5);
    near(a.g, 0.7007, 5e-5);
    near(a.hv, 43.498, 2e-3);
}

/// B.10: C6+ repartido en 60/30/10 y en 47/36/17.
#[test]
fn hexanes_plus() {
    let split = |a: f64, b: f64| {
        let c = |x, hv, g, b, r| Component {
            x,
            hv,
            g,
            b,
            ratio: Some(r),
        };
        lump(&[
            c(a, 4755.9, 2.9754, 0.0776, 24.38),
            c(b, 5502.6, 3.4597, 0.0951, 21.73),
            c(1.0 - a - b, 6249.0, 3.944, 0.1128, 19.57),
        ])
        .unwrap()
    };
    let a = split(0.60, 0.30);
    near(a.hv, 5129.2, 0.05);
    near(a.g, 3.2176, 5.1e-5);
    near(a.b, 0.0864, 5e-5);
    near(a.ratio.unwrap(), 22.975, 5e-3);
    near(a.g * M_AIR, 93.1887, 1e-3);
    near(a.hv * a.ratio.unwrap(), 117_843.0, 20.0);
    let b = split(0.47, 0.36);
    near(b.hv, 5278.5, 0.05);
    near(b.g, 3.3144, 5.1e-5);
    near(b.b, 0.0899, 5e-5);
    near(b.ratio.unwrap(), 22.456, 5e-3);
}

/// Contenido de líquidos del etano y del agua en B.1, B.2 y B.3: por volumen de gas real.
#[test]
fn liquids() {
    // El etano de los ejemplos: 7,45 % mol y 37,488 ft³/gal.
    let mix = [
        Component {
            x: 0.0745,
            ratio: Some(37.488),
            ..mixture()[0]
        },
        Component {
            x: 0.9255,
            ..mixture()[0]
        },
    ];
    let at = |pb, w| gas(Units::Usc, &mix, pb, w).unwrap();
    near(at(14.696, Water::Dry).liquids[0].unwrap(), 1.994, 5e-4);
    near(at(14.65, Water::Dry).liquids[0].unwrap(), 1.987, 5e-4);
    let wet = at(14.696, Water::SaturatedAtBase);
    near(wet.liquids[0].unwrap(), 1.960, 5e-4);
    near(wet.liquid_water, 0.100, 5e-4);
    assert_eq!(wet.liquids[1], None);
    near(
        wet.total_liquid().unwrap(),
        wet.liquids[0].unwrap() + wet.liquid_water,
        1e-12,
    );
}

/// Anexo C: seco y saturado a 14,73 psia, y agua medida en lb por millón de ft³.
#[test]
fn moisture_conversions() {
    use Direction::*;
    let k = |w, pb, d| moisture_factor(Units::Usc, w, pb, d).unwrap();
    near(
        1015.0 * k(Water::SaturatedAtBase, 14.73, WetToDry),
        1033.0,
        0.05,
    );
    near(
        1033.0 * k(Water::SaturatedAtBase, 14.73, DryToWet),
        1015.0,
        0.05,
    );
    near(
        1050.0 * k(Water::Pounds(30.0), 14.73, DryToWet),
        1049.3,
        0.05,
    );
    near(
        1075.0 * k(Water::Pounds(35.0), 15.025, WetToDry),
        1075.8,
        0.05,
    );
}

#[test]
fn problems() {
    let m = mixture();
    let bad = |pb, w| gas(Units::Usc, &m, pb, w).unwrap_err();
    assert_eq!(bad(0.0, Water::Dry), Problem::Data);
    assert_eq!(bad(14.696, Water::Fraction(1.0)), Problem::Water);
    assert_eq!(bad(14.696, Water::Fraction(-0.1)), Problem::Data);
    let hot = Water::SaturatedAt { t: 400.0, p: 500.0 };
    assert_eq!(bad(14.696, hot), Problem::Temperature);
    assert_eq!(bad(5000.0, Water::Dry), Problem::Compressibility);
    assert_eq!(gas(Units::Usc, &[], 14.696, Water::Dry), Err(Problem::Data));
    assert_eq!(
        gas(Units::Si, &m, 101.325, Water::Pounds(10.0)),
        Err(Problem::Units)
    );
    assert_eq!(lump(&[]), Err(Problem::Data));
}
