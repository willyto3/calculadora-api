//! Ejemplos de API MPMS 12.1.1 (2019): Anexo A (A.3), Anexo B (casos 1 y 2, puntos de las
//! tablas B.1 y B.2) y Anexo C (C.1 y C.2), y el buque de A.4. Solo valores sueltos de cada
//! ejemplo.

use api_core::Group;
use api_core::calculator::BaseKind;
use api_core::mpms12_1_1::*;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn a3(in_air: bool) -> TankInput {
    TankInput {
        vessel: false,
        trim: 0.0,
        base: TankBase::F60,
        tov: 435_218.32,
        free_water: 154.37,
        density: 33.7,
        density_kind: BaseKind::Api60,
        group: Group::Crude,
        liquid_t: 88.3,
        shell: Some(Shell {
            ambient: Some(71.0),
            reference: 60.0,
            material: Material::CarbonSteel,
        }),
        roof: Roof::Adjustment(37.89),
        sw_percent: 0.12,
        in_air,
        tons: Tons::Long,
    }
}

#[test]
fn example_a3_land_tank() {
    let r = tank(&a3(true)).unwrap();
    assert_eq!(r.shell_t, Some(86.0));
    assert_eq!(r.ctsh, 1.00032);
    assert!(close(r.after_ctsh, 435_203.170_464, 1e-6));
    assert!(close(r.gov, 435_241.060_464, 1e-6));
    assert_eq!(r.ctpl, 0.98676);
    assert!(close(r.gsv, 429_478.468_823, 1e-5));
    assert_eq!(report_volume(TankBase::F60, r.gsv), 429_478.47);
    assert_eq!(r.csw, 0.99880);
    assert!(close(r.nsv, 428_963.094_66, 1e-4));
    assert_eq!(report_volume(TankBase::F60, r.nsv), 428_963.09);
    assert_eq!(r.mass_factor, 0.13373);
    assert!(close(r.net_mass, 57_365.234_648_8, 1e-6));
    assert_eq!(report_tons(r.net_mass), 57_365.235);
    assert_eq!(report_volume(TankBase::F60, r.tcv), 429_632.84);

    let v = tank(&a3(false)).unwrap();
    assert_eq!(v.mass_factor, 0.13390);
    assert!(close(v.net_mass, 57_438.158_374_9, 1e-6));
    assert_eq!(report_tons(v.net_mass), 57_438.158);
}

#[test]
fn annex_b_shell_cases() {
    // Caso 1: TShREF 60 °F, 155 °F de producto y 70 °F de ambiente: TSh 144 °F, CTSh 1.00104.
    let tsh = shell_temperature(155.0, 70.0);
    assert_eq!(api_core::mpms11_5::round_half_up(tsh, 1.0), 144.0);
    let a = Material::CarbonSteel.alpha(TankBase::F60);
    let c1 = api_core::mpms11_5::round_half_up(ctsh(144.0, 60.0, a), 1e-5);
    assert_eq!(c1, 1.00104);
    // Caso 2: tabla a 185 °F: CTSh 0.99949.
    let c2 = api_core::mpms11_5::round_half_up(ctsh(144.0, 185.0, a), 1e-5);
    assert_eq!(c2, 0.99949);
    // Tabla B.1 (acero dulce, 60 °F): algunos puntos.
    for (t, f) in [
        (0.0, 0.99926),
        (45.0, 0.99981),
        (86.0, 1.00032),
        (269.0, 1.00259),
    ] {
        assert_eq!(
            api_core::mpms11_5::round_half_up(ctsh(t, 60.0, a), 1e-5),
            f,
            "{t} °F"
        );
    }
    // Tabla B.2 (15 °C), hecha con α = 0,00001116/°C.
    for (t, f) in [
        (-50.0, 0.99855),
        (40.0, 1.00056),
        (60.0, 1.00100),
        (219.0, 1.00456),
    ] {
        let x = ctsh(t, 15.0, Material::Custom(0.000_011_16).alpha(TankBase::C15));
        assert_eq!(api_core::mpms11_5::round_half_up(x, 1e-5), f, "{t} °C");
    }
}

#[test]
fn annex_c2_roof_correction() {
    // 40,3 °API, 84 °F, CTPL 0,98786, techo de 1 215 000 lb y 6,858 lb/gal en aire. El
    // ejemplo imprime FRC = 179 335,26 gal = −4269,89 bbl, pero con sus propios datos
    // 1 215 000 / (6,858 × 0,98786) = 179 342,57 gal = −4270,06 bbl: se prueba la cuenta
    // correcta (errata del ejemplo, como la del GOV de A.4).
    let input = TankInput {
        vessel: false,
        trim: 0.0,
        base: TankBase::F60,
        tov: 242_362.15,
        free_water: 0.0,
        density: 40.3,
        density_kind: BaseKind::Api60,
        group: Group::Crude,
        liquid_t: 84.0,
        shell: None,
        roof: Roof::Weight(1_215_000.0),
        sw_percent: 0.0,
        in_air: true,
        tons: Tons::Long,
    };
    let r = tank(&input).unwrap();
    assert_eq!(r.ctpl, 0.98786);
    assert_eq!(r.roof_density, Some(6.858));
    assert!(close(-r.roof * 42.0, 1_215_000.0 / (6.858 * 0.98786), 1e-6));
    assert_eq!(report_volume(TankBase::F60, r.roof), -4270.06);
    assert_eq!(report_volume(TankBase::F60, r.gov), 238_092.09);
}

#[test]
fn rounding_halves_go_up() {
    // §6.2: 5 o más sube. TSh exactamente en la mitad: (7·86 + 90)/8 = 86,5 → 87.
    let mut i = a3(true);
    i.liquid_t = 86.0;
    i.shell = Some(Shell {
        ambient: Some(90.0),
        reference: 60.0,
        material: Material::CarbonSteel,
    });
    assert_eq!(tank(&i).unwrap().shell_t, Some(87.0));
    // S&W 0,0025 % → 0,003 % (con mitad al par serían 0,002 %): CSW 0,99997.
    let mut i = a3(true);
    i.sw_percent = 0.0025;
    assert_eq!(tank(&i).unwrap().csw, 0.99997);
}

#[test]
fn metric_bases_and_errors() {
    let mut i = a3(false);
    i.base = TankBase::C15;
    i.density = 856.0;
    i.density_kind = BaseKind::D15;
    i.liquid_t = 31.3;
    i.shell = Some(Shell {
        ambient: None,
        reference: 15.0,
        material: Material::CarbonSteel,
    });
    i.roof = Roof::None;
    i.tons = Tons::Metric;
    let r15 = tank(&i).unwrap();
    // Aislado: TSh = TL, al grado.
    assert_eq!(r15.shell_t, Some(31.0));
    assert_eq!(r15.mass_factor, 0.856);
    // A 20 °C, la misma masa con el volumen llevado a 15 °C.
    let mut j = i;
    j.base = TankBase::C20;
    j.density = r15.densities.kgm3_15;
    j.density_kind = BaseKind::D15;
    j.shell = None;
    let r20 = tank(&j).unwrap();
    let d20 = r20.kgm3_20.unwrap();
    assert!(d20 < 856.0 && d20 > 850.0);
    assert!(close(
        r20.mass_factor,
        api_core::mpms11_5::round_half_up(d20 / 1000.0, 1e-5),
        1e-12
    ));
    // Errores: agua libre mayor que el TOV, S&W de 100 % y vacíos.
    let mut e = a3(true);
    e.free_water = e.tov + 1.0;
    assert!(tank(&e).is_err());
    e = a3(true);
    e.sw_percent = 100.0;
    assert!(tank(&e).is_err());
    e = a3(true);
    e.tov = f64::NAN;
    assert!(tank(&e).is_err());
}

#[test]
fn same_as_python_script() {
    // tank_12_1.py (Biblioteca de normas, Drive) con los mismos datos: tres tanques más.
    let base = a3(true);
    let cases = [
        // (TOV, FW, °API, grupo, TL, Ta, FRA, S&W) → (CTSh, CTPL, GSV, NSV, NSW LT)
        (
            120_000.0,
            300.0,
            25.4,
            Group::Crude,
            104.6,
            Some(55.0),
            -12.5,
            0.35,
            (1.00047, 0.98115, 117_486.59, 117_075.39, 16_485.385),
        ),
        (
            8_500.5,
            0.0,
            45.2,
            Group::Product,
            41.3,
            Some(20.0),
            0.0,
            0.0,
            (0.99974, 1.00962, 8_580.04, 8_580.04, 1_072.591),
        ),
        (
            250_000.0,
            1_200.0,
            31.0,
            Group::Crude,
            77.7,
            None,
            0.0,
            1.234,
            (1.00022, 0.99200, 246_863.90, 243_817.60, 33_147.002),
        ),
    ];
    for (tov, fw, api, group, tl, ta, fra, sw, (ctsh, ctpl, gsv, nsv, nsw)) in cases {
        let r = tank(&TankInput {
            vessel: false,
            trim: 0.0,
            tov,
            free_water: fw,
            density: api,
            group,
            liquid_t: tl,
            shell: Some(Shell {
                ambient: ta,
                reference: 60.0,
                material: Material::CarbonSteel,
            }),
            roof: Roof::Adjustment(fra),
            sw_percent: sw,
            ..base
        })
        .unwrap();
        assert_eq!((r.ctsh, r.ctpl), (ctsh, ctpl), "{tov}");
        assert_eq!(report_volume(TankBase::F60, r.gsv), gsv, "{tov}");
        assert_eq!(report_volume(TankBase::F60, r.nsv), nsv, "{tov}");
        assert_eq!(report_tons(r.net_mass), nsw, "{tov}");
    }
}

#[test]
fn annex_c1_roof_adjustment_from_reference_api() {
    // 40,3 °API a 60 °F y 84,0 °F en el tanque: 42,4 °API observada. La tabla descontó el
    // techo con 35,0 °API y resta 24,59 bbl por cada °API por encima: 7,4 × (−24,59) =
    // −181,97 bbl.
    let mut input = a3(true);
    input.density = 40.3;
    input.liquid_t = 84.0;
    input.roof = Roof::Reference {
        api_ref: 35.0,
        bbl_per_api: 24.59,
    };
    let r = tank(&input).unwrap();
    assert_eq!(r.roof_api_obs, Some(42.4));
    assert!(close(r.roof, -181.966, 1e-9), "FRA {}", r.roof);
    assert_eq!(report_volume(TankBase::F60, r.roof), -181.97);
    // Por debajo de la referencia se suma; solo con base 60 °F.
    input.density = 30.0;
    let below = tank(&input).unwrap();
    assert!(below.roof > 0.0);
    input.base = TankBase::C15;
    input.density_kind = BaseKind::D15;
    input.density = 865.0;
    assert!(tank(&input).is_err());
}

fn a4(in_air: bool) -> TankInput {
    TankInput {
        vessel: true,
        trim: -135.72,
        base: TankBase::F60,
        tov: 35_118.65,
        free_water: 42.80,
        density: 27.1,
        density_kind: BaseKind::Api60,
        group: Group::Crude,
        liquid_t: 91.1,
        shell: None,
        roof: Roof::None,
        sw_percent: 0.17,
        in_air,
        tons: Tons::Long,
    }
}

#[test]
fn example_a4_vessel() {
    // Ejemplo A.4 (buque, sin CTSh): TOV de la tabla 35 118,65 bbl, trimado −135,72 bbl,
    // agua libre 42,80 bbl, 27,1 °API a 91,1 °F, 0,17 % de S&W.
    let r = tank(&a4(true)).unwrap();
    assert!(close(r.tov_trimmed, 34_982.93, 1e-9));
    assert!(close(r.gov, 34_940.13, 1e-9));
    assert_eq!(r.ctsh, 1.0);
    assert_eq!(r.ctpl, 0.98659);
    assert_eq!(r.csw, 0.99830);
    assert_eq!(r.mass_factor, 0.13930);
    // Errata del ejemplo: imprime GOV 34 940,13 pero su GSV (34 471,48) sale de 34 940,03.
    // Con el GOV que imprime, GSV = 34 940,13 × 0,98659 = 34 471,58.
    assert_eq!(report_volume(TankBase::F60, r.gsv), 34_471.58);
    assert!(close(r.nsv, r.gsv * 0.99830, 1e-9));
    assert!(close(r.net_mass, r.nsv * 0.13930, 1e-9));
    // En vacío, 0,13947 LT/bbl.
    assert_eq!(tank(&a4(false)).unwrap().mass_factor, 0.13947);
    // En buques no hay CTSh ni techo, y en tierra no hay trimado.
    let mut bad = a4(true);
    bad.roof = Roof::Adjustment(1.0);
    assert!(tank(&bad).is_err());
    let mut shore = a3(true);
    shore.trim = 1.0;
    assert!(tank(&shore).is_err());
}

/// A.5 a A.7, hasta el GOV (el resto usa ASTM D1555 o la Tabla 54C). Volúmenes en litros, a 15 °C;
/// la densidad no entra en esta parte.
#[test]
fn examples_a5_to_a7_shell_and_roof() {
    let gov = |free_water: f64, liquid_t: f64, ambient: f64| {
        let r = tank(&TankInput {
            base: TankBase::C15,
            tov: 1_289_561.0,
            free_water,
            density: 865.0,
            density_kind: BaseKind::D15,
            group: Group::Product,
            liquid_t,
            shell: Some(Shell {
                ambient: Some(ambient),
                reference: 15.0,
                material: Material::CarbonSteel,
            }),
            roof: Roof::Adjustment(-3789.0),
            ..a3(true)
        })
        .unwrap();
        (r.shell_t, r.ctsh, r.gov)
    };
    let (t, ctsh, g) = gov(5437.0, 22.3, 18.0);
    assert_eq!((t, ctsh), (Some(22.0), 1.00016));
    assert!(close(g, 1_280_540.459_84, 1e-5));
    // A.6 y A.7 tienen los mismos datos del tanque.
    let (t, ctsh, g) = gov(0.0, 22.5, 12.0);
    assert_eq!((t, ctsh), (Some(21.0), 1.00013));
    assert!(close(g, 1_285_939.642_93, 1e-5));
}
