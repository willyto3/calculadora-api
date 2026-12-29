//! Ejemplos de API MPMS 17.9 (2019): Anexo A (método primario), Anexo F (alterno) y Anexo B.

use api_core::mpms17_9::*;
use api_core::norm::Reason;

#[test]
fn annex_a_primary() {
    let a = voyages(&ANNEX_A);
    let p = primary(&a).unwrap();
    assert_eq!((p.ratios[0], p.ratios[1]), (1.00002, 1.00242));
    assert_eq!(p.mean, 0.99868);
    assert_eq!((p.low, p.high), (0.99568, 1.00168));
    assert_eq!(p.qualifies.iter().filter(|q| **q).count(), 13);
    assert_eq!(p.vef, Some(0.9986));
}

#[test]
fn annex_f_alternate() {
    let f = [
        0.99986, 1.01207, 1.00105, 1.00278, 1.00225, 1.00548, 1.00086, 0.99906, 0.99755, 0.99858,
    ];
    let a = alternate(&f).unwrap();
    let s = a.steps[0];
    assert_eq!(
        ((s.low * 1000.0).round(), (s.high * 1000.0).round()),
        (130.0, 489.0)
    );
    assert_eq!(a.deleted, vec![1.01207]);
    assert_eq!(a.vef, Some(1.0008));
}

#[test]
fn annex_b_terminal_by_difference() {
    // Terminal C = cantidad del buque ajustada por el VEF menos las de tierra A y B.
    let adj = (254171.0f64 / 1.0013).round();
    assert_eq!((adj, adj - 72323.0 - 113678.0), (253841.0, 67840.0));
    let adj = (515002.0f64 / 1.0002).round();
    assert_eq!((adj, adj - 429877.0), (514899.0, 85022.0));
}

#[test]
fn limits() {
    assert_eq!(primary(&[]).unwrap_err().reason, Reason::between(0, 1, 20));
    assert_eq!(
        alternate(&[1.0, 0.0, 1.0]).unwrap_err().reason,
        Reason::Invalid
    );
}

/// Los 15 viajes no rechazados del Anexo A.
const ANNEX_A: [(f64, f64); 15] = [
    (684312.0, 684300.0),
    (603640.0, 602180.0),
    (666522.0, 668232.0),
    (600130.0, 600501.0),
    (714018.0, 715061.0),
    (670829.0, 673712.0),
    (673243.0, 673945.0),
    (586275.0, 586654.0),
    (597724.0, 598473.0),
    (679929.0, 680845.0),
    (650037.0, 650953.0),
    (627632.0, 627944.0),
    (550006.0, 550335.0),
    (645973.0, 648815.0),
    (457701.0, 458477.0),
];

fn voyages(x: &[(f64, f64)]) -> Vec<Voyage> {
    x.iter()
        .map(|&(vessel, shore)| Voyage { vessel, shore })
        .collect()
}

/// §5.2 a): un viaje de error grueso (1,02500) no entra a la media ni saca a otros de la banda.
#[test]
fn gross_error_voyages_are_rejected() {
    let clean = primary(&voyages(&ANNEX_A)).unwrap();
    assert!(clean.rejected.iter().all(|x| !x));
    let mut a = voyages(&ANNEX_A);
    a.push(Voyage {
        vessel: 666250.0,
        shore: 650000.0,
    });
    let p = primary(&a).unwrap();
    assert_eq!(p.rejected.iter().filter(|x| **x).count(), 1);
    assert!(p.rejected[15] && !p.qualifies[15]);
    assert_eq!((p.mean, p.vef), (clean.mean, Some(0.9986)));
    assert_eq!(p.qualifies[..15], clean.qualifies[..]);
    assert_eq!(p.mean_raw, clean.mean_raw);
}

/// §3.18: 0,98000 y 1,02000 todavía no son error grueso. Con todos rechazados no hay media.
#[test]
fn gross_error_limits() {
    let p = primary(&voyages(&[
        (98000.0, 100000.0),
        (102000.0, 100000.0),
        (97999.0, 100000.0),
        (102001.0, 100000.0),
    ]))
    .unwrap();
    assert_eq!(p.rejected, vec![false, false, true, true]);
    assert_eq!(
        primary(&voyages(&[(90.0, 100.0)])).unwrap_err().reason,
        Reason::AllGross
    );
    // El alterno no los excluye (F.4).
    let a = alternate(&[1.025, 1.01, 1.0, 0.99, 0.975]).unwrap();
    assert_eq!((a.kept.len(), a.vef), (5, Some(1.0)));
}
