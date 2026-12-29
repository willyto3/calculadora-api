//! Textos de la interfaz en español, inglés y portugués.
//!
//! El idioma sale del equipo (`navigator.language`) o de la última elección guardada, y se
//! puede cambiar con el selector del encabezado. Las citas a las normas (secciones,
//! ecuaciones y tablas) se dejan igual en los tres idiomas.

use crate::form::FormError;
use api_core::calculator::{BaseKind, ReadingKind};
use api_core::mpms11_1::Subgroup;
use api_core::{Group, RangeError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
    Pt,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Es, Lang::En, Lang::Pt];

    /// Idioma a partir de una etiqueta como "es-CO", "en-US" o "pt-BR". Cualquier otra
    /// cosa queda en español.
    pub fn from_tag(tag: &str) -> Lang {
        let t = tag.trim().to_ascii_lowercase();
        if t.starts_with("en") {
            Lang::En
        } else if t.starts_with("pt") {
            Lang::Pt
        } else {
            Lang::Es
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
            Lang::Pt => "pt",
        }
    }

    /// Nombre del idioma en su propio idioma.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Es => "Español",
            Lang::En => "English",
            Lang::Pt => "Português",
        }
    }

    /// Código del idioma para el navegador («es», «en», «pt»).
    pub fn code(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
            Lang::Pt => "pt",
        }
    }

    pub fn tr(self) -> &'static Tr {
        match self {
            Lang::Es => &ES,
            Lang::En => &EN,
            Lang::Pt => &PT,
        }
    }
}

/// Escribe un número ya formateado con el separador decimal del idioma: coma en español
/// y portugués, punto en inglés. Recibe solo el número, nunca un texto con secciones de
/// norma (como §11.1.6.2), que llevan punto en los tres idiomas.
///
/// Un cero no lleva signo: lo que al redondear queda en «-0,00» se escribe «0,00». Va aquí
/// porque por aquí pasan los resultados, los datos de los pasos y lo que se copia.
pub fn n(lang: Lang, s: impl AsRef<str>) -> String {
    let s = unsigned_zero(s.as_ref());
    match lang {
        Lang::En => s.to_string(),
        Lang::Es | Lang::Pt => s.replace('.', ","),
    }
}

/// Quita el signo menos de un número que es todo ceros.
fn unsigned_zero(s: &str) -> &str {
    match s.strip_prefix('-') {
        Some(x) if x.contains('0') && x.chars().all(|c| matches!(c, '0' | '.' | ',')) => x,
        _ => s,
    }
}

/// Textos fijos de la interfaz.
pub struct Tr {
    pub page_title: &'static str,
    pub title: &'static str,
    /// Línea bajo el título en el inicio del teléfono, sin normas.
    pub header_home: &'static str,
    /// Normas de Conversiones en la línea bajo el título.
    pub header_conv: &'static str,
    pub header_fluids: &'static str,
    pub language: &'static str,
    pub help: &'static str,
    pub back: &'static str,
    pub about: &'static str,
    pub author_title: &'static str,
    pub news_title: &'static str,
    pub author_name: &'static str,
    pub author_role: &'static str,
    pub author_text: &'static str,
    pub author_text2: &'static str,
    pub visit_site: &'static str,
    pub language_hint: &'static str,
    pub theme: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub theme_hint: &'static str,
    pub sec1: &'static str,
    pub kind: &'static str,
    pub group: &'static str,
    pub reading: &'static str,
    pub t_initial: &'static str,
    pub t_final: &'static str,
    pub same_as_initial: &'static str,
    pub unit: &'static str,
    pub unit_aria: &'static str,
    pub temps_hint: &'static str,
    /// Aviso de un enlace con sin-vidrio=1: esta pantalla es solo D1298 (vidrio).
    pub glass_only: &'static str,
    pub corrections: &'static str,
    pub optional: &'static str,
    pub meniscus: &'static str,
    pub hyd_cert: &'static str,
    /// Temperatura de referencia de la escala del hidrómetro (Ec. 10).
    pub scale_ref: &'static str,
    pub scale_hint: &'static str,
    pub scale_step: &'static str,
    pub therm_cert: &'static str,
    pub corr_hint: &'static str,
    pub results_title: &'static str,
    pub link_problem: &'static str,
    pub close_notice: &'static str,
    /// Barra de navegación entre calculadoras.
    pub nav_aria: &'static str,
    /// Botón del menú con las demás calculadoras.
    pub nav_more: &'static str,
    pub nav_api: &'static str,
    pub nav_vcf: &'static str,
    /// Pantalla VCF.
    pub base_kind: &'static str,
    pub base_value: &'static str,
    pub use_result: &'static str,
    pub linked_note: &'static str,
    pub vcf_needs_base: &'static str,
    pub vcf_results_title: &'static str,
    /// Desplegable con las densidades a las otras bases.
    pub other_densities: &'static str,
    /// Pantalla de densidad en línea o de densímetro digital.
    pub nav_line: &'static str,
    pub nav_conv: &'static str,
    pub nav_tank: &'static str,
    pub nav_fluids: &'static str,
    pub nav_meter: &'static str,
    pub nav_prover: &'static str,
    pub nav_marine: &'static str,
    pub nav_strapping: &'static str,
    pub nav_recon: &'static str,
    pub nav_htg: &'static str,
    pub nav_truck: &'static str,
    pub nav_evap: &'static str,
    pub nav_orifice: &'static str,
    pub nav_gas: &'static str,
    pub nav_master: &'static str,
    pub nav_stats: &'static str,
    /// Pantalla de inicio del teléfono: título, botón para volver y una línea por tarjeta.
    pub home_title: &'static str,
    pub home_btn: &'static str,
    /// Etiqueta de una calculadora que aún no está activa (app de Android).
    pub soon: &'static str,
    pub home_api: &'static str,
    pub home_vcf: &'static str,
    pub home_line: &'static str,
    pub home_conv: &'static str,
    pub home_tank: &'static str,
    pub home_fluids: &'static str,
    pub home_meter: &'static str,
    pub home_prover: &'static str,
    pub home_marine: &'static str,
    pub home_strapping: &'static str,
    pub home_recon: &'static str,
    pub home_htg: &'static str,
    pub home_truck: &'static str,
    pub home_evap: &'static str,
    pub home_orifice: &'static str,
    pub home_gas: &'static str,
    pub home_master: &'static str,
    pub home_stats: &'static str,
    pub line_title: &'static str,
    pub line_hint: &'static str,
    pub line_kind: &'static str,
    pub line_kind_kgm3: &'static str,
    pub line_kind_dr: &'static str,
    pub line_kind_api: &'static str,
    pub line_value: &'static str,
    pub line_t: &'static str,
    pub line_results_title: &'static str,
    pub line_empty: &'static str,
    pub line_steps_meta: &'static str,
    pub line_ctpl: &'static str,
    pub at_word: &'static str,
    pub and_word: &'static str,
    pub vp_note: &'static str,
    pub meter_title: &'static str,
    pub meter_meta: &'static str,
    pub meter_hint: &'static str,
    pub meter_t: &'static str,
    pub meter_p: &'static str,
    pub meter_density: &'static str,
    pub meter_ctpl: &'static str,
    pub copy_steps: &'static str,
    pub copied: &'static str,
    pub copy_failed: &'static str,
    /// Botones al pie de cada formulario: copiar el enlace con los datos y borrarlos.
    pub copy_link: &'static str,
    pub link_copied: &'static str,
    pub clear_form: &'static str,
    pub cleared: &'static str,
    pub share: &'static str,
    pub share_title: &'static str,
    pub share_data: &'static str,
    /// Volumen en la imagen de «Compartir»: la pantalla no pide su unidad.
    pub share_vol_same: &'static str,
    pub share_vol_own: &'static str,
    pub share_failed: &'static str,
    pub vcf_steps_meta: &'static str,
    pub steps_note: &'static str,
    pub at_meter_prefix: &'static str,
    pub vol_label: &'static str,
    pub negative_pressure: &'static str,
    pub vol_hint: &'static str,
    pub vol_at_label: &'static str,
    pub vol_at_density: &'static str,
    pub vol_at_meter: &'static str,
    pub vol_base: &'static str,
    pub vol_meter: &'static str,
    pub vol_density: &'static str,
    pub density_tp: &'static str,
    pub unrounded_note: &'static str,
    /// Bloque del reporte de ASTM D4052 en Densidad en línea.
    pub d4052_title: &'static str,
    pub d4052_test: &'static str,
    pub d4052_note: &'static str,
    pub gravity_api: &'static str,
    /// Botón del resultado que lleva a la pantalla VCF con ese resultado.
    pub send_to_vcf: &'static str,
    /// Notas de la tabla de MPMS 11.1 en las líneas de cálculo.
    pub table_word: &'static str,
    pub table_no_glass: &'static str,
    pub table_ctl_only: &'static str,
    /// Pasos sin hidrómetro de vidrio.
    pub steps_meta_direct: &'static str,
    pub observed_kgm3: &'static str,
    pub no_hyc_note: &'static str,
    pub rho60_type2: &'static str,
    pub rho60_metric: &'static str,
    pub api_from_rho60: &'static str,
    pub result_bar: &'static str,
    pub see_result: &'static str,
    /// Botón de la barra del resultado que la abre o la pliega.
    pub bar_more: &'static str,
    pub bar_less: &'static str,
    pub empty_hint: &'static str,
    pub t_used: &'static str,
    pub dr60: &'static str,
    pub density_at: &'static str,
    pub vcf_observed: &'static str,
    pub subgroup_mpms: &'static str,
    pub calc: &'static str,
    pub report_rounding: &'static str,
    pub steps_word: &'static str,
    pub type_word: &'static str,
    pub without_hyc: &'static str,
    pub steps_summary: &'static str,
    pub steps_meta: &'static str,
    pub corrected_reading: &'static str,
    pub step1: &'static str,
    pub step2: &'static str,
    pub step3: &'static str,
    pub step4a: &'static str,
    pub step4b: &'static str,
    pub step4c: &'static str,
    pub step5: &'static str,
    pub sec2: &'static str,
    pub sec2_hint: &'static str,
    pub liquid_t: &'static str,
    pub pressure: &'static str,
    pub to_base: &'static str,
    pub vcf_hint: &'static str,
    pub subgroup_word: &'static str,
    pub vcf_rounding: &'static str,
    pub notes_assumptions: &'static str,
    pub notes_scope: &'static str,
    pub notes_scope_android: &'static str,
    /// Abreviatura de densidad relativa (DR en español y portugués, RD en inglés).
    pub rd: &'static str,
}

pub static ES: Tr = Tr {
    page_title: "Calculadora API · Black Dog Solutions",
    title: "Calculadora API",
    header_home: "Medición de hidrocarburos líquidos",
    header_conv: "API MPMS 11.1 y 11.5",
    header_fluids: "API MPMS 11.4.1, 11.3.3 y 11.3.4",
    language: "Idioma",
    help: "Ayuda",
    theme: "Tema",
    theme_system: "Según el dispositivo",
    theme_light: "Claro",
    theme_dark: "Oscuro",
    theme_hint: "Con «Según el dispositivo», la app sigue el modo claro u oscuro del teléfono. Tu elección queda guardada.",
    back: "Volver",
    about: "Notas del cálculo",
    author_title: "Autor",
    news_title: "Novedades",
    author_name: "Willy Corzo Lubo",
    author_role: "Ingeniero químico, líder de medición y fiscalización",
    author_text: "Más de 18 años en hidrocarburos: inspección en terminal de exportación, análisis de laboratorio, fiscalización y transferencia de custodia, con API MPMS, ASTM e ISO/IEC 17025.",
    author_text2: "Máster en Gerencia de Proyectos y desarrollador full stack. Construyo las herramientas que mi trabajo necesita, y esta calculadora es una de ellas.",
    visit_site: "Visitar willycorzo.com",
    language_hint: "Al abrir, la app usa el idioma del dispositivo. Si lo cambias aquí, la app lo recuerda.",
    sec1: "Lectura observada",
    kind: "Tipo de lectura",
    group: "Grupo de producto",
    reading: "Lectura",
    t_initial: "Temp. inicial",
    t_final: "Temp. final",
    same_as_initial: "opcional",
    unit: "Unidad",
    unit_aria: "Unidad de temperatura",
    temps_hint: "Si escribes la temperatura final, se usa el promedio de las dos (D1298 §10).",
    glass_only: "Esta pantalla es ASTM D1298, solo para hidrómetro de vidrio, y el enlace pide un cálculo sin vidrio (sin-vidrio=1): no se calcula. Para un densímetro digital, usa Densidad en línea.",
    corrections: "Correcciones de menisco y/o certificados",
    optional: "opcional",
    meniscus: "Menisco",
    hyd_cert: "Certificado del hidrómetro",
    scale_ref: "Referencia de la escala del hidrómetro",
    scale_hint: "Solo si la escala del hidrómetro está referida a otra temperatura que la de la base (por ejemplo, 20 °C para reportar a 15 °C): la lectura se lleva a la escala de la base con la Ec. 10 (§10.5) antes de la corrección del vidrio. Vacío: la escala es la de la base.",
    scale_step: "Lectura en la escala de la base, Ec. 10 (§10.5)",
    therm_cert: "Certificado del termómetro",
    corr_hint: "Menisco solo para líquidos opacos (D1298 §9, Tabla 1). El menisco y el certificado del hidrómetro se suman a la lectura; el certificado del termómetro se suma a la temperatura observada (D1298 §10). Escribe cada corrección con su signo.",
    results_title: "Resultado a condiciones base",
    link_problem: "Este enlace trae datos que no se pueden usar. Revisa y escribe en el formulario",
    close_notice: "Cerrar aviso",
    result_bar: "Resultado",
    see_result: "Ver el resultado completo",
    bar_more: "Ver más",
    bar_less: "Ver menos",
    empty_hint: "Selecciona el tipo de lectura e ingresa la lectura y la temperatura inicial para ver el resultado.",
    t_used: "Temperatura usada (corregida y promediada)",
    dr60: "Densidad relativa 60/60 °F",
    density_at: "Densidad a",
    vcf_observed: "VCF observado →",
    subgroup_mpms: "Subgrupo MPMS 11.1",
    calc: "Cálculo",
    report_rounding: "Redondeo de reporte: 0,1 °API, 0,0001 DR, 0,1 kg/m³ (D1298 §11).",
    steps_word: "pasos",
    type_word: "Tipo",
    without_hyc: "sin HYC",
    steps_summary: "Pasos del cálculo",
    steps_meta: "D1298 §10, sin redondear",
    corrected_reading: "Lectura corregida",
    step1: "Paso 1: kg/m³ (Ec. 2 o 3)",
    step2: "Paso 2: HYC (Ec. 4, 5 o 6)",
    step3: "Paso 3: kg/m³ × HYC (Ec. 7)",
    step4a: "Paso 4a: DR a MPMS 11.1 (Ec. 8)",
    step4b: "Paso 4b: DR 60/60 °F",
    step4c: "Paso 4c: °API (Ec. 9)",
    step5: "Paso 5: kg/m³ a la base",
    sec2: "Corrección de volumen (VCF)",
    sec2_hint: "Lleva a la base un volumen medido a otra temperatura y presión (MPMS 11.1 Tipos 1 y 1M).",
    liquid_t: "Temperatura del líquido",
    pressure: "Presión manométrica",
    to_base: "Llevar a la base",
    vcf_hint: "Ingresa la temperatura del líquido para ver los factores.",
    subgroup_word: "subgrupo",
    vcf_rounding: "Solo el CTPL se redondea a 5 decimales (§11.1.5.4); CTL y CPL se muestran a 5 decimales como referencia.",
    notes_assumptions: "Supuestos: la lectura de hidrómetro se toma a presión atmosférica (D1298 §10). Las temperaturas se corrigen con el certificado del termómetro y, si la inicial y la final difieren más de 0,05 °C, la norma pide repetir la medición (§9). Las temperaturas en °C se pasan a °F (°F = 1,8·°C + 32) cuando la escala es °API o DR 60/60 °F.",
    notes_scope: "Fuera de alcance: GLP y LGN (MPMS 11.2.4), el cálculo de la cuña o la escora de un buque desde los calados (MPMS 12.1.1 toma la corrección ya leída de sus tablas), y el método continuo de MPMS 12.2. Los tipos 3 y 3M de MPMS 11.1 están en Densidad en línea, con la condición del medidor. Los rangos de MPMS 11.1 son −50 a 150 °C, 0 a 1500 psig y −10 a 100 °API (crudo).",
    notes_scope_android: "En esta app están Gravedad API (ASTM D1298 y MPMS 11.1) y Volumen (VCF, MPMS 11.1); las demás calculadoras están en la versión web. Fuera de alcance: GLP y LGN (MPMS 11.2.4). Los rangos de MPMS 11.1 son −50 a 150 °C, 0 a 1500 psig y −10 a 100 °API (crudo).",
    rd: "DR",
    nav_aria: "Calculadoras",
    nav_more: "Más",
    nav_api: "Gravedad API",
    nav_vcf: "Volumen (VCF)",
    base_kind: "Densidad base",
    base_value: "Valor",
    use_result: "Usar el resultado de Gravedad API",
    linked_note: "Tomada del resultado de Gravedad API. El cálculo usa el valor sin redondear (MPMS 11.1 §11.1.5.4); si la cambias, se usa la que escribas.",
    vcf_needs_base: "Escribe la densidad base, o calcula una lectura en Gravedad API para usar su resultado.",
    vcf_results_title: "Factores de corrección",
    other_densities: "Otras densidades",
    steps_meta_direct: "MPMS 11.1, sin redondear",
    observed_kgm3: "Densidad observada, kg/m³ (D1298 Ec. 2 o 3)",
    no_hyc_note: "Sin hidrómetro de vidrio no se aplica la corrección por dilatación del vidrio (HYC, D1298-24 Ec. 4 a 6): la densidad observada va directo a MPMS 11.1.",
    rho60_type2: "ρ60, kg/m³ (MPMS 11.1 §11.1.6.2, Tipo 2)",
    rho60_metric: "ρ60, kg/m³ (MPMS 11.1 §11.1.3.6)",
    api_from_rho60: "°API desde ρ60 (MPMS 11.1 §11.1.5.1)",
    send_to_vcf: "Calcular VCF con este resultado",
    table_word: "Tabla",
    table_no_glass: "como en MPMS 11.1-2004, sin la corrección del vidrio, que va aparte por D1298 §10",
    table_ctl_only: "para el CTL; la tabla es solo de temperatura y el CPL sale de MPMS 11.1",
    nav_line: "Densidad en línea",
    nav_conv: "Conversiones",
    nav_tank: "Tanque",
    nav_fluids: "Agua y etanol",
    nav_meter: "Medidor",
    nav_prover: "Probador",
    nav_marine: "Medición marina",
    nav_strapping: "Aforo de tanques",
    nav_recon: "Conciliación",
    nav_htg: "Masa por presión",
    nav_truck: "Carga a camión",
    nav_evap: "Evaporación",
    nav_orifice: "Placa de orificio",
    nav_gas: "Gas natural",
    nav_master: "Medidor maestro",
    nav_stats: "Estadística",
    home_title: "Elige el cálculo",
    home_btn: "Inicio",
    soon: "Próximamente",
    home_api: "Lectura de hidrómetro, ASTM D1298",
    home_vcf: "MPMS 11.1, Tipos 1 y 1M",
    home_line: "MPMS 11.1, Tipos 2, 2M, 3 y 3M",
    home_conv: "Unidades, IPTS-68 y masa, MPMS 11.1 y 11.5",
    home_tank: "Tanque en tierra, MPMS 12.1.1",
    home_fluids: "Densidad y CTPL, MPMS 11.4.1, 11.3.3 y 11.3.4",
    home_meter: "Tiquete y repetibilidad, MPMS 12.2",
    home_prover: "Volumen base con agua, MPMS 12.2.4 y 4.9.4",
    home_marine: "VEF y cuña de OBQ y ROB, MPMS 17.9 y 17.4",
    home_strapping: "Recalibración, circunferencias y anillos, MPMS 2.2A",
    home_recon: "Pérdida o ganancia y control, MPMS 23.1",
    home_htg: "Densidad, nivel y masa con sensores, MPMS 16.2",
    home_truck: "Volumen neto y su incertidumbre, MPMS 18.2",
    home_evap: "Pérdida anual en techo fijo, MPMS 19.1",
    home_orifice: "Caudal de gas o líquido, MPMS 14.3",
    home_gas: "Poder calorífico y densidad, MPMS 14.5",
    home_master: "Volumen base de un probador, MPMS 12.2.5",
    home_stats: "Control de factores e incertidumbre, MPMS 13.2 y 13.3",
    line_title: "Densidad en línea o de densímetro digital",
    line_hint: "Lleva a la base una densidad medida por densímetro a su temperatura y presión (MPMS 11.1 Tipos 2 y 2M). Para el densímetro digital de laboratorio (ASTM D4052; en crudo, D5002) deja la presión en 0. No se aplica la corrección del vidrio.",
    line_kind: "Unidad de la medición",
    line_kind_kgm3: "Densidad, kg/m³",
    line_kind_dr: "Densidad relativa",
    line_kind_api: "Gravedad API (°API)",
    line_value: "Densidad medida",
    line_t: "Temperatura de la medición",
    line_results_title: "Densidad a condiciones base",
    line_empty: "Escribe la densidad medida y su temperatura para ver el resultado.",
    line_steps_meta: "MPMS 11.1, sin redondear",
    line_ctpl: "CTPL de la medición a la base",
    at_word: "a",
    and_word: "y",
    vp_note: "Si la presión de vapor de equilibrio del líquido supera la atmosférica, réstala de la presión antes de escribirla, en la misma unidad y como manométrica (MPMS 11.1 §11.1.3.4 y Apéndice G).",
    meter_title: "Condición del medidor",
    meter_meta: "opcional",
    meter_hint: "Para la densidad y el VCF en el medidor (MPMS 11.1 Tipo 3 o 3M). Usa las unidades de arriba y, si aplica, resta la presión de vapor a la temperatura del medidor.",
    meter_t: "Temperatura del medidor",
    meter_p: "Presión del medidor",
    meter_density: "Densidad en el medidor",
    meter_ctpl: "CTPL del medidor a la base",
    copy_steps: "Copiar pasos",
    copied: "Copiado: pégalo en Excel o en un informe",
    copy_failed: "No se pudo copiar en este navegador",
    copy_link: "Copiar enlace",
    link_copied: "Enlace copiado: ábrelo para ver esta pantalla con estos datos",
    clear_form: "Limpiar",
    cleared: "Datos borrados",
    share: "Compartir",
    share_title: "Compartir el cálculo",
    share_data: "Datos",
    share_vol_same: "misma unidad que el volumen medido",
    share_vol_own: "en la unidad en que se midió",
    share_failed: "No se pudo abrir el menú de compartir.",
    vcf_steps_meta: "De la densidad base a t y P",
    steps_note: "Cada paso dice qué se calcula, dónde está en la norma, con qué datos y su resultado sin redondear. Las ecuaciones están en la sección citada.",
    at_meter_prefix: "En el medidor:",
    vol_label: "Volumen medido a t y P (opcional)",
    negative_pressure: "Una presión manométrica negativa se toma como 0, como en los ejemplos de MPMS 11.1-2004.",
    vol_hint: "En cualquier unidad: el resultado sale en la misma.",
    vol_at_label: "El volumen se midió",
    vol_at_density: "con la densidad",
    vol_at_meter: "en el medidor",
    vol_base: "Volumen a la base",
    vol_meter: "Volumen en el medidor",
    vol_density: "Volumen con la densidad",
    density_tp: "Densidad a t y P",
    d4052_title: "Para el informe de ASTM D4052 (§14)",
    d4052_test: "Densidad medida a",
    d4052_note: "Densidad y densidad relativa con cuatro cifras significativas, con su temperatura; °API a 0,1. Para crudo, el método de laboratorio es ASTM D5002.",
    unrounded_note: "Volúmenes y densidades se calculan con el CTPL sin redondear (adenda 2 de MPMS 11.1, §11.1.3.9). Multiplicar a mano por el CTPL mostrado puede dar una diferencia pequeña.",
    gravity_api: "Gravedad API a",
};

pub static EN: Tr = Tr {
    page_title: "API Calculator · Black Dog Solutions",
    title: "API Calculator",
    header_home: "Liquid hydrocarbon measurement",
    header_conv: "API MPMS 11.1 and 11.5",
    header_fluids: "API MPMS 11.4.1, 11.3.3 and 11.3.4",
    language: "Language",
    help: "Help",
    theme: "Theme",
    theme_system: "Same as device",
    theme_light: "Light",
    theme_dark: "Dark",
    theme_hint: "With «Same as device», the app follows the phone's light or dark mode. Your choice is saved.",
    back: "Back",
    about: "Calculation notes",
    author_title: "Author",
    news_title: "What’s new",
    author_name: "Willy Corzo Lubo",
    author_role: "Chemical engineer, measurement and fiscal metering lead",
    author_text: "More than 18 years in hydrocarbons: export terminal inspection, laboratory analysis, fiscal metering and custody transfer, with API MPMS, ASTM and ISO/IEC 17025.",
    author_text2: "Master's degree in Project Management and full-stack developer. I build the tools my work needs, and this calculator is one of them.",
    visit_site: "Visit willycorzo.com",
    language_hint: "On launch the app uses the device language. If you change it here, the app remembers it.",
    sec1: "Observed reading",
    kind: "Reading type",
    group: "Product group",
    reading: "Reading",
    t_initial: "Initial temp.",
    t_final: "Final temp.",
    same_as_initial: "optional",
    unit: "Unit",
    unit_aria: "Temperature unit",
    temps_hint: "If you enter the final temperature, the average of both is used (D1298 §10).",
    glass_only: "This screen is ASTM D1298, for glass hydrometers only, and the link asks for a calculation without glass (sin-vidrio=1): it is not calculated. For a digital density meter, use In-line density.",
    corrections: "Meniscus and/or certificate corrections",
    optional: "optional",
    meniscus: "Meniscus",
    hyd_cert: "Hydrometer certificate",
    scale_ref: "Hydrometer scale reference",
    scale_hint: "Only if the hydrometer scale refers to a temperature other than the base (for example, 20 °C to report at 15 °C): the reading is taken to the base scale with Eq. 10 (§10.5) before the glass correction. Empty: the scale is the base one.",
    scale_step: "Reading on the base scale, Eq. 10 (§10.5)",
    therm_cert: "Thermometer certificate",
    corr_hint: "Meniscus only for opaque liquids (D1298 §9, Table 1). The meniscus and hydrometer certificate corrections are added to the reading; the thermometer certificate correction is added to the observed temperature (D1298 §10). Enter each correction with its sign.",
    results_title: "Result at base conditions",
    link_problem: "This link has data that cannot be used. Check and enter in the form",
    close_notice: "Dismiss",
    result_bar: "Result",
    see_result: "See the full result",
    bar_more: "Show more",
    bar_less: "Show less",
    empty_hint: "Choose the reading type and enter the reading and the initial temperature to see the result.",
    t_used: "Temperature used (corrected and averaged)",
    dr60: "Relative density 60/60 °F",
    density_at: "Density at",
    vcf_observed: "Observed VCF →",
    subgroup_mpms: "MPMS 11.1 subgroup",
    calc: "Calculation",
    report_rounding: "Reporting rounding: 0.1 °API, 0.0001 RD, 0.1 kg/m³ (D1298 §11).",
    steps_word: "steps",
    type_word: "Type",
    without_hyc: "without HYC",
    steps_summary: "Calculation steps",
    steps_meta: "D1298 §10, unrounded",
    corrected_reading: "Corrected reading",
    step1: "Step 1: kg/m³ (Eq. 2 or 3)",
    step2: "Step 2: HYC (Eq. 4, 5 or 6)",
    step3: "Step 3: kg/m³ × HYC (Eq. 7)",
    step4a: "Step 4a: RD for MPMS 11.1 (Eq. 8)",
    step4b: "Step 4b: RD 60/60 °F",
    step4c: "Step 4c: °API (Eq. 9)",
    step5: "Step 5: kg/m³ at base",
    sec2: "Volume correction (VCF)",
    sec2_hint: "Corrects to base a volume measured at another temperature and pressure (MPMS 11.1 Types 1 and 1M).",
    liquid_t: "Liquid temperature",
    pressure: "Gauge pressure",
    to_base: "Correct to base",
    vcf_hint: "Enter the liquid temperature to see the factors.",
    subgroup_word: "subgroup",
    vcf_rounding: "Only CTPL is rounded to 5 decimals (§11.1.5.4); CTL and CPL are shown to 5 decimals for reference.",
    notes_assumptions: "Assumptions: the hydrometer reading is taken at atmospheric pressure (D1298 §10). Temperatures are corrected with the thermometer certificate and, if the initial and final ones differ by more than 0.05 °C, the standard calls for repeating the measurement (§9). Temperatures in °C are converted to °F (°F = 1.8·°C + 32) when the scale is °API or RD 60/60 °F.",
    notes_scope: "Out of scope: LPG and NGL (MPMS 11.2.4), computing a vessel's wedge or list from its drafts (MPMS 12.1.1 takes the correction already read from its tables), and the MPMS 12.2 continuous method. MPMS 11.1 types 3 and 3M are in In-line density, with the meter condition. MPMS 11.1 ranges are −50 to 150 °C, 0 to 1500 psig and −10 to 100 °API (crude oil).",
    notes_scope_android: "This app has API Gravity (ASTM D1298 and MPMS 11.1) and Volume (VCF, MPMS 11.1); the other calculators are in the web version. Out of scope: LPG and NGL (MPMS 11.2.4). MPMS 11.1 ranges are −50 to 150 °C, 0 to 1500 psig and −10 to 100 °API (crude oil).",
    rd: "RD",
    nav_aria: "Calculators",
    nav_more: "More",
    nav_api: "API gravity",
    nav_vcf: "Volume (VCF)",
    base_kind: "Base density",
    base_value: "Value",
    use_result: "Use the API gravity result",
    linked_note: "Taken from the API gravity result. The calculation uses the unrounded value (MPMS 11.1 §11.1.5.4); if you change it, the one you enter is used.",
    vcf_needs_base: "Enter the base density, or calculate a reading in API gravity to use its result.",
    vcf_results_title: "Correction factors",
    other_densities: "Other densities",
    steps_meta_direct: "MPMS 11.1, unrounded",
    observed_kgm3: "Observed density, kg/m³ (D1298 Eq. 2 or 3)",
    no_hyc_note: "Without a glass hydrometer the glass thermal expansion correction (HYC, D1298-24 Eq. 4 to 6) does not apply: the observed density goes straight to MPMS 11.1.",
    rho60_type2: "ρ60, kg/m³ (MPMS 11.1 §11.1.6.2, Type 2)",
    rho60_metric: "ρ60, kg/m³ (MPMS 11.1 §11.1.3.6)",
    api_from_rho60: "°API from ρ60 (MPMS 11.1 §11.1.5.1)",
    send_to_vcf: "Calculate VCF with this result",
    table_word: "Table",
    table_no_glass: "as in MPMS 11.1-2004, without the glass correction, which is applied separately by D1298 §10",
    table_ctl_only: "for CTL; the table covers temperature only and CPL comes from MPMS 11.1",
    nav_line: "In-line density",
    nav_conv: "Conversions",
    nav_tank: "Tank",
    nav_fluids: "Water and ethanol",
    nav_meter: "Meter",
    nav_prover: "Prover",
    nav_marine: "Marine",
    nav_strapping: "Tank strapping",
    nav_recon: "Reconciliation",
    nav_htg: "Mass by pressure",
    nav_truck: "Truck loading",
    nav_evap: "Evaporation",
    nav_orifice: "Orifice meter",
    nav_gas: "Natural gas",
    nav_master: "Master meter",
    nav_stats: "Statistics",
    home_title: "Choose a calculation",
    home_btn: "Home",
    soon: "Coming soon",
    home_api: "Hydrometer reading, ASTM D1298",
    home_vcf: "MPMS 11.1, Types 1 and 1M",
    home_line: "MPMS 11.1, Types 2, 2M, 3 and 3M",
    home_conv: "Units, IPTS-68 and mass, MPMS 11.1 and 11.5",
    home_tank: "Land tank, MPMS 12.1.1",
    home_fluids: "Density and CTPL, MPMS 11.4.1, 11.3.3 and 11.3.4",
    home_meter: "Ticket and repeatability, MPMS 12.2",
    home_prover: "Base volume with water, MPMS 12.2.4, 4.9.4",
    home_marine: "VEF and OBQ/ROB wedge, MPMS 17.9 and 17.4",
    home_strapping: "Recalibration, circumferences and rings, MPMS 2.2A",
    home_recon: "Loss or gain and control, MPMS 23.1",
    home_htg: "Density, level and mass from sensors, MPMS 16.2",
    home_truck: "Net volume and its uncertainty, MPMS 18.2",
    home_evap: "Yearly loss from fixed roofs, MPMS 19.1",
    home_orifice: "Gas or liquid flow, MPMS 14.3",
    home_gas: "Heating value and density, MPMS 14.5",
    home_master: "Base volume of a prover, MPMS 12.2.5",
    home_stats: "Factor control and uncertainty, MPMS 13.2 and 13.3",
    line_title: "In-line or digital meter density",
    line_hint: "Corrects to base a density measured by a density meter at its temperature and pressure (MPMS 11.1 Types 2 and 2M). For a laboratory digital density meter (ASTM D4052; for crude, D5002) leave the pressure at 0. No glass correction is applied.",
    line_kind: "Measurement unit",
    line_kind_kgm3: "Density, kg/m³",
    line_kind_dr: "Relative density",
    line_kind_api: "API gravity (°API)",
    line_value: "Measured density",
    line_t: "Measurement temperature",
    line_results_title: "Density at base conditions",
    line_empty: "Enter the measured density and its temperature to see the result.",
    line_steps_meta: "MPMS 11.1, unrounded",
    line_ctpl: "CTPL from measurement to base",
    at_word: "at",
    and_word: "and",
    vp_note: "If the liquid's equilibrium vapor pressure is above atmospheric, subtract it from the pressure before entering it, in the same unit and as gauge (MPMS 11.1 §11.1.3.4 and Appendix G).",
    meter_title: "Meter condition",
    meter_meta: "optional",
    meter_hint: "For the density and VCF at the meter (MPMS 11.1 Type 3 or 3M). Uses the units above; if it applies, subtract the vapor pressure at the meter temperature.",
    meter_t: "Meter temperature",
    meter_p: "Meter pressure",
    meter_density: "Density at the meter",
    meter_ctpl: "CTPL from meter to base",
    copy_steps: "Copy steps",
    copied: "Copied: paste it into Excel or a report",
    copy_failed: "Could not copy in this browser",
    copy_link: "Copy link",
    link_copied: "Link copied: open it to see this screen with these values",
    clear_form: "Clear",
    cleared: "Values cleared",
    share: "Share",
    share_title: "Share the calculation",
    share_data: "Inputs",
    share_vol_same: "same unit as the measured volume",
    share_vol_own: "in the unit it was measured in",
    share_failed: "Could not open the share menu.",
    vcf_steps_meta: "From base density to t and P",
    steps_note: "Each step says what is calculated, where it is in the standard, with which data, and its unrounded result. The equations are in the cited section.",
    at_meter_prefix: "At the meter:",
    vol_label: "Volume measured at t and P (optional)",
    negative_pressure: "A negative gauge pressure is taken as 0, as in the MPMS 11.1-2004 examples.",
    vol_hint: "Any unit: the result comes out in the same unit.",
    vol_at_label: "The volume was measured",
    vol_at_density: "with the density",
    vol_at_meter: "at the meter",
    vol_base: "Volume at base",
    vol_meter: "Volume at the meter",
    vol_density: "Volume with the density",
    density_tp: "Density at t and P",
    d4052_title: "For the ASTM D4052 report (§14)",
    d4052_test: "Measured density at",
    d4052_note: "Density and relative density to four significant figures, with their temperature; API gravity to 0.1. For crude oil, the laboratory method is ASTM D5002.",
    unrounded_note: "Volumes and densities use the unrounded CTPL (MPMS 11.1 Addendum 2, §11.1.3.9). Multiplying by hand with the CTPL shown can give a small difference.",
    gravity_api: "API gravity at",
};

pub static PT: Tr = Tr {
    page_title: "Calculadora API · Black Dog Solutions",
    title: "Calculadora API",
    header_home: "Medição de hidrocarbonetos líquidos",
    header_conv: "API MPMS 11.1 e 11.5",
    header_fluids: "API MPMS 11.4.1, 11.3.3 e 11.3.4",
    language: "Idioma",
    help: "Ajuda",
    theme: "Tema",
    theme_system: "Igual ao dispositivo",
    theme_light: "Claro",
    theme_dark: "Escuro",
    theme_hint: "Com «Igual ao dispositivo», o app segue o modo claro ou escuro do telefone. Sua escolha fica salva.",
    back: "Voltar",
    about: "Notas do cálculo",
    author_title: "Autor",
    news_title: "Novidades",
    author_name: "Willy Corzo Lubo",
    author_role: "Engenheiro químico, líder de medição e fiscalização",
    author_text: "Mais de 18 anos em hidrocarbonetos: inspeção em terminal de exportação, análise de laboratório, fiscalização e transferência de custódia, com API MPMS, ASTM e ISO/IEC 17025.",
    author_text2: "Mestre em Gerenciamento de Projetos e desenvolvedor full stack. Construo as ferramentas de que meu trabalho precisa, e esta calculadora é uma delas.",
    visit_site: "Visitar willycorzo.com",
    language_hint: "Ao abrir, o app usa o idioma do dispositivo. Se você mudar aqui, o app lembra.",
    sec1: "Leitura observada",
    kind: "Tipo de leitura",
    group: "Grupo de produto",
    reading: "Leitura",
    t_initial: "Temp. inicial",
    t_final: "Temp. final",
    same_as_initial: "opcional",
    unit: "Unidade",
    unit_aria: "Unidade de temperatura",
    temps_hint: "Se informar a temperatura final, usa-se a média das duas (D1298 §10).",
    glass_only: "Esta tela é ASTM D1298, só para densímetro de vidro, e o link pede um cálculo sem vidro (sin-vidrio=1): não se calcula. Para um densímetro digital, use Densidade em linha.",
    corrections: "Correções de menisco e/ou certificados",
    optional: "opcional",
    meniscus: "Menisco",
    hyd_cert: "Certificado do densímetro",
    scale_ref: "Referência da escala do densímetro",
    scale_hint: "Só se a escala do densímetro está referida a outra temperatura que a da base (por exemplo, 20 °C para reportar a 15 °C): a leitura é levada à escala da base com a Eq. 10 (§10.5) antes da correção do vidro. Vazio: a escala é a da base.",
    scale_step: "Leitura na escala da base, Eq. 10 (§10.5)",
    therm_cert: "Certificado do termômetro",
    corr_hint: "Menisco apenas para líquidos opacos (D1298 §9, Tabela 1). O menisco e o certificado do densímetro somam-se à leitura; o certificado do termômetro soma-se à temperatura observada (D1298 §10). Escreva cada correção com o seu sinal.",
    results_title: "Resultado nas condições base",
    link_problem: "Este link traz dados que não podem ser usados. Confira e digite no formulário",
    close_notice: "Fechar aviso",
    result_bar: "Resultado",
    see_result: "Ver o resultado completo",
    bar_more: "Ver mais",
    bar_less: "Ver menos",
    empty_hint: "Escolha o tipo de leitura e informe a leitura e a temperatura inicial para ver o resultado.",
    t_used: "Temperatura usada (corrigida e com média)",
    dr60: "Densidade relativa 60/60 °F",
    density_at: "Densidade a",
    vcf_observed: "VCF observado →",
    subgroup_mpms: "Subgrupo MPMS 11.1",
    calc: "Cálculo",
    report_rounding: "Arredondamento do relatório: 0,1 °API, 0,0001 DR, 0,1 kg/m³ (D1298 §11).",
    steps_word: "passos",
    type_word: "Tipo",
    without_hyc: "sem HYC",
    steps_summary: "Passos do cálculo",
    steps_meta: "D1298 §10, sem arredondar",
    corrected_reading: "Leitura corrigida",
    step1: "Passo 1: kg/m³ (Eq. 2 ou 3)",
    step2: "Passo 2: HYC (Eq. 4, 5 ou 6)",
    step3: "Passo 3: kg/m³ × HYC (Eq. 7)",
    step4a: "Passo 4a: DR para a MPMS 11.1 (Eq. 8)",
    step4b: "Passo 4b: DR 60/60 °F",
    step4c: "Passo 4c: °API (Eq. 9)",
    step5: "Passo 5: kg/m³ na base",
    sec2: "Correção de volume (VCF)",
    sec2_hint: "Leva à base um volume medido a outra temperatura e pressão (MPMS 11.1 Tipos 1 e 1M).",
    liquid_t: "Temperatura do líquido",
    pressure: "Pressão manométrica",
    to_base: "Corrigir para a base",
    vcf_hint: "Informe a temperatura do líquido para ver os fatores.",
    subgroup_word: "subgrupo",
    vcf_rounding: "Apenas o CTPL é arredondado a 5 casas decimais (§11.1.5.4); CTL e CPL são mostrados com 5 casas como referência.",
    notes_assumptions: "Premissas: a leitura do densímetro é feita à pressão atmosférica (D1298 §10). As temperaturas são corrigidas com o certificado do termômetro e, se a inicial e a final diferirem mais de 0,05 °C, a norma pede repetir a medição (§9). As temperaturas em °C são convertidas para °F (°F = 1,8·°C + 32) quando a escala é °API ou DR 60/60 °F.",
    notes_scope: "Fora do escopo: GLP e LGN (MPMS 11.2.4), o cálculo da cunha ou da banda de um navio a partir dos calados (a MPMS 12.1.1 toma a correção já lida das suas tabelas), e o método contínuo da MPMS 12.2. Os tipos 3 e 3M da MPMS 11.1 estão em Densidade em linha, com a condição do medidor. As faixas da MPMS 11.1 são −50 a 150 °C, 0 a 1500 psig e −10 a 100 °API (petróleo bruto).",
    notes_scope_android: "Este app tem Gravidade API (ASTM D1298 e MPMS 11.1) e Volume (VCF, MPMS 11.1); as demais calculadoras estão na versão web. Fora do escopo: GLP e LGN (MPMS 11.2.4). As faixas da MPMS 11.1 são −50 a 150 °C, 0 a 1500 psig e −10 a 100 °API (petróleo bruto).",
    rd: "DR",
    nav_aria: "Calculadoras",
    nav_more: "Mais",
    nav_api: "Gravidade API",
    nav_vcf: "Volume (VCF)",
    base_kind: "Densidade base",
    base_value: "Valor",
    use_result: "Usar o resultado de Gravidade API",
    linked_note: "Tirada do resultado de Gravidade API. O cálculo usa o valor sem arredondar (MPMS 11.1 §11.1.5.4); se você a mudar, usa-se a que você digitar.",
    vcf_needs_base: "Informe a densidade base, ou calcule uma leitura em Gravidade API para usar o resultado.",
    vcf_results_title: "Fatores de correção",
    other_densities: "Outras densidades",
    steps_meta_direct: "MPMS 11.1, sem arredondar",
    observed_kgm3: "Densidade observada, kg/m³ (D1298 Eq. 2 ou 3)",
    no_hyc_note: "Sem densímetro de vidro não se aplica a correção pela dilatação do vidro (HYC, D1298-24 Eq. 4 a 6): a densidade observada vai direto à MPMS 11.1.",
    rho60_type2: "ρ60, kg/m³ (MPMS 11.1 §11.1.6.2, Tipo 2)",
    rho60_metric: "ρ60, kg/m³ (MPMS 11.1 §11.1.3.6)",
    api_from_rho60: "°API a partir de ρ60 (MPMS 11.1 §11.1.5.1)",
    send_to_vcf: "Calcular VCF com este resultado",
    table_word: "Tabela",
    table_no_glass: "como na MPMS 11.1-2004, sem a correção do vidro, aplicada à parte pela D1298 §10",
    table_ctl_only: "para o CTL; a tabela é só de temperatura e o CPL vem da MPMS 11.1",
    nav_line: "Densidade em linha",
    nav_conv: "Conversões",
    nav_tank: "Tanque",
    nav_fluids: "Água e etanol",
    nav_meter: "Medidor",
    nav_prover: "Provador",
    nav_marine: "Medição marítima",
    nav_strapping: "Arqueação de tanques",
    nav_recon: "Conciliação",
    nav_htg: "Massa por pressão",
    nav_truck: "Carga em caminhão",
    nav_evap: "Evaporação",
    nav_orifice: "Placa de orifício",
    nav_gas: "Gás natural",
    nav_master: "Medidor mestre",
    nav_stats: "Estatística",
    home_title: "Escolha o cálculo",
    home_btn: "Início",
    soon: "Em breve",
    home_api: "Leitura de densímetro, ASTM D1298",
    home_vcf: "MPMS 11.1, Tipos 1 e 1M",
    home_line: "MPMS 11.1, Tipos 2, 2M, 3 e 3M",
    home_conv: "Unidades, IPTS-68 e massa, MPMS 11.1 e 11.5",
    home_tank: "Tanque em terra, MPMS 12.1.1",
    home_fluids: "Densidade e CTPL, MPMS 11.4.1, 11.3.3 e 11.3.4",
    home_meter: "Tíquete e repetibilidade, MPMS 12.2",
    home_prover: "Volume base com água, MPMS 12.2.4 e 4.9.4",
    home_marine: "VEF e cunha de OBQ e ROB, MPMS 17.9 e 17.4",
    home_strapping: "Recalibração, circunferências e anéis, MPMS 2.2A",
    home_recon: "Perda ou ganho e controle, MPMS 23.1",
    home_htg: "Densidade, nível e massa com sensores, MPMS 16.2",
    home_truck: "Volume líquido e a sua incerteza, MPMS 18.2",
    home_evap: "Perda anual em teto fixo, MPMS 19.1",
    home_orifice: "Vazão de gás ou líquido, MPMS 14.3",
    home_gas: "Poder calorífico e densidade, MPMS 14.5",
    home_master: "Volume base de um provador, MPMS 12.2.5",
    home_stats: "Controle de fatores e incerteza, MPMS 13.2 e 13.3",
    line_title: "Densidade em linha ou de densímetro digital",
    line_hint: "Leva à base uma densidade medida por densímetro na sua temperatura e pressão (MPMS 11.1 Tipos 2 e 2M). Para o densímetro digital de laboratório (ASTM D4052; em petróleo, D5002) deixe a pressão em 0. Não se aplica a correção do vidro.",
    line_kind: "Unidade da medição",
    line_kind_kgm3: "Densidade, kg/m³",
    line_kind_dr: "Densidade relativa",
    line_kind_api: "Grau API (°API)",
    line_value: "Densidade medida",
    line_t: "Temperatura da medição",
    line_results_title: "Densidade nas condições base",
    line_empty: "Informe a densidade medida e a sua temperatura para ver o resultado.",
    line_steps_meta: "MPMS 11.1, sem arredondar",
    line_ctpl: "CTPL da medição à base",
    at_word: "a",
    and_word: "e",
    vp_note: "Se a pressão de vapor de equilíbrio do líquido for maior que a atmosférica, subtraia-a da pressão antes de digitá-la, na mesma unidade e como manométrica (MPMS 11.1 §11.1.3.4 e Apêndice G).",
    meter_title: "Condição do medidor",
    meter_meta: "opcional",
    meter_hint: "Para a densidade e o VCF no medidor (MPMS 11.1 Tipo 3 ou 3M). Usa as unidades acima e, se aplicável, subtraia a pressão de vapor na temperatura do medidor.",
    meter_t: "Temperatura do medidor",
    meter_p: "Pressão do medidor",
    meter_density: "Densidade no medidor",
    meter_ctpl: "CTPL do medidor à base",
    copy_steps: "Copiar passos",
    copied: "Copiado: cole no Excel ou num relatório",
    copy_failed: "Não foi possível copiar neste navegador",
    copy_link: "Copiar link",
    link_copied: "Link copiado: abra-o para ver esta tela com estes dados",
    clear_form: "Limpar",
    cleared: "Dados apagados",
    share: "Compartilhar",
    share_title: "Compartilhar o cálculo",
    share_data: "Dados",
    share_vol_same: "mesma unidade do volume medido",
    share_vol_own: "na unidade em que foi medido",
    share_failed: "Não foi possível abrir o menu de compartilhar.",
    vcf_steps_meta: "Da densidade base a t e P",
    steps_note: "Cada passo diz o que se calcula, onde está na norma, com quais dados e seu resultado sem arredondar. As equações estão na seção citada.",
    at_meter_prefix: "No medidor:",
    vol_label: "Volume medido a t e P (opcional)",
    negative_pressure: "Uma pressão manométrica negativa é tomada como 0, como nos exemplos da MPMS 11.1-2004.",
    vol_hint: "Em qualquer unidade: o resultado sai na mesma.",
    vol_at_label: "O volume foi medido",
    vol_at_density: "com a densidade",
    vol_at_meter: "no medidor",
    vol_base: "Volume na base",
    vol_meter: "Volume no medidor",
    vol_density: "Volume com a densidade",
    density_tp: "Densidade a t e P",
    d4052_title: "Para o relatório da ASTM D4052 (§14)",
    d4052_test: "Densidade medida a",
    d4052_note: "Densidade e densidade relativa com quatro algarismos significativos, com sua temperatura; °API com 0,1. Para petróleo, o método de laboratório é a ASTM D5002.",
    unrounded_note: "Volumes e densidades usam o CTPL sem arredondar (adenda 2 da MPMS 11.1, §11.1.3.9). Multiplicar à mão pelo CTPL mostrado pode dar uma pequena diferença.",
    gravity_api: "Grau API a",
};

pub fn kind_label(lang: Lang, k: ReadingKind) -> &'static str {
    // Cortos para que quepan junto al grupo; la DR es siempre 60/60 °F (va en «Lectura»).
    match (lang, k) {
        (Lang::Es, ReadingKind::Api) => "Gravedad API (°API)",
        (Lang::Es, ReadingKind::RelativeDensity) => "Densidad relativa",
        (Lang::Es, ReadingKind::Density15) => "kg/m³ (referencia 15 °C)",
        (Lang::Es, ReadingKind::Density20) => "kg/m³ (referencia 20 °C)",
        (Lang::En, ReadingKind::Api) => "API gravity (°API)",
        (Lang::En, ReadingKind::RelativeDensity) => "Relative density",
        (Lang::En, ReadingKind::Density15) => "kg/m³ (15 °C reference)",
        (Lang::En, ReadingKind::Density20) => "kg/m³ (20 °C reference)",
        (Lang::Pt, ReadingKind::Api) => "Grau API (°API)",
        (Lang::Pt, ReadingKind::RelativeDensity) => "Densidade relativa",
        (Lang::Pt, ReadingKind::Density15) => "kg/m³ (referência 15 °C)",
        (Lang::Pt, ReadingKind::Density20) => "kg/m³ (referência 20 °C)",
    }
}

pub fn group_label(lang: Lang, g: Group) -> &'static str {
    match (lang, g) {
        (Lang::Es, _) => g.label(),
        (Lang::En, Group::Crude) => "Crude oil (Tables A)",
        (Lang::En, Group::Product) => "Refined products (Tables B)",
        (Lang::En, Group::Lubricant) => "Lubricating oils (Tables D)",
        (Lang::Pt, Group::Crude) => "Petróleo bruto (tabelas A)",
        (Lang::Pt, Group::Product) => "Produtos refinados (tabelas B)",
        (Lang::Pt, Group::Lubricant) => "Óleos lubrificantes (tabelas D)",
    }
}

/// Grupo en los desplegables: con la tabla de MPMS 11.1 que corresponde al cálculo que se
/// está haciendo (p. ej. "Crudo (tabla 6A)"), o solo el nombre del grupo si la combinación no
/// corresponde a una tabla (con presión, o kg/m³ a 60 °F).
pub fn group_option(lang: Lang, g: Group, table: Option<&str>) -> String {
    let name = match (lang, g) {
        (Lang::Es, Group::Crude) => "Crudo",
        (Lang::Es, Group::Product) => "Productos",
        (Lang::Es, Group::Lubricant) => "Lubricantes",
        (Lang::En, Group::Crude) => "Crude",
        (Lang::En, Group::Product) => "Products",
        (Lang::En, Group::Lubricant) => "Lubricants",
        (Lang::Pt, Group::Crude) => "Petróleo",
        (Lang::Pt, Group::Product) => "Produtos",
        (Lang::Pt, Group::Lubricant) => "Lubrificantes",
    };
    // Sin tabla para la combinación, solo el nombre del grupo.
    let Some(tb) = table else {
        return name.to_string();
    };
    let word = match lang {
        Lang::Es => "tabla",
        Lang::En => "Table",
        Lang::Pt => "tabela",
    };
    format!("{name} ({word} {tb})")
}

/// Nombre de cada densidad base del VCF.
pub fn base_kind_label(lang: Lang, k: BaseKind) -> &'static str {
    match (lang, k) {
        (Lang::Es, BaseKind::Api60) => "°API a 60 °F",
        (Lang::Es, BaseKind::Rd60) => "DR 60/60 °F",
        (Lang::Es, BaseKind::D60) => "kg/m³ a 60 °F",
        (Lang::Es, BaseKind::D15) => "kg/m³ a 15 °C",
        (Lang::Es, BaseKind::D20) => "kg/m³ a 20 °C",
        (Lang::En, BaseKind::Api60) => "°API at 60 °F",
        (Lang::En, BaseKind::Rd60) => "RD 60/60 °F",
        (Lang::En, BaseKind::D60) => "kg/m³ at 60 °F",
        (Lang::En, BaseKind::D15) => "kg/m³ at 15 °C",
        (Lang::En, BaseKind::D20) => "kg/m³ at 20 °C",
        (Lang::Pt, BaseKind::Api60) => "°API a 60 °F",
        (Lang::Pt, BaseKind::Rd60) => "DR 60/60 °F",
        (Lang::Pt, BaseKind::D60) => "kg/m³ a 60 °F",
        (Lang::Pt, BaseKind::D15) => "kg/m³ a 15 °C",
        (Lang::Pt, BaseKind::D20) => "kg/m³ a 20 °C",
    }
}

pub fn subgroup_label(lang: Lang, s: Subgroup) -> &'static str {
    match (lang, s) {
        (Lang::Es, _) => s.label(),
        (Lang::En, Subgroup::Crude) => "crude oil",
        (Lang::En, Subgroup::Gasoline) => "gasolines",
        (Lang::En, Subgroup::Transition) => "transition zone",
        (Lang::En, Subgroup::Jet) => "jet / kerosene",
        (Lang::En, Subgroup::FuelOil) => "fuel oil / diesel",
        (Lang::En, Subgroup::Lubricant) => "lubricants",
        (Lang::En, Subgroup::Special) => "special application (given α60)",
        (Lang::Pt, Subgroup::Crude) => "petróleo bruto",
        (Lang::Pt, Subgroup::Gasoline) => "gasolinas",
        (Lang::Pt, Subgroup::Transition) => "zona de transição",
        (Lang::Pt, Subgroup::Jet) => "jet / querosene",
        (Lang::Pt, Subgroup::FuelOil) => "óleo combustível / diesel",
        (Lang::Pt, Subgroup::Lubricant) => "lubrificantes",
        (Lang::Pt, Subgroup::Special) => "aplicação especial (α60 dado)",
    }
}

/// Cuántas correcciones hay cargadas, como frase completa en el idioma («2 aplicadas»).
pub fn applied(lang: Lang, count: usize) -> String {
    match (lang, count) {
        (Lang::Es, 1) => "1 aplicada".to_string(),
        (Lang::Es, c) => format!("{c} aplicadas"),
        (Lang::En, c) => format!("{c} applied"),
        (Lang::Pt, 1) => "1 aplicada".to_string(),
        (Lang::Pt, c) => format!("{c} aplicadas"),
    }
}

/// Aviso de una referencia de escala que no es 15 °C, 60 °F ni 20 °C.
pub fn scale_warning(lang: Lang, x: f64) -> String {
    let x = n(lang, format!("{x}"));
    match lang {
        Lang::Es => format!(
            "Escala referida a {x} °C: lo usual es 15 °C, 15,56 °C (60 °F) o 20 °C. Revisa que esté en °C; no es un límite de la norma (D1298 §10.5)."
        ),
        Lang::En => format!(
            "Scale referred to {x} °C: 15 °C, 15.56 °C (60 °F) or 20 °C is usual. Check that it is in °C; this is not a limit of the standard (D1298 §10.5)."
        ),
        Lang::Pt => format!(
            "Escala referida a {x} °C: o usual é 15 °C, 15,56 °C (60 °F) ou 20 °C. Confira se está em °C; não é um limite da norma (D1298 §10.5)."
        ),
    }
}

/// Aviso del menisco con el signo contrario o varias veces mayor que la Tabla 1 de D1298.
pub fn meniscus_warning(lang: Lang, k: ReadingKind) -> String {
    let table = match (k, lang) {
        (ReadingKind::Api, _) => "−0,1 °API".to_string(),
        (ReadingKind::RelativeDensity, Lang::Es) => "+0,0003 a +0,0014".into(),
        (ReadingKind::RelativeDensity, Lang::En) => "+0,0003 to +0,0014".into(),
        (ReadingKind::RelativeDensity, Lang::Pt) => "+0,0003 a +0,0014".into(),
        (_, Lang::En) => "+0,3 to +1,4 kg/m³".into(),
        _ => "+0,3 a +1,4 kg/m³".into(),
    };
    match lang {
        Lang::Es => format!(
            "Lo usual para el menisco es {table}: revisa el signo y el valor. No es un límite de la norma (D1298 Tabla 1)."
        ),
        Lang::En => format!(
            "The usual meniscus correction is {}: check the sign and the value. This is not a limit of the standard (D1298 Table 1).",
            table.replace(',', ".")
        ),
        Lang::Pt => format!(
            "O usual para o menisco é {table}: confira o sinal e o valor. Não é um limite da norma (D1298 Tabela 1)."
        ),
    }
}

/// Aviso cuando la temperatura inicial y la final difieren más de 0,05 °C.
pub fn spread_warning(lang: Lang, d: f64) -> String {
    let d = n(lang, format!("{d:.2}"));
    match lang {
        Lang::Es => format!(
            "La temperatura inicial y la final difieren {d} °C, más de 0,05 °C. D1298 §9 pide repetir la medición: vuelve a leer las dos temperaturas cuando la muestra esté estable."
        ),
        Lang::En => format!(
            "The initial and final temperatures differ by {d} °C, more than 0.05 °C. D1298 §9 calls for repeating the measurement: read both temperatures again once the sample is stable."
        ),
        Lang::Pt => format!(
            "As temperaturas inicial e final diferem {d} °C, mais de 0,05 °C. A D1298 §9 pede repetir a medição: leia as duas temperaturas de novo quando a amostra estiver estável."
        ),
    }
}

/// Texto de un error del formulario o de la norma.
pub fn error_text(lang: Lang, e: &FormError) -> String {
    match (lang, e) {
        (Lang::Es, FormError::MissingReading) => "Escribe la lectura observada.".into(),
        (Lang::En, FormError::MissingReading) => "Enter the observed reading.".into(),
        (Lang::Pt, FormError::MissingReading) => "Informe a leitura observada.".into(),
        (Lang::Es, FormError::MissingInitialTemp) => "Escribe la temperatura inicial.".into(),
        (Lang::En, FormError::MissingInitialTemp) => "Enter the initial temperature.".into(),
        (Lang::Pt, FormError::MissingInitialTemp) => "Informe a temperatura inicial.".into(),
        (Lang::Es, FormError::MissingLiquidTemp) => "Escribe la temperatura del líquido.".into(),
        (Lang::En, FormError::MissingLiquidTemp) => "Enter the liquid temperature.".into(),
        (Lang::Pt, FormError::MissingLiquidTemp) => "Informe a temperatura do líquido.".into(),
        (Lang::Es, FormError::MissingMeasuredDensity) => "Escribe la densidad medida.".into(),
        (Lang::En, FormError::MissingMeasuredDensity) => "Enter the measured density.".into(),
        (Lang::Pt, FormError::MissingMeasuredDensity) => "Informe a densidade medida.".into(),
        (Lang::Es, FormError::MissingMeasuredTemp) => {
            "Escribe la temperatura de la medición.".into()
        }
        (Lang::En, FormError::MissingMeasuredTemp) => "Enter the measurement temperature.".into(),
        (Lang::Pt, FormError::MissingMeasuredTemp) => "Informe a temperatura da medição.".into(),
        (Lang::Es, FormError::MissingMeterTemp) => {
            "Escribe la temperatura del medidor para usar su presión.".into()
        }
        (Lang::En, FormError::MissingMeterTemp) => {
            "Enter the meter temperature to use its pressure.".into()
        }
        (Lang::Pt, FormError::MissingMeterTemp) => {
            "Informe a temperatura do medidor para usar a sua pressão.".into()
        }
        (Lang::Es, FormError::MissingBaseDensity) => ES.vcf_needs_base.into(),
        (Lang::En, FormError::MissingBaseDensity) => EN.vcf_needs_base.into(),
        (Lang::Pt, FormError::MissingBaseDensity) => PT.vcf_needs_base.into(),
        (Lang::Es, FormError::NegativeVolume) => "El volumen no puede ser negativo.".into(),
        (Lang::En, FormError::NegativeVolume) => "The volume cannot be negative.".into(),
        (Lang::Pt, FormError::NegativeVolume) => "O volume não pode ser negativo.".into(),
        (Lang::Es, FormError::NotANumber(s)) => {
            format!("«{s}» no es un número. Escríbelo solo con cifras, con coma o punto decimal.")
        }
        (Lang::En, FormError::NotANumber(s)) => {
            format!("“{s}” is not a number. Use digits only, with a decimal point or comma.")
        }
        (Lang::Pt, FormError::NotANumber(s)) => {
            format!("“{s}” não é um número. Use só algarismos, com vírgula ou ponto decimal.")
        }
        (_, FormError::Range(r)) => range_text(lang, &r.0),
    }
}

/// Resultado que no cumplió el criterio de §11.1.6.2 en 15 iteraciones: por qué, y que sirve.
/// Pasa con ρ60 en el límite del grupo (recortada, a menos de 0,001 kg/m³) o junto a la frontera
/// entre dos subgrupos de productos (nota del paso 6).
pub fn not_converged(lang: Lang, group: Group, rho60: f64) -> String {
    if group.is_rho60_limit(rho60) {
        let limit = n(lang, format!("{rho60:.1}"));
        return match lang {
            Lang::Es => format!(
                "La densidad está en el límite del grupo: a 60 °F se toma {limit} kg/m³ (MPMS 11.1 §11.1.2.3)."
            ),
            Lang::En => format!(
                "The density is at the group limit: {limit} kg/m³ is used at 60 °F (MPMS 11.1 §11.1.2.3)."
            ),
            Lang::Pt => format!(
                "A densidade está no limite do grupo: a 60 °F usa-se {limit} kg/m³ (MPMS 11.1 §11.1.2.3)."
            ),
        };
    }
    match lang {
        Lang::Es => "La iteración no convergió en 15 pasos por estar junto a la frontera entre dos subgrupos; el resultado sirve, dentro de la tolerancia (MPMS 11.1 §11.1.6.2, paso 6).",
        Lang::En => "The iteration did not converge in 15 steps because it is next to the boundary between two subgroups; the result is usable, within tolerance (MPMS 11.1 §11.1.6.2, step 6).",
        Lang::Pt => "A iteração não convergiu em 15 passos por estar junto à fronteira entre dois subgrupos; o resultado serve, dentro da tolerância (MPMS 11.1 §11.1.6.2, passo 6).",
    }
    .to_string()
}

/// Aviso al lado de una cantidad que se puede leer con separador de miles («435,218»): dice
/// cómo se leyó, para que un volumen mil veces menor no pase callado.
pub fn qty_hint(lang: Lang, s: &str) -> Option<String> {
    if !crate::form::ambiguous_thousands(s) {
        return None;
    }
    let x = crate::form::parse_num(s)?;
    let read = n(lang, format!("{x}"));
    Some(match lang {
        Lang::Es => {
            format!("Se lee como {read}, con decimales. Si son miles, escríbelo sin separador.")
        }
        Lang::En => format!(
            "Read as {read}, with decimals. If it is thousands, write it without a separator."
        ),
        Lang::Pt => {
            format!("Lido como {read}, com decimais. Se forem milhares, escreva sem separador.")
        }
    })
}

/// Como [`qty_hint`], para un cuadro con varios números o renglones: dice cuál se puede leer con
/// separador de miles (el primero) y cómo se leyó.
pub fn qty_hint_any(lang: Lang, s: &str) -> Option<String> {
    let mut parts = s
        .split(|c: char| c.is_whitespace() || c == ';')
        .filter(|t| !t.is_empty());
    let many = parts.clone().count() > 1;
    let t = parts.find(|t| crate::form::ambiguous_thousands(t))?;
    let hint = qty_hint(lang, t)?;
    Some(if many {
        format!("«{t}»: {hint}")
    } else {
        hint
    })
}

fn range_text(lang: Lang, e: &RangeError) -> String {
    // El valor fuera de rango, con 4 decimales a lo más (antes salía con hasta 13).
    let num = |x: f64| {
        let s = format!("{x:.4}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        n(lang, s)
    };
    let (prefix, step) = match lang {
        Lang::Es => ("Fuera de rango de MPMS 11.1-2004", "paso"),
        Lang::En => ("Out of MPMS 11.1-2004 range", "step"),
        Lang::Pt => ("Fora da faixa da MPMS 11.1-2004", "passo"),
    };
    // Qué falló (con el valor) y qué revisar para seguir.
    let (detail, check) = match e {
        RangeError::MissingValue => (
            match lang {
                Lang::Es => "falta un valor numérico".to_string(),
                Lang::En => "a numeric value is missing".to_string(),
                Lang::Pt => "falta um valor numérico".to_string(),
            },
            Check::AllFields,
        ),
        RangeError::InvalidReading => (
            match lang {
                Lang::Es => "lectura no válida".to_string(),
                Lang::En => "invalid reading".to_string(),
                Lang::Pt => "leitura inválida".to_string(),
            },
            Check::Reading,
        ),
        RangeError::Rho60Group { rho60, group } => {
            let r = n(lang, format!("{rho60:.4}"));
            let g = group_label(lang, *group);
            (
                match lang {
                    Lang::Es => format!("ρ60 {r} kg/m³ fuera del rango del grupo {g}"),
                    Lang::En => format!("ρ60 {r} kg/m³ outside the range of group {g}"),
                    Lang::Pt => format!("ρ60 {r} kg/m³ fora da faixa do grupo {g}"),
                },
                Check::ReadingAndGroup,
            )
        }
        RangeError::Temperature { t_f } => {
            let t = num(*t_f);
            (
                match lang {
                    Lang::Es => format!(
                        "t = {t} °F fuera de −58 a 302 °F (−50 a 150 °C), §11.1.6.1 {step} 1"
                    ),
                    Lang::En => format!(
                        "t = {t} °F outside −58 to 302 °F (−50 to 150 °C), §11.1.6.1 {step} 1"
                    ),
                    Lang::Pt => format!(
                        "t = {t} °F fora de −58 a 302 °F (−50 a 150 °C), §11.1.6.1 {step} 1"
                    ),
                },
                Check::Temperature,
            )
        }
        RangeError::Pressure { p_psig } => {
            let p = n(lang, format!("{p_psig:.1}"));
            (
                match lang {
                    Lang::Es => format!("P = {p} psig mayor que 1500 psig, §11.1.6.1 {step} 1"),
                    Lang::En => format!("P = {p} psig above 1500 psig, §11.1.6.1 {step} 1"),
                    Lang::Pt => format!("P = {p} psig acima de 1500 psig, §11.1.6.1 {step} 1"),
                },
                Check::Pressure,
            )
        }
        RangeError::ObservedDensity { rho, lo, hi } => {
            let (r, lo, hi) = (num(*rho), num(*lo), num(*hi));
            (
                match lang {
                    Lang::Es => format!(
                        "densidad observada {r} kg/m³ fuera de {lo}–{hi} kg/m³ (§11.1.6.2 {step} 1)"
                    ),
                    Lang::En => format!(
                        "observed density {r} kg/m³ outside {lo}–{hi} kg/m³ (§11.1.6.2 {step} 1)"
                    ),
                    Lang::Pt => format!(
                        "densidade observada {r} kg/m³ fora de {lo}–{hi} kg/m³ (§11.1.6.2 {step} 1)"
                    ),
                },
                Check::ReadingAndGroup,
            )
        }
        RangeError::Alpha60 => (
            match lang {
                Lang::Es => "α60 fuera de 230×10⁻⁶ a 930×10⁻⁶ 1/°F".to_string(),
                Lang::En => "α60 outside 230×10⁻⁶ to 930×10⁻⁶ 1/°F".to_string(),
                Lang::Pt => "α60 fora de 230×10⁻⁶ a 930×10⁻⁶ 1/°F".to_string(),
            },
            Check::Reading,
        ),
        RangeError::Rho60Limit { limit, group } => {
            let l = num(*limit);
            let g = group_label(lang, *group);
            (
                match lang {
                    Lang::Es => format!(
                        "la densidad a 60 °F quedaría fuera del rango del grupo {g} (límite {l} kg/m³, API MPMS 11.1 §11.1.6.2)"
                    ),
                    Lang::En => format!(
                        "the density at 60 °F would fall outside the range of group {g} (limit {l} kg/m³, API MPMS 11.1 §11.1.6.2)"
                    ),
                    Lang::Pt => format!(
                        "a densidade a 60 °F ficaria fora da faixa do grupo {g} (limite {l} kg/m³, API MPMS 11.1 §11.1.6.2)"
                    ),
                },
                Check::ReadingAndGroup,
            )
        }
        RangeError::Rho60 { rho } => {
            let r = num(*rho);
            (
                match lang {
                    Lang::Es => format!("ρ60 = {r} kg/m³ fuera de rango"),
                    Lang::En => format!("ρ60 = {r} kg/m³ out of range"),
                    Lang::Pt => format!("ρ60 = {r} kg/m³ fora da faixa"),
                },
                Check::ReadingAndGroup,
            )
        }
    };
    // La sección de MPMS 11.1 que pone el límite (api_core::norm), si el texto no la nombra.
    let detail = match e.cite() {
        Some(c) if !detail.contains('§') => {
            let section = crate::modules::localize_cite(lang, c.section);
            format!("{detail}, {section}")
        }
        _ => detail,
    };
    format!("{prefix}: {detail}. {}", check_text(lang, check))
}

/// Qué conviene revisar después de un error de rango.
#[derive(Clone, Copy)]
enum Check {
    AllFields,
    Reading,
    ReadingAndGroup,
    Temperature,
    Pressure,
}

fn check_text(lang: Lang, c: Check) -> &'static str {
    match (lang, c) {
        (Lang::Es, Check::AllFields) => "Revisa que cada campo tenga un número.",
        (Lang::Es, Check::Reading) => "Revisa la lectura y sus correcciones.",
        (Lang::Es, Check::ReadingAndGroup) => {
            "Revisa la lectura, la unidad y el grupo de producto."
        }
        (Lang::Es, Check::Temperature) => "Revisa la temperatura y su unidad.",
        (Lang::Es, Check::Pressure) => "Revisa la presión y su unidad.",
        (Lang::En, Check::AllFields) => "Check that every field has a number.",
        (Lang::En, Check::Reading) => "Check the reading and its corrections.",
        (Lang::En, Check::ReadingAndGroup) => "Check the reading, its unit and the product group.",
        (Lang::En, Check::Temperature) => "Check the temperature and its unit.",
        (Lang::En, Check::Pressure) => "Check the pressure and its unit.",
        (Lang::Pt, Check::AllFields) => "Confira se cada campo tem um número.",
        (Lang::Pt, Check::Reading) => "Confira a leitura e as suas correções.",
        (Lang::Pt, Check::ReadingAndGroup) => "Confira a leitura, a unidade e o grupo de produto.",
        (Lang::Pt, Check::Temperature) => "Confira a temperatura e a sua unidade.",
        (Lang::Pt, Check::Pressure) => "Confira a pressão e a sua unidade.",
    }
}

/// Aviso de zona de datos del CTL (MPMS 11.1-2004 §11.1.2.3). `None` dentro de los datos.
pub fn ctl_zone_text(lang: Lang, z: api_core::zones::CtlZone) -> Option<&'static str> {
    use api_core::zones::CtlZone::*;
    Some(match (lang, z) {
        (_, Original) => return None,
        (Lang::Es, Extension1980) => {
            "Esta densidad y temperatura están fuera de los datos de 1980: el CTL sale de la extensión de 1980, sin datos medidos que lo respalden. Úsalo con precaución (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::En, Extension1980) => {
            "This density and temperature are outside the 1980 data: CTL comes from the 1980 extension, with no measured data behind it. Use it with caution (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::Pt, Extension1980) => {
            "Esta densidade e temperatura estão fora dos dados de 1980: o CTL vem da extensão de 1980, sem dados medidos que o sustentem. Use com cautela (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::Es, Extension2000) => {
            "Esta densidad y temperatura están en la extensión de 2000: el CTL no tiene datos medidos que lo respalden. Úsalo con precaución (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::En, Extension2000) => {
            "This density and temperature are in the 2000 extension: CTL has no measured data behind it. Use it with caution (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::Pt, Extension2000) => {
            "Esta densidade e temperatura estão na extensão de 2000: o CTL não tem dados medidos que o sustentem. Use com cautela (MPMS 11.1 §11.1.2.3)."
        }
    })
}

/// Aviso de zona de datos del CPL (MPMS 11.1-2004, apéndice B). `None` dentro de los datos.
pub fn cpl_zone_text(lang: Lang, z: api_core::zones::CplZone) -> Option<&'static str> {
    use api_core::zones::CplZone::*;
    Some(match (lang, z) {
        (_, Data) => return None,
        (Lang::Es, Range1984) => {
            "Fuera de los datos de compresibilidad (20 a 76 °API, 32 a 302 °F, hasta 711 psig): el CPL es extrapolado (MPMS 11.1, apéndice B)."
        }
        (Lang::En, Range1984) => {
            "Outside the compressibility data (20 to 76 °API, 32 to 302 °F, up to 711 psig): CPL is extrapolated (MPMS 11.1, Appendix B)."
        }
        (Lang::Pt, Range1984) => {
            "Fora dos dados de compressibilidade (20 a 76 °API, 32 a 302 °F, até 711 psig): o CPL é extrapolado (MPMS 11.1, apêndice B)."
        }
        (Lang::Es, Extension2000) => {
            "Fuera del rango de compresibilidad de 1984 (0 a 90 °API, −20 a 200 °F, hasta 1500 psig): el CPL sale de la extensión de 2000. Úsalo con precaución (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::En, Extension2000) => {
            "Outside the 1984 compressibility range (0 to 90 °API, −20 to 200 °F, up to 1500 psig): CPL comes from the 2000 extension. Use it with caution (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::Pt, Extension2000) => {
            "Fora da faixa de compressibilidade de 1984 (0 a 90 °API, −20 a 200 °F, até 1500 psig): o CPL vem da extensão de 2000. Use com cautela (MPMS 11.1 §11.1.2.3)."
        }
        (Lang::Es, NoLubeData) => {
            "Los lubricantes no entraron en los datos de compresibilidad: el CPL es extrapolado (MPMS 11.1, apéndice B)."
        }
        (Lang::En, NoLubeData) => {
            "Lube oils were not in the compressibility data: CPL is extrapolated (MPMS 11.1, Appendix B)."
        }
        (Lang::Pt, NoLubeData) => {
            "Os lubrificantes não entraram nos dados de compressibilidade: o CPL é extrapolado (MPMS 11.1, apêndice B)."
        }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn group_option_without_table_is_the_plain_name() {
        use super::*;
        assert_eq!(group_option(Lang::Es, Group::Crude, None), "Crudo");
        assert_eq!(group_option(Lang::En, Group::Product, None), "Products");
        assert_eq!(
            group_option(Lang::Pt, Group::Lubricant, Some("6D")),
            "Lubrificantes (tabela 6D)"
        );
    }

    use super::*;

    /// Un cero no lleva signo en ningún idioma, y un negativo de verdad sí.
    #[test]
    fn zero_has_no_sign() {
        assert_eq!(n(Lang::Es, "-0.00"), "0,00");
        assert_eq!(n(Lang::En, "-0.000000"), "0.000000");
        assert_eq!(n(Lang::Pt, "-0"), "0");
        assert_eq!(n(Lang::Es, "-0.01"), "-0,01");
        assert_eq!(n(Lang::Es, "-"), "-");
    }
    use api_core::OutOfRange;

    #[test]
    fn language_from_device_tag() {
        assert_eq!(Lang::from_tag("es-CO"), Lang::Es);
        assert_eq!(Lang::from_tag("en-US"), Lang::En);
        assert_eq!(Lang::from_tag("pt-BR"), Lang::Pt);
        assert_eq!(Lang::from_tag("fr-FR"), Lang::Es);
        assert_eq!(Lang::from_tag(""), Lang::Es);
    }

    #[test]
    fn range_errors_say_what_failed_and_what_to_check() {
        let e = FormError::Range(OutOfRange(RangeError::Pressure { p_psig: 2000.0 }));
        assert_eq!(
            error_text(Lang::Es, &e),
            "Fuera de rango de MPMS 11.1-2004: P = 2000,0 psig mayor que 1500 psig, §11.1.6.1 paso 1. Revisa la presión y su unidad."
        );
        let t = FormError::Range(OutOfRange(RangeError::Temperature { t_f: 400.5 }));
        assert!(error_text(Lang::En, &t).starts_with("Out of MPMS 11.1-2004 range: t = 400.5 °F"));
        assert!(error_text(Lang::Pt, &t).contains("t = 400,5 °F"));
        assert!(error_text(Lang::Pt, &t).contains("§11.1.6.1 passo 1"));
        assert_eq!(
            error_text(Lang::En, &FormError::NotANumber("x".into())),
            "“x” is not a number. Use digits only, with a decimal point or comma."
        );
    }

    /// La sección que el texto no nombra se agrega en el idioma de la pantalla.
    #[test]
    fn added_section_is_localized() {
        let e = FormError::Range(OutOfRange(RangeError::Rho60Group {
            rho60: 520.7,
            group: Group::Crude,
        }));
        assert!(error_text(Lang::Es, &e).contains(", §11.1.6.1 paso 3."));
        assert!(error_text(Lang::En, &e).contains(", §11.1.6.1 step 3."));
        assert!(error_text(Lang::Pt, &e).contains(", §11.1.6.1 passo 3."));
    }

    #[test]
    fn clipped_rho60_names_the_group_limit() {
        let e = FormError::Range(OutOfRange(RangeError::Rho60Limit {
            limit: 800.9,
            group: Group::Lubricant,
        }));
        let es = error_text(Lang::Es, &e);
        assert!(es.contains("límite 800,9 kg/m³"), "{es}");
        assert!(!es.contains("ρ60 = 800,9"), "{es}");
        assert!(error_text(Lang::En, &e).contains("limit 800.9 kg/m³"));
    }

    #[test]
    fn applied_corrections_count() {
        assert_eq!(applied(Lang::Es, 1), "1 aplicada");
        assert_eq!(applied(Lang::Es, 2), "2 aplicadas");
        assert_eq!(applied(Lang::En, 3), "3 applied");
        assert_eq!(applied(Lang::Pt, 2), "2 aplicadas");
    }

    #[test]
    fn decimal_separator_by_language() {
        assert_eq!(n(Lang::Es, "865.2"), "865,2");
        assert_eq!(n(Lang::Pt, "0.8657"), "0,8657");
        assert_eq!(n(Lang::En, "32.0"), "32.0");
        assert_eq!(
            spread_warning(Lang::Es, 0.2).split(" °C").next().unwrap(),
            "La temperatura inicial y la final difieren 0,20"
        );
    }
}
