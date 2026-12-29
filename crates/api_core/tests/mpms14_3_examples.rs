//! Ejemplos de API MPMS 14.3: 14.3.4 (2019) §5.3.7 y casos sueltos de §5.4, 14.3.3 (2013, R2021)
//! Anexo C y 14.3.1 (2012, R2017) §12.5. Los 72 casos de §5.4 se comprobaron aparte, todos
//! dentro de 16 ppm (la norma acepta 50); aquí quedan los que cambian de camino: presión aguas
//! abajo, líquido, tubo de menos de 2,8 in, orificio pequeño y unidades SI.

use api_core::mpms14_3::*;
use api_core::norm::Cited;

const PPM: f64 = 50e-6;

fn near(x: f64, want: f64, tol: f64) {
    assert!((x / want - 1.0).abs() <= tol, "{x} contra {want}");
}

/// Casos de §5.4: tubo de 8,071 in, 75 °F, 100 in H₂O y 1000 psia, salvo lo que se cambia.
fn usc(bore: f64) -> Meter {
    Meter {
        units: Units::Usc,
        bore,
        tube: 8.071,
        plate_material: Material::Ss316,
        tube_material: Material::CarbonSteel,
        dp: 100.0,
        pressure: Pressure::Upstream(1000.0),
        t: 75.0,
        viscosity: GAS_VISCOSITY,
        k: Some(GAS_K),
    }
}

const GAS_BASE: f64 = 0.0470108;

/// §5.3.7.1: gas a 86 °F, con la presión abajo (ejemplo 1) y arriba (ejemplo 2).
#[test]
fn worked_examples_usc() {
    let m = Meter {
        bore: 2.0,
        tube: 4.025,
        dp: 20.0,
        t: 86.0,
        pressure: Pressure::Downstream(199.3),
        ..usc(0.0)
    };
    let f = flow(&m, Density::Known(0.621170)).unwrap();
    near(f.p1, 200.022, 1e-5);
    near(f.bore, 2.00032, 1e-5);
    near(f.tube, 4.02545, 1e-5);
    near(f.beta, 0.496918, 1e-5);
    near(f.ev, 1.03196, 1e-5);
    near(f.x1, 3.60878e-3, 1e-5);
    near(f.y1, 0.998964, 1e-5);
    near(f.cd, 0.603763, 1e-5);
    near(f.mass, 3151.95, PPM);
    near(f.at_base(GAS_BASE), 67047.4, PPM);
    assert_eq!(f.iterations, 2);

    let m = Meter {
        pressure: Pressure::Upstream(200.0),
        ..m
    };
    let f = flow(&m, Density::Known(0.621101)).unwrap();
    near(f.mass, 3151.78, PPM);
    near(f.at_base(GAS_BASE), 67043.7, PPM);
    assert_eq!(f.cite().to_string(), "API MPMS 14.3.4 (2019) §5.2");
}

/// §5.3.7.2: los mismos en SI. La norma usa como presión absoluta la que da en bar.
#[test]
fn worked_examples_si() {
    let m = Meter {
        units: Units::Si,
        bore: 0.0508,
        tube: 0.10224,
        plate_material: Material::Ss316,
        tube_material: Material::CarbonSteel,
        dp: 4980.0,
        pressure: Pressure::Downstream(1.374e6),
        t: 30.0,
        viscosity: 1.0268e-5,
        k: Some(1.3),
    };
    let f = flow(&m, Density::Known(9.94929)).unwrap();
    near(f.p1, 1.37898e6, 1e-6);
    near(f.cd, 0.603762, 1e-5);
    near(f.mass, 0.397242, PPM);
    near(f.at_base(0.752756) * 3600.0, 1899.78, PPM);

    let m = Meter {
        pressure: Pressure::Upstream(1.379e6),
        ..m
    };
    let f = flow(&m, Density::Known(9.94944)).unwrap();
    near(f.mass, 0.397245, PPM);
    near(f.at_base(0.752756) * 3600.0, 1899.80, PPM);
}

/// Casos 1, 4, 5 y 8 de §5.4.2 (gas), y 22 de §5.4.3 (líquido).
#[test]
fn test_cases_usc() {
    let cases = [
        (usc(4.0), 3.50931, 66841.9, 1_421_842.0),
        (usc(0.875), 3.50931, 3069.8, 65300.7),
        (usc(6.0), 3.50931, 172_836.8, 3_676_534.0),
        (
            Meter {
                pressure: Pressure::Downstream(1000.0),
                ..usc(4.0)
            },
            3.52345,
            66976.6,
            1_424_707.0,
        ),
    ];
    for (m, rho, qm, qb) in cases {
        let f = flow(&m, Density::Known(rho)).unwrap();
        near(f.mass, qm, PPM);
        near(f.at_base(GAS_BASE), qb, PPM);
    }
    let liquid = Meter {
        viscosity: 0.106,
        k: None,
        ..usc(0.875)
    };
    let f = flow(&liquid, Density::Known(4.02316)).unwrap();
    assert_eq!(f.y1, 1.0);
    near(f.mass, 3296.7, PPM);
    near(f.at_base(4.01361), 821.368, PPM);
}

/// Casos 37 (gas) y 58 (líquido) de §5.4.4 y §5.4.5, en SI.
#[test]
fn test_cases_si() {
    let m = Meter {
        units: Units::Si,
        bore: 0.1016,
        tube: 0.205,
        plate_material: Material::Ss316,
        tube_material: Material::CarbonSteel,
        dp: 24884.4,
        pressure: Pressure::Upstream(6_894_760.0),
        t: 297.0 - 273.15,
        viscosity: 1.0268e-5,
        k: Some(1.3),
    };
    let f = flow(&m, Density::Known(56.2252)).unwrap();
    near(f.mass, 8.422809, PPM);
    near(f.at_base(0.752756), 11.189295, PPM);
    let liquid = Meter {
        bore: 0.0222,
        viscosity: 1.06e-4,
        k: None,
        ..m
    };
    let f = flow(&liquid, Density::Known(481.476)).unwrap();
    near(f.mass, 1.131393, PPM);
    near(f.at_base(480.9363) * 3600.0, 8.46893, PPM);
}

/// 14.3.3 Anexo C: gas de densidad relativa real 0,570, con la base del contrato distinta de la
/// de referencia.
#[test]
fn natural_gas_from_relative_density() {
    let m = Meter {
        plate_material: Material::Ss304,
        dp: 50.0,
        pressure: Pressure::Upstream(370.0),
        t: 65.0,
        // 0,0000069 lbm/(ft·s), en cP.
        viscosity: 0.0000069 * 1_488.163_944,
        ..usc(4.0)
    };
    let g = Gas {
        gr: 0.570,
        zs: 0.997971,
        zf: 0.951308,
    };
    let f = flow(&m, Density::RealGas(g)).unwrap();
    near(f.bore, 3.99988, 1e-5);
    near(f.beta, 0.495596, 1e-5);
    near(f.y1, 0.998600, 1e-5);
    near(f.cd, 0.602946, 1e-5);
    near(f.reynolds, 2_051_787.0, PPM);
    let qv = f.at_base(g.reference_density(Units::Usc));
    near(qv, 617_179.0, PPM);
    let qb = to_base(Units::Usc, qv, 14.65, 50.0, 0.997839, g.zs);
    near(qb, 608_528.0, PPM);
    // La densidad del Anexo F: 0,0765289·Gr a las condiciones de referencia (Ec. 66).
    near(g.reference_density(Units::Usc), 0.0765289 * 0.570, 1e-5);
    // La misma medición escrita en SI da el mismo volumen.
    let si = Meter {
        units: Units::Si,
        bore: 4.0 * 0.0254,
        tube: 8.071 * 0.0254,
        plate_material: Material::Ss304,
        tube_material: Material::CarbonSteel,
        dp: 50.0 / 27.7072 * PA_PER_PSI,
        pressure: Pressure::Upstream(370.0 * PA_PER_PSI),
        t: (65.0 - 32.0) / 1.8,
        viscosity: m.viscosity / 1000.0,
        k: m.k,
    };
    let s = flow(&si, Density::RealGas(g)).unwrap();
    near(
        s.at_base(g.reference_density(Units::Si)) * 3600.0 / 0.028_316_846_592,
        qv,
        PPM,
    );
}

/// 14.3.1 §12.5.1, Tabla 6: propileno líquido, β 0,5. La norma redondea a 0,45 el ± del
/// coeficiente de descarga y así imprime 0,5728 antes de reportar ±0,57 %.
#[test]
fn liquid_uncertainty() {
    let u = uncertainty(
        0.5,
        Some(603_400.0),
        None,
        &Uncertainties {
            bore: 0.05,
            tube: 0.25,
            dp: 0.50,
            density: DensityUncertainty::Direct(0.45),
        },
    )
    .unwrap();
    assert_eq!(format!("{:.2}", u.cd.u), "0.45");
    assert_eq!(format!("{:.4}", u.bore.square()), "0.0114");
    assert_eq!(format!("{:.4}", u.tube.square()), "0.0011");
    assert_eq!(format!("{:.4}", u.dp.square()), "0.0625");
    assert_eq!(format!("{:.4}", u.density[0].square()), "0.0506");
    assert!(u.y.is_none());
    assert_eq!(format!("{:.2}", u.total), "0.57");
}

/// 14.3.1 §12.5.2, Tabla 7: gas natural, β 0,5, 250 psia y 50 in H₂O.
#[test]
fn gas_uncertainty() {
    let u = uncertainty(
        0.5,
        None,
        Some(50.0 / 27.7072 / 250.0),
        &Uncertainties {
            bore: 0.05,
            tube: 0.25,
            dp: 0.50,
            density: DensityUncertainty::Gas {
                pressure: 0.50,
                z: 0.1,
                temperature: 0.25,
                relative_density: 0.60,
            },
        },
    )
    .unwrap();
    assert_eq!(format!("{:.2}", u.cd.u), "0.44");
    assert_eq!(format!("{:.4}", u.cd.square()), "0.1936");
    assert_eq!(format!("{:.2}", u.y.unwrap().u), "0.02");
    let squares: Vec<_> = u
        .density
        .iter()
        .map(|t| format!("{:.4}", t.square()))
        .collect();
    assert_eq!(squares, ["0.0625", "0.0025", "0.0156", "0.0900"]);
    assert_eq!(format!("{:.4}", u.total), "0.6630");
    // Ec. 37, orificio pequeño, y Ec. 38, Reynolds bajo.
    near(cd_uncertainty(0.1, None), 0.5945, 1e-9);
    near(
        cd_uncertainty(0.5, Some(4000.0)) / cd_uncertainty(0.5, None),
        1.7895,
        1e-9,
    );
}

/// El coeficiente con la ecuación directa de 14.3.3 (Ec. 14 a 24) al Reynolds que sale: es otra
/// forma de escribirla y vale para el tubo de menos de 2,8 in, que no está en los ejemplos.
#[test]
fn discharge_coefficient_by_the_direct_equation() {
    let direct = |beta: f64, tube: f64, re: f64| {
        let l = 1.0 / tube;
        let b = beta.powi(4) / (1.0 - beta.powi(4));
        let m1 = f64::max(2.8 - tube, 0.0);
        let m2 = 2.0 * l / (1.0 - beta);
        let a = (19_000.0 * beta / re).powf(0.8);
        let c = (1e6 / re).powf(0.35);
        let up =
            (0.0433 + 0.0712 * (-8.5 * l).exp() - 0.1145 * (-6.0 * l).exp()) * (1.0 - 0.23 * a) * b;
        let down = -0.0116 * (m2 - 0.52 * m2.powf(1.3)) * beta.powf(1.1) * (1.0 - 0.14 * a);
        0.5961 + 0.0291 * beta.powi(2) - 0.2290 * beta.powi(8)
            + 0.003 * (1.0 - beta) * m1
            + up
            + down
            + 0.000511 * (1e6 * beta / re).powf(0.7)
            + (0.0210 + 0.0049 * a) * beta.powi(4) * c
    };
    for (bore, tube, dp) in [
        (1.0, 2.067, 100.0),
        (0.5, 2.067, 2.0),
        (1.5, 2.067, 50.0),
        (6.0, 8.071, 100.0),
        (4.0, 40.0, 1.0),
    ] {
        let m = Meter {
            tube,
            dp,
            ..usc(bore)
        };
        let f = flow(&m, Density::Known(0.2)).unwrap();
        near(f.cd, direct(f.beta, f.tube, f.reynolds), 1e-7);
    }
}

#[test]
fn problems() {
    let bad = |m: Meter| flow(&m, Density::Known(3.5)).unwrap_err();
    assert_eq!(bad(usc(9.0)), Problem::Bore);
    assert_eq!(bad(usc(0.0)), Problem::Data);
    assert_eq!(
        bad(Meter {
            pressure: Pressure::Upstream(14.0),
            ..usc(4.0)
        }),
        Problem::Expansion
    );
    assert_eq!(
        flow(&usc(4.0), Density::Known(0.0)).unwrap_err(),
        Problem::Data
    );
    let u = Uncertainties {
        bore: 0.05,
        tube: 0.25,
        dp: -0.5,
        density: DensityUncertainty::Direct(0.3),
    };
    assert_eq!(uncertainty(0.5, None, None, &u).unwrap_err(), Problem::Data);
}
