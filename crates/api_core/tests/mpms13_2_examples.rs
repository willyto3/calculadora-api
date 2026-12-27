//! API MPMS 13.2 (2018), Anexo C. Los límites de las Tablas C.4 a C.6 salen de los 36 MF de la
//! Tabla 3, que no se copian aquí (es una tabla entera de la norma); se comprobaron aparte con
//! esos datos: C.4 1,00070 y 1,00046, C.5 1,00071 y 1,00045, C.6 1,00081 y 1,00035.

use api_core::mpms13_2::*;

#[test]
fn student_factor_of_annex_c() {
    // t(0,997; 35) / √5 = 1,42650 para 36 MF de 5 corridas.
    let k = t_3sigma(35) / 5f64.sqrt();
    assert!((k - 1.42650).abs() < 5e-6, "{k}");
}

#[test]
fn xmr_and_range_by_hand() {
    // Tres MF hechos a mano: promedio 1,0001, rango móvil promedio 0,00015.
    let l = limits_xmr(&[1.0000, 1.0002, 1.0001]).unwrap();
    assert!((l.avg - 1.0001).abs() < 1e-12);
    assert!((l.avg_mr.unwrap() - 0.00015).abs() < 1e-12);
    assert!((l.upper - (1.0001 + 2.660 * 0.00015)).abs() < 1e-12);
    assert!((l.upper_mr.unwrap() - 3.267 * 0.00015).abs() < 1e-12);
    // Con el rango de las corridas, s = (r/r) % · MF / 100 / d2.
    let r = limits_from_range(&[1.0, 1.0], &[0.02326, 0.02326], 5).unwrap();
    let s = 0.0001;
    assert!((r.upper - r.avg - r.k * s).abs() < 1e-12);
    assert_eq!(d2(5), Some(2.326));
    assert!(limits_from_range(&[1.0], &[0.02], 5).is_none());
    assert!(limits_from_trials(&[vec![1.0, 1.0], vec![1.0]]).is_none());
}

/// Con dos MF (ν = 1) la t al 99,7 % es tan(0,4985·π) = 212,205; antes la búsqueda se paraba
/// en 100 y los límites salían a menos de la mitad.
#[test]
fn student_t_with_two_meter_factors() {
    let exact = (0.4985 * std::f64::consts::PI).tan();
    assert!((t_3sigma(1) - exact).abs() < 1e-6, "{}", t_3sigma(1));
    assert!((exact - 212.205).abs() < 1e-3);
    let l = limits_from_range(&[1.0000, 1.0010], &[0.03, 0.03], 5).unwrap();
    assert!((l.k - exact / 5f64.sqrt()).abs() < 1e-6);
    assert!((l.k - 94.901).abs() < 1e-3);
}

/// La t de Student al 99,7 % a dos colas en los extremos donde estuvo el fallo: con ν = 2 tiene
/// forma cerrada, t = a·√(2 / (1 − a²)) con a = 0,997, y con muchos grados de libertad se acerca
/// a la normal (z de 0,9985 = 2,9677). Valores matemáticos, no de una tabla de la norma.
#[test]
fn student_t_closed_forms_and_large_nu() {
    let a: f64 = 0.997;
    let t2 = a * (2.0 / (1.0 - a * a)).sqrt();
    assert!((t_3sigma(2) - t2).abs() < 1e-6, "{} vs {t2}", t_3sigma(2));
    assert!((t2 - 18.216).abs() < 1e-3);
    // Decrece con ν y nunca baja de la normal.
    let mut prev = t_3sigma(1);
    for nu in 2..=60 {
        let t = t_3sigma(nu);
        assert!(t < prev && t > 2.9677, "ν = {nu}: {t}");
        prev = t;
    }
    assert!((t_3sigma(100_000) - 2.9677).abs() < 1e-3);
}

/// Pruebas a mano en los bordes: tres MF por rango (ν = 2) y el mínimo de corridas por prueba.
#[test]
fn range_limits_at_the_edges() {
    let a: f64 = 0.997;
    let t2 = a * (2.0 / (1.0 - a * a)).sqrt();
    let l = limits_from_range(&[1.0000, 1.0010, 1.0005], &[0.03, 0.03, 0.03], 5).unwrap();
    assert!((l.k - t2 / 5f64.sqrt()).abs() < 1e-6);
    // Con n = 2 corridas por prueba también sale (d2 de 2), y con n = 1 no.
    assert!(limits_from_range(&[1.0, 1.001], &[0.02, 0.02], 2).is_some());
    assert!(limits_from_range(&[1.0, 1.001], &[0.02, 0.02], 1).is_none());
}
