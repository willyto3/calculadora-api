//! Ejemplos de API MPMS 12.2 (2021): tiquetes D.1 a D.4, escenarios discretos de la Tabla B.1,
//! pruebas de medidor E.1 a E.4 (la E.3 en parte) y repetibilidad de las Tablas F.1 y F.2. Solo valores sueltos de cada ejemplo.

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
        factor: FactorKind::Mf,
        temp_compensated: false,
        press_compensated: false,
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
    // GSV discreto = IV × CTL × CPL, a 0,01 bbl (MF = 1). Escenarios 1, 2, 5, 6, 7 y 8.
    for (iv, ctl, cpl, gsv) in [
        (239_877.88, 0.957402, 1.000512, 229_777.15),
        (257_658.36, 0.974899, 1.000454, 251_304.92),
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
        factor: FactorKind::Mf,
        temp_compensated: false,
        press_compensated: false,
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

fn tk(iv: f64, mf: f64, density: TicketDensity, t: f64, p: f64) -> TicketInput {
    TicketInput {
        base: Base::F60,
        iv,
        mf,
        density,
        group: Group::Product,
        t,
        p,
        p_unit: PressureUnit::Psig,
        sw_percent: 0.0,
        factor: FactorKind::Mf,
        temp_compensated: false,
        press_compensated: false,
    }
}

#[test]
fn example_d2_gasoline_densitometer() {
    // RHOobsWA 723,017 kg/m³ a 85,28 °F y 195,30 psig, ya con el DMF.
    let d = TicketDensity::Observed {
        value: 723.017,
        t: 85.28,
        p: 195.30,
    };
    let r = ticket(&tk(100_000.0, 1.0002, d, 85.12, 201.2)).unwrap();
    assert_eq!(round_half_up(r.rho_base, 0.001), 734.649);
    assert_eq!((r.ctl, r.cpl), (0.982615, 1.001743));
    assert_eq!(r.gsv, 98_452.46);
    assert_eq!(r.price_density, 60.9);
}

#[test]
fn example_d3_jet_composite_factor() {
    // Hidrómetro 47,2 °API a 76,0 °F; CMF 1,0012, así que CPL = 1.
    let mut t = tk(
        100_000.0,
        1.0012,
        TicketDensity::Hydrometer {
            value: 47.2,
            t: 76.0,
        },
        77.52,
        0.0,
    );
    t.factor = FactorKind::Cmf;
    let r = ticket(&t).unwrap();
    assert_eq!(round_half_up(r.rho_base, 0.001), 797.532);
    assert_eq!((r.ctl, r.cpl), (0.990875, 1.0));
    assert_eq!(r.gsv, 99_206.41);
    assert_eq!(r.price_density, 45.7);
}

#[test]
fn example_d4_diesel_temperature_compensated() {
    // Medidor compensado por temperatura y CMF 1,0009: CTL = CPL = 1.
    let mut t = tk(
        95_970.0,
        1.0009,
        TicketDensity::Hydrometer {
            value: 37.5,
            t: 87.0,
        },
        60.0,
        0.0,
    );
    t.factor = FactorKind::Cmf;
    t.temp_compensated = true;
    let r = ticket(&t).unwrap();
    assert_eq!(round_half_up(r.rho_base, 0.001), 846.808);
    assert_eq!((r.ctl, r.cpl), (1.0, 1.0));
    assert_eq!(r.gsv, 96_056.37);
    assert_eq!(r.price_density, 35.4);
    // El ejemplo pone «N/A» en la temperatura y la presión: no cuentan aunque se escriban.
    assert_eq!((r.ctl_raw, r.cpl_raw), (1.0, 1.0));
    t.t = 900.0;
    t.p = 9000.0;
    assert_eq!(ticket(&t).unwrap().gsv, 96_056.37);
    // Sin CMF, el CPL sí usa la temperatura.
    t.factor = FactorKind::Mf;
    assert!(ticket(&t).is_err());
}

#[test]
fn example_e1_displacement_prover_average_data() {
    // Probador bidireccional de acero al carbono; promedios de las 5 corridas.
    let r = prove_run(&ProveInput {
        base: Base::F60,
        group: Group::Crude,
        p_unit: PressureUnit::Psig,
        nkf: 1000.0,
        steel: ProverSteel {
            gl_p: 6.20e-6,
            gl_d: None,
            od: 20.0,
            wt: 0.5,
            e: 30_000_000.0,
            no_pressure: false,
        },
        master: None,
        run: ProverRun {
            bpv: 11.90482,
            pulses: 11_850.80,
            tp: 78.61,
            pp: 39.4,
            tm: 78.77,
            pm: 44.5,
            td: None,
            rho60: 810.852,
        },
    })
    .unwrap();
    assert_eq!((r.ctsp, r.cpsp), (1.000346, 1.000050));
    assert_eq!((r.ctlp, r.cplp), (0.990315, 1.000239));
    assert_eq!(r.gsvp, 11.79701);
    assert_eq!((r.ivm, r.ctlm, r.cplm), (11.85080, 0.990232, 1.000271));
    assert_eq!(r.isvm, 11.73822);
    assert_eq!(r.mf, 1.0050);
    // Repetibilidad con los pulsos de las corridas (rango fijo, 5 corridas en 0,050 %).
    let rep = repeatability(&[11_852.0, 11_851.0, 11_850.0, 11_852.0, 11_849.0]).unwrap();
    assert_eq!(round_half_up(rep.range_percent, 0.001), 0.025);
}

#[test]
fn example_e2_captive_displacer_intermediate_factor() {
    // Desplazador cautivo con detectores externos (Ec. 5), densidad en línea por corrida.
    let steel = ProverSteel {
        gl_p: 8.90e-6,
        gl_d: Some(8.0e-7),
        od: 20.0,
        wt: 1.5,
        e: 28_000_000.0,
        no_pressure: false,
    };
    // pulsos, ρ60, Tp, Tm, TD, Pp, Pm → IMF
    let runs = [
        (374.650, 741.614, 85.41, 85.42, 75.11, 81.0, 84.2, 0.996735),
        (374.579, 740.696, 85.34, 85.36, 75.21, 81.2, 84.5, 0.996930),
        (374.650, 741.886, 85.39, 85.37, 75.23, 81.5, 84.1, 0.996719),
        (374.613, 742.111, 85.42, 85.45, 75.25, 81.4, 84.6, 0.996848),
        (374.634, 741.072, 85.38, 85.36, 75.19, 81.3, 84.7, 0.996755),
    ];
    let mut imfs = Vec::new();
    for (n, rho, tp, tm, td, pp, pm, want) in runs {
        let r = prove_run(&ProveInput {
            base: Base::F60,
            group: Group::Product,
            p_unit: PressureUnit::Psig,
            nkf: 525.0,
            steel,
            master: None,
            run: ProverRun {
                bpv: 0.7109500,
                pulses: n,
                tp,
                pp,
                tm,
                pm,
                td: Some(td),
                rho60: rho,
            },
        })
        .unwrap();
        // Corrida 5: la figura imprime CTLp 0,982674 y CTLm 0,982688, que no salen de su
        // ρ 741,072 (dan 0,982666 y 0,982680), y repite el GSVp de la corrida 4. Su IMF queda a
        // 1×10⁻⁶ del impreso; el MF no cambia.
        if n == 374.634 {
            assert!(
                (r.imf - want).abs() <= 1.0e-6 + 1e-12,
                "corrida 5: {}",
                r.imf
            );
        } else {
            assert_eq!(r.imf, want, "corrida con {n} pulsos");
        }
        imfs.push(r.imf);
    }
    let first = prove_run(&ProveInput {
        base: Base::F60,
        group: Group::Product,
        p_unit: PressureUnit::Psig,
        nkf: 525.0,
        steel,
        master: None,
        run: ProverRun {
            bpv: 0.7109500,
            pulses: 374.650,
            tp: 85.41,
            pp: 81.0,
            tm: 85.42,
            pm: 84.2,
            td: Some(75.11),
            rho60: 741.614,
        },
    })
    .unwrap();
    assert_eq!((first.ctsp, first.cpsp), (1.000464, 1.000033));
    // Los valores sin redondear redondean a los impresos.
    let r6 = |x: f64| api_core::mpms11_5::round_half_up(x, 1e-6);
    assert_eq!(
        (r6(first.raw.ctsp), r6(first.raw.cpsp)),
        (first.ctsp, first.cpsp)
    );
    assert_eq!(r6(first.raw.imf), first.imf);
    assert_ne!(first.raw.ctsp, first.ctsp);
    assert_eq!(first.gsvp, 0.6994468);
    assert_eq!((first.ivm, first.isvm), (0.7136190, 0.7017378));
    assert_eq!(meter_factor_from_imf(&imfs).unwrap(), 0.9968);
}

/// Diámetro y pared invertidos (pared más gruesa que el tubo): error, no un CPSp con ID negativo.
#[test]
fn prover_wall_thicker_than_tube_is_rejected() {
    let steel = ProverSteel {
        gl_p: 8.90e-6,
        gl_d: Some(8.0e-7),
        od: 1.5,
        wt: 20.0,
        e: 28_000_000.0,
        no_pressure: false,
    };
    let r = prove_run(&ProveInput {
        base: Base::F60,
        group: Group::Product,
        p_unit: PressureUnit::Psig,
        nkf: 525.0,
        steel,
        master: None,
        run: ProverRun {
            bpv: 0.7109500,
            pulses: 374.650,
            tp: 85.41,
            pp: 81.0,
            tm: 85.42,
            pm: 84.2,
            td: Some(75.11),
            rho60: 741.614,
        },
    });
    assert!(r.is_err());
}

#[test]
fn example_e3_tank_prover_partial() {
    // Probador de tanque atmosférico de pared simple (Ec. 4 y 16, CPSp = 1), diésel.
    // La figura no es coherente en el medidor: sus pulsos cambian entre las tablas, su CPLm
    // (1,000320) no sale de MPMS 11.1 a 44,2 psig (da 1,000231) y el IMF usa otro ISVm. Se
    // comprueba lo que sí cierra: CTSp, CTLp, GSVp, IVm y CTLm de las tres corridas.
    let steel = ProverSteel {
        gl_p: 6.20e-6,
        gl_d: None,
        od: 96.0,
        wt: 0.25,
        e: 30_000_000.0,
        no_pressure: true,
    };
    let runs = [
        (
            1001.5, 200_327.0, 76.77, 76.58, 44.2, 1.000312, 0.992271, 994.0695, 0.992359,
        ),
        (
            1001.2, 200_296.0, 77.72, 77.67, 44.0, 1.000330, 0.991832, 993.3499, 0.991855,
        ),
        (
            1001.4, 200_297.0, 78.79, 78.64, 44.4, 1.000350, 0.991338, 993.0733, 0.991407,
        ),
    ];
    for (bpv, n, tp, tm, pm, ctsp, ctlp, gsvp, ctlm) in runs {
        let r = prove_run(&ProveInput {
            base: Base::F60,
            group: Group::Product,
            p_unit: PressureUnit::Psig,
            nkf: 200.0,
            steel,
            master: None,
            run: ProverRun {
                bpv,
                pulses: n,
                tp,
                pp: 0.0,
                tm,
                pm,
                td: None,
                rho60: 852.576,
            },
        })
        .unwrap();
        assert_eq!((r.ctsp, r.cpsp, r.ctlp, r.cplp), (ctsp, 1.0, ctlp, 1.0));
        assert_eq!(r.gsvp, gsvp);
        assert_eq!(r.ivm, sig7(n / 200.0));
        assert_eq!(r.ctlm, ctlm);
    }
    // CMF = MF · CPL normal (§9.6.4), con los valores impresos.
    assert_eq!(composite_factor(0.9998, 1.0003), 1.0001);
}

#[test]
fn example_e4_master_meter() {
    // Medidor maestro Coriolis (NKF 2000, MMF 1,0001) contra un medidor de desplazamiento.
    let steel = ProverSteel {
        gl_p: 0.0,
        gl_d: None,
        od: 0.0,
        wt: 0.0,
        e: 0.0,
        no_pressure: true,
    };
    // Nmm, Nm, Tmm, Tm, Pmm, Pm → GSVmm, ISVm, IMF
    let runs = [
        (
            22_852.0, 11_433.0, 85.82, 85.77, 100.6, 120.3, 11.30043, 11.30760, 0.999366,
        ),
        (
            22_154.0, 11_085.0, 85.73, 85.64, 100.1, 120.4, 10.95567, 10.96407, 0.999234,
        ),
        (
            22_850.0, 11_432.0, 85.66, 85.72, 101.2, 122.6, 11.30030, 11.30700, 0.999407,
        ),
    ];
    let mut imfs = Vec::new();
    for (nmm, nm, tmm, tm, pmm, pm, gsv, isv, imf) in runs {
        let r = prove_run(&ProveInput {
            base: Base::F60,
            group: Group::Crude,
            p_unit: PressureUnit::Psig,
            nkf: 1000.0,
            steel,
            master: Some(MasterMeter {
                pulses: nmm,
                nkf: 2000.0,
                mmf: 1.0001,
            }),
            run: ProverRun {
                bpv: 0.0,
                pulses: nm,
                tp: tmm,
                pp: pmm,
                tm,
                pm,
                td: None,
                rho60: 873.171,
            },
        })
        .unwrap();
        assert_eq!((r.gsvp, r.isvm, r.imf), (gsv, isv, imf));
        imfs.push(r.imf);
    }
    assert_eq!(meter_factor_from_imf(&imfs).unwrap(), 0.9993);
}

/// Una presión negativa cuenta como 0 en el acero y en el líquido.
#[test]
fn negative_prover_pressure_counts_as_zero() {
    let steel = ProverSteel {
        gl_p: 6.20e-6,
        gl_d: None,
        od: 20.0,
        wt: 0.5,
        e: 30_000_000.0,
        no_pressure: false,
    };
    assert_eq!(cps(&steel, -39.4), 1.0);
    assert_eq!(round_half_up(cps(&steel, 39.4), 1e-6), 1.000050);
}
