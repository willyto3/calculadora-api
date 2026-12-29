//! Núcleo de cálculo de la calculadora de gravedad API de Black Dog Solutions.
//!
//! Sin dependencias de interfaz: lo usan la app Dioxus (web y Android) y las pruebas.
//!
//! Normas cubiertas:
//! - API MPMS 11.1-2004 / ASTM D1250-04 (Adjunct): CTL, CPL, CTPL y densidad base,
//!   tipos 1, 2, 1M y 2M ([`mpms11_1`]).
//! - ASTM D1298-24 / API MPMS 9.1, §10: corrección de la lectura del hidrómetro y paso
//!   a la base ([`d1298`]).
//!
//! - API MPMS 11.5 (2009): densidad, masa y volumen a 60 °F y 15 °C ([`mpms11_5`]).
//! - API MPMS 12.1.1 (2019): cantidades estáticas en tanques en tierra y buques ([`mpms12_1_1`]).
//! - API MPMS 12.2 (2021): tiquete de medidor y repetibilidad de pruebas ([`mpms12_2`]).
//! - API MPMS 2.2A (2019): aforo de tanques verticales ([`mpms2_2a`]).
//! - API MPMS 23.1 (2016): conciliación en oleoductos ([`mpms23_1`]).
//! - API MPMS 12.2.5: volumen base de un probador con medidor maestro ([`mpms12_2_5`]).
//! - API MPMS 4.9.4: volumen base de un probador por el método gravimétrico ([`mpms4_9_4`]).
//! - API MPMS 14.3 (AGA 3): caudal por placa de orificio y su incertidumbre ([`mpms14_3`]).
//! - API MPMS 14.5 (GPA 2172): propiedades del gas natural por su composición ([`mpms14_5`]).
//! - API MPMS 16.2 (1994, R2012): masa por presión hidrostática ([`mpms16_2`]).
//! - API MPMS 18.2 (2016): crudo de tanque a camión y su incertidumbre ([`mpms18_2`]).
//! - API MPMS 19.1 (2017, R2022): pérdidas por evaporación en techo fijo ([`mpms19_1`]).
//! - API MPMS 11.4.1 (2018): densidad del agua, CTL, CPL, CTPL y CTDW ([`mpms11_4_1`]).
//! - API MPMS 11.3.3 (2019): etanol combustible desnaturalizado ([`mpms11_3_3`]).
//! - API MPMS 11.3.4 (2019): mezclas de gasolina y etanol, escenario 4 ([`mpms11_3_4`]).
//!
//! [`norm`] reúne el nombre y la edición de cada norma, su regla de redondeo y la cita (norma y
//! sección) de cada resultado y de cada error de rango.
//!
//! [`conversions`] cambia unidades (§11.1.5.1) y pasa temperaturas a IPTS-68 (§11.1.5.3).
//!
//! [`calculator`] reúne ambos en las dos operaciones que usa la interfaz.

pub mod calculator;
pub mod conversions;
pub mod d1298;
pub mod mpms11_1;
pub mod mpms11_3_3;
pub mod mpms11_3_4;
pub mod mpms11_4_1;
pub mod mpms11_5;
pub mod mpms12_1_1;
pub mod mpms12_2;
pub mod mpms12_2_4;
pub mod mpms12_2_5;
pub mod mpms13_2;
pub mod mpms13_3;
pub mod mpms14_3;
pub mod mpms14_5;
pub mod mpms16_2;
pub mod mpms17_4;
pub mod mpms17_9;
pub mod mpms18_2;
pub mod mpms19_1;
pub mod mpms23_1;
pub mod mpms2_2a;
pub mod mpms4_9_4;
pub mod norm;
pub mod zones;

pub use mpms11_1::{Group, OutOfRange, PressureUnit, RangeError};
