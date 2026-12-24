//! Ejemplos de API MPMS 12.2 (2021): tiquete D.1, escenarios discretos de la Tabla B.1 y
//! repetibilidad de las Tablas F.1 y F.2. Solo valores sueltos de cada ejemplo.

use api_core::Group;
use api_core::PressureUnit;
use api_core::calculator::BaseKind;
use api_core::d1298::Base;
use api_core::mpms11_5::round_half_up;
use api_core::mpms12_2::*;

fn d1() -> TicketInput {
    TicketInput {
        base: Base::C15,
        iv: 15_892.594,
        mf: 0.9989,
        density: TicketDensity::Observed {
            value: 844.15,
            t: 22.05,
            p: 0.0,
        },
        // D.1 se titula «crudo», pero sus números salen con las tablas de productos y sin la
        // corrección del vidrio (nota de la ficha).
        group: Group::Product,
        t: 22.125,
        p: 1034.21,
        p_unit: PressureUnit::Kpa,
        sw_percent: 0.2,
    }
}

#[test]
fn example_d1_ticket() {
    let r = ticket(&d1()).unwrap();
    assert_eq!(round_half_up(r.rho_base, 0.001), 849.139);
    assert_eq!(r.price_density, 849.1);
    assert_eq!(r.ctl, 0.994062);
    assert_eq!(r.cpl, 1.000783);
    assert_eq!(r.csw, 0.99800);
    assert_eq!(r.gsv, 15_793.202);
    assert_eq!(r.nsv, 15_761.616);
    assert_eq!(r.swv, 31.586);
    // Con la densidad base ya calculada da lo mismo.
    let mut b = d1();
    b.density = TicketDensity::Base {
        kind: BaseKind::D15,
        value: r.rho_base,
    };
    assert_eq!(ticket(&b).unwrap().gsv, 15_793.202);
}

#[test]
fn table_b1_discrete_gsv() {
    // GSV discreto = IV × CTL × CPL, a 0,01 bbl (MF = 1).
    for (iv, ctl, cpl, gsv) in [
        (257_831.32, 0.989288, 1.000333, 255_154.37),
        (263_134.88, 0.986619, 1.000339, 259_701.88),
        (240_285.75, 0.986066, 1.000456, 237_045.65),
        (257_244.80, 0.978511, 1.000336, 251_801.44),
    ] {
        assert_eq!(round_half_up(iv * ctl * cpl, 0.01), gsv);
    }
}

#[test]
fn ticket_rejects_bad_data() {
    let mut t = d1();
    t.sw_percent = 100.0;
    assert!(ticket(&t).is_err());
    t = d1();
    t.mf = 0.0;
    assert!(ticket(&t).is_err());
    t = d1();
    t.iv = -1.0;
    assert!(ticket(&t).is_err());
}

#[test]
fn barrels_at_60f() {
    // Base 60 °F en barriles: GSV a 0,01 bbl y densidad de precio a 0,1 °API.
    let r = ticket(&TicketInput {
        base: Base::F60,
        iv: 10_000.0,
        mf: 1.0012,
        density: TicketDensity::Base {
            kind: BaseKind::Api60,
            value: 32.0,
        },
        group: Group::Crude,
        t: 85.0,
        p: 150.0,
        p_unit: PressureUnit::Psig,
        sw_percent: 0.15,
    })
    .unwrap();
    assert_eq!(r.price_density, 32.0);
    assert_eq!(
        r.gsv,
        round_half_up(10_000.0 * 1.0012 * r.ctl * r.cpl, 0.01)
    );
    assert_eq!(r.nsv, round_half_up(r.gsv * 0.99850, 0.01));
}

#[test]
fn tables_f1_f2_repeatability() {
    let f1 = repeatability(&[12_234.0, 12_232.0, 12_237.0, 12_237.0, 12_233.0]).unwrap();
    assert_eq!(round_half_up(f1.range_percent, 0.001), 0.041);
    let imf = [0.99321, 0.99330, 0.99337, 0.99343, 0.99319];
    let f2 = repeatability(&imf).unwrap();
    assert_eq!(round_half_up(f2.range_percent, 0.001), 0.024);
    assert_eq!(meter_factor_from_imf(&imf).unwrap(), 0.9933);
    assert!(repeatability(&[1.0]).is_err());
}

#[test]
fn results_carry_their_norm_and_section() {
    use api_core::norm::Cited;
    let r = ticket(&d1()).unwrap();
    assert_eq!(
        r.cite().to_string(),
        "API MPMS 12.2 (2021) §10, Ec. 13 y 17"
    );
    let f2 = repeatability(&[0.99321, 0.99343]).unwrap();
    assert_eq!(f2.cite().section, "§12.3");
    // Un límite de MPMS 11.1 sale con su sección.
    let mut hot = d1();
    hot.t = 200.0;
    let e = ticket(&hot).unwrap_err();
    assert_eq!(
        e.cite().unwrap().to_string(),
        "API MPMS 11.1-2004 §11.1.6.1 paso 1"
    );
}
