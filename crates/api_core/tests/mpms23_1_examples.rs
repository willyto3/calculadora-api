//! Ejemplos de API MPMS 23.1 (2016): Tablas 1 y 2 (§4.10), A.1, A.2 y A.3 y la recta de A.2. Al
//! final, resultados de una segunda implementación (Python: statistics y NumPy), congelados.

use api_core::mpms11_5::round_half_up as r;
use api_core::mpms23_1::*;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-12 * (1.0 + b.abs()), "{a} != {b}");
}

/// Ec. 1 y Ec. 2 (§4.2): la norma no trae números; caso hecho a mano.
#[test]
fn loss_gain_by_hand() {
    let p = Period {
        opening: 1000.0,
        receipts: 500.0,
        closing: 900.0,
        deliveries: 590.0,
    };
    let x = loss_gain(p, Basis::Receipts).unwrap();
    assert_eq!(x.quantity, -10.0);
    assert_eq!(x.percent, -2.0);
    close(
        loss_gain(p, Basis::Deliveries).unwrap().percent,
        -10.0 / 5.9,
    );
    let none = Period { receipts: 0.0, ..p };
    assert_eq!(loss_gain(none, Basis::Receipts), None);
    assert!(loss_gain(none, Basis::Deliveries).is_some());
    let bad = Period { closing: -1.0, ..p };
    assert_eq!(loss_gain(bad, Basis::Receipts), None);
}

/// Tablas 1 y 2: recibos en miles de barriles y L/G en barriles.
#[test]
fn tables_1_and_2() {
    let x = cumulative(&[
        (100_000.0, 100.0),
        (120_000.0, 150.0),
        (110_000.0, 120.0),
        (100_000.0, 110.0),
    ])
    .unwrap();
    let col = |f: fn(&Cumulative) -> f64| x.iter().map(|c| r(f(c), 1e-3)).collect::<Vec<_>>();
    assert_eq!(col(|c| c.percent), [0.100, 0.125, 0.109, 0.110]);
    assert_eq!(col(|c| c.sum), [0.100, 0.225, 0.334, 0.444]);
    assert_eq!(col(|c| c.moving), [0.100, 0.114, 0.112, 0.112]);
    assert_eq!(x[3].throughput, 430_000.0);
    assert_eq!(x[3].loss_gain, 480.0);
    assert_eq!(cumulative(&[]), None);
    assert_eq!(cumulative(&[(0.0, 1.0)]), None);
}

/// Tabla A.1: media 0,12 y desviación 0,023, con n en el denominador.
#[test]
fn table_a1() {
    let x = control_limits(&[0.12, 0.15, 0.11, 0.08, 0.13]).unwrap();
    assert_eq!(r(x.mean, 0.01), 0.12);
    assert_eq!(r(x.sigma, 1e-3), 0.023);
    close(x.upper - x.lower, 6.0 * x.sigma);
    assert_eq!(control_limits(&[0.1]), None);
}

/// Tabla A.2: el límite inferior 0,99972 sale con la desviación ya redondeada, como la norma.
#[test]
fn table_a2() {
    let x = moving_range_limits(&[1.0005, 1.0011, 1.0009, 1.0006, 1.0012]).unwrap();
    assert_eq!(x.mean, 1.00086);
    assert_eq!(x.range, Some(0.00043));
    assert_eq!(x.sigma, 0.00038);
    assert_eq!(r(x.upper, 1e-4), 1.0020);
    assert_eq!(r(x.lower, 1e-5), 0.99972);
    assert_eq!(moving_range_limits(&[1.0]), None);
    assert_eq!(moving_range_limits(&[1.0, 0.0]), None);
}

/// Tabla A.3: correlación 0,77 entre la cantidad mensual y el L/G.
#[test]
fn table_a3() {
    let x = least_squares(&[
        (25_300.0, -755.0),
        (45_300.0, -445.0),
        (25_200.0, -141.0),
        (117_050.0, -142.0),
        (95_000.0, -24.0),
        (104_600.0, -166.0),
        (323_200.0, 250.0),
    ])
    .unwrap();
    assert_eq!(r(x.correlation.unwrap(), 0.01), 0.77);
}

/// A.2: pendiente −63,4. La norma imprime 51,9 para el corte porque usa la pendiente ya
/// redondeada; sin redondear da 52,0.
#[test]
fn annex_a2_line() {
    let x = least_squares(&[
        (1.0, -20.0),
        (2.0, -60.0),
        (3.0, -140.0),
        (4.0, -200.0),
        (5.0, -280.0),
        (6.0, -320.0),
    ])
    .unwrap();
    assert_eq!((x.mean_x, x.mean_y), (3.5, -170.0));
    assert_eq!(r(x.slope, 0.1), -63.4);
    assert_eq!(r(x.mean_y - r(x.slope, 0.1) * x.mean_x, 0.1), 51.9);
    assert_eq!(r(x.intercept, 0.1), 52.0);
    close(x.at(7.0), x.intercept + 7.0 * x.slope);
    assert_eq!(least_squares(&[(1.0, 2.0), (1.0, 3.0)]), None);
    // Iguales aunque la media tenga error de representación.
    assert_eq!(least_squares(&[(0.1, 1.0), (0.1, 2.0), (0.1, 4.0)]), None);
    let level = least_squares(&[(1.0, 0.1), (2.0, 0.1), (4.0, 0.1)]).unwrap();
    assert_eq!((level.slope, level.correlation), (0.0, None));
    // Una recta horizontal no tiene correlación que calcular.
    let flat = least_squares(&[(1.0, 2.0), (2.0, 2.0)]).unwrap();
    assert_eq!((flat.slope, flat.correlation), (0.0, None));
}

/// Señales de §4.5.7 y §4.5.13, con límites fijos.
#[test]
fn signals() {
    let l = Limits {
        mean: 0.0,
        sigma: 1.0,
        range: None,
        upper: 3.0,
        lower: -3.0,
    };
    assert!(l.signals(&[1.0, -1.0, 0.5, -0.5, 2.0, 3.0]).is_empty());
    assert_eq!(
        l.signals(&[0.0, 3.1, -4.0]),
        [Signal::Outside(1), Signal::Outside(2)]
    );
    assert_eq!(
        l.signals(&[-1.0, 1.0, 2.0, 1.0, 2.0, 1.0, -1.0]),
        [Signal::SameSide {
            from: 1,
            to: 5,
            above: true
        }]
    );
    // Cinco puntos bajando son cuatro bajadas; con cuatro puntos no hay señal.
    assert_eq!(
        l.signals(&[0.5, 1.0, 0.6, 0.2, -0.2, -0.4]),
        [Signal::Trend {
            from: 1,
            to: 5,
            up: false
        }]
    );
    assert!(l.signals(&[1.0, 0.6, -0.2, -0.4]).is_empty());
    // Un punto en la media corta la racha.
    assert!(l.signals(&[1.0, 2.0, 0.0, 1.0, 2.0, 1.5]).is_empty());
}

/// Congelados de la segunda implementación.
#[test]
fn frozen_second_implementation() {
    let lg = [
        -0.12, 0.05, -0.08, -0.15, 0.02, -0.06, -0.11, 0.07, -0.03, -0.09, -0.14, 0.01, -0.05,
        -0.10, 0.04, -0.07, -0.02, -0.13, 0.03, -0.04, -0.08, -0.01, -0.09, -0.06,
    ];
    let x = control_limits(&lg).unwrap();
    close(x.mean, -0.050416666666666665);
    close(x.sigma, 0.061744039298452846);
    let x = least_squares(&[
        (1.5, 10.0),
        (2.0, -3.0),
        (3.25, 4.5),
        (7.0, 22.0),
        (9.5, 17.0),
    ])
    .unwrap();
    close(x.slope, 2.1751824817518255);
    close(x.intercept, -0.014598540145988086);
    close(x.correlation.unwrap(), 0.7605647758695587);
    let x = cumulative(&[
        (152_340.12, -132.4),
        (148_900.5, 85.1),
        (160_220.75, -210.9),
    ])
    .unwrap();
    assert!((x[2].sum - -0.16138942).abs() < 1e-8);
    assert!((x[2].moving - -0.05595268).abs() < 1e-8);
}

/// Con factores casi iguales el rango promedio redondeado a 0,00001 da cero: los límites quedaban
/// en 1,00010 y el cuarto factor salía «fuera».
#[test]
fn tiny_ranges_do_not_collapse_the_limits() {
    let mf = [1.0001, 1.0001, 1.0001, 1.00011];
    let x = moving_range_limits(&mf).unwrap();
    assert!(x.range.unwrap() > 0.0);
    assert!((x.upper - 1.0001114).abs() < 1e-7, "{}", x.upper);
    assert!(x.signals(&mf).is_empty());
    // Todos iguales: el rango sí es cero.
    let x = moving_range_limits(&[1.0001; 4]).unwrap();
    assert_eq!((x.range, x.upper), (Some(0.0), 1.0001));
    // Con el ejemplo de la norma no cambia nada, y el rango sin redondear es 0,000425.
    let (m, ra, s) = moving_range_unrounded(&[1.0005, 1.0011, 1.0009, 1.0006, 1.0012]).unwrap();
    close(m, 1.00086);
    close(ra, 0.000425);
    close(s, 0.000425 / 1.128);
}

/// A.1.2.1: los rangos son para menos de 24 factores; con 24 o más, A.1 y A.2.
#[test]
fn meter_factors_switch_at_24() {
    let mf: Vec<f64> = (0..24).map(|i| 1.0005 + f64::from(i % 4) * 2e-4).collect();
    let few = meter_factor_limits(&mf[..23]).unwrap();
    assert_eq!(Some(few), moving_range_limits(&mf[..23]));
    let many = meter_factor_limits(&mf).unwrap();
    assert_eq!(Some(many), control_limits(&mf));
    assert_eq!(many.range, None);
    // Media 1,0008; desviación de 0, 2, 4 y 6 diezmilésimas con n en el denominador.
    close(many.mean, 1.0008);
    close(many.sigma, 5f64.sqrt() * 1e-4);
    assert_eq!(meter_factor_limits(&[0.0; 24]), None);
}
