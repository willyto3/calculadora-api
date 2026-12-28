//! Pantalla 7, Medidor: tiquete de medición con API MPMS 12.2 (2021), método discreto, y la
//! repetibilidad de una prueba de medidor por rango fijo (§12.3).

use crate::conv::Row;
use crate::form::{build_query, group_from_key, parse_num, url_decode};
use crate::i18n::{self, Lang, n};
use crate::steps::Step;
use api_core::PressureUnit;
use api_core::calculator::BaseKind;
use api_core::d1298::Base;
use api_core::mpms11_1::Group;
use api_core::mpms11_5::round_half_up;
use api_core::mpms12_2::{self as m12, Repeatability, TicketDensity, TicketInput, TicketResult};

/// Lo escrito en la pantalla.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MeterForm {
    /// `60F`, `15C` o `20C`.
    pub base: String,
    /// `iv` (volumen indicado escrito) o `lecturas` (apertura y cierre del medidor).
    pub iv_mode: String,
    pub iv: String,
    pub mro: String,
    pub mrc: String,
    /// Lectura en la que el contador vuelve a cero (por ejemplo 1000000 en uno de seis
    /// cifras), opcional: solo se usa si el cierre es menor que la apertura.
    pub roll: String,
    pub mf: String,
    /// Densidad y su unidad: `api` o `dr` con 60 °F, `d15` o `d20` con base métrica, u `obs`
    /// (densidad observada en kg/m³ a su temperatura y presión).
    pub d: String,
    pub d_unit: String,
    pub d_t: String,
    pub d_p: String,
    /// `crudo`, `producto` o `lubricante`.
    pub group: String,
    /// Temperatura y presión promedio ponderadas por flujo en el medidor.
    pub t: String,
    pub p: String,
    /// `psi`, `kpa` o `bar`.
    pub p_unit: String,
    pub sw: String,
    /// Corridas de la prueba, separadas por espacios o punto y coma.
    pub runs: String,
    /// `imf` (factores intermedios) o `pulsos` (método de datos promedio).
    pub runs_kind: String,
    /// `mf` o `cmf` (factor compuesto: CPL del tiquete = 1).
    pub factor: String,
    /// Medidor compensado: `no`, `t` (temperatura), `p` (presión) o `tp`.
    pub comp: String,
    /// Prueba del medidor: `rep` (repetibilidad de corridas) o `run` (una corrida del probador
    /// o los promedios, con el método de datos promedio).
    pub prove: String,
    pub bpv: String,
    pub nkf: String,
    pub pulses: String,
    pub tp: String,
    pub pp: String,
    pub tm: String,
    pub pm: String,
    /// Temperatura de la varilla de los detectores (desplazador cautivo).
    pub td_rod: String,
    /// Densidad del líquido en la prueba, kg/m³ a la base (RHOb, como en la norma).
    pub dp: String,
    /// `carbono`, `inox304`, `inox316`, `17-4ph` u `otro` (Tablas 5 y 6).
    pub material: String,
    pub gl: String,
    pub gld: String,
    pub e: String,
    pub od: String,
    pub wt: String,
    /// `interno` (Ec. 4), `cautivo` (desplazador cautivo con detectores externos, Ec. 5) o
    /// `doble` (doble pared: CPSp = 1), `tanque` (tanque atmosférico: CPSp = CPLp = 1, §10.5
    /// nota 1) o `maestro` (medidor maestro).
    pub prover: String,
    /// Medidor maestro: pulsos, factor K nominal y su factor (MMF).
    pub nmm: String,
    pub nkfmm: String,
    pub mmf: String,
}

impl Default for MeterForm {
    fn default() -> Self {
        Self {
            base: "60F".into(),
            iv_mode: "iv".into(),
            iv: String::new(),
            mro: String::new(),
            mrc: String::new(),
            roll: String::new(),
            mf: String::new(),
            d: String::new(),
            d_unit: "api".into(),
            d_t: String::new(),
            d_p: String::new(),
            group: "crudo".into(),
            t: String::new(),
            p: String::new(),
            p_unit: "psi".into(),
            sw: String::new(),
            runs: String::new(),
            runs_kind: "imf".into(),
            factor: "mf".into(),
            comp: "no".into(),
            prove: "rep".into(),
            bpv: String::new(),
            nkf: String::new(),
            pulses: String::new(),
            tp: String::new(),
            pp: String::new(),
            tm: String::new(),
            pm: String::new(),
            td_rod: String::new(),
            dp: String::new(),
            material: "carbono".into(),
            gl: String::new(),
            gld: String::new(),
            e: String::new(),
            od: String::new(),
            wt: String::new(),
            prover: "interno".into(),
            nmm: String::new(),
            nkfmm: String::new(),
            mmf: String::new(),
        }
    }
}

/// Por qué no hay resultado todavía.
#[derive(Debug, Clone, PartialEq)]
pub enum MeterProblem {
    Missing(&'static str),
    NotANumber(String),
    /// La norma no define el caso (densidad fuera del grupo, temperatura fuera de rango…), con
    /// el límite que se pasó y su sección.
    Invalid(api_core::OutOfRange),
    /// Volumen negativo, cierre menor que la apertura, MF de 0 o menos, S&W de 100 % o más.
    BadValues,
    /// Prueba del medidor: pulsos, factor K, BPV, MMF, E o WT de 0 o menos, u OD ≤ 2·WT.
    BadProve,
    /// Una corrida de la repetibilidad de 0 o menos.
    BadRuns,
    /// Coeficiente de dilatación menor que 0,1 ×10⁻⁶: la clave del campo.
    Coefficient(&'static str),
}

/// Texto de los datos que no sirven. `None` en los demás casos, que la pantalla escribe aparte.
pub fn problem_text(lang: Lang, p: &MeterProblem) -> Option<String> {
    let c = texts(lang);
    Some(match p {
        MeterProblem::BadValues => c.bad_values.to_string(),
        MeterProblem::BadProve => c.bad_prove.to_string(),
        MeterProblem::BadRuns => c.bad_runs.to_string(),
        MeterProblem::Coefficient(k) => format!(
            "{}: {}",
            if *k == "gld" { "GLd" } else { "GLp" },
            c.bad_coefficient
        ),
        _ => return None,
    })
}

/// El menor coeficiente que se acepta (×10⁻⁶): el del Invar, el menor de la Tabla 5, es 0,88.
/// Criterio nuestro, para no aceptar callado un 0,0000062 escrito como lo imprime la norma.
const MIN_COEFFICIENT: f64 = 0.1;

fn coefficient(s: &str, key: &'static str, required: bool) -> Result<Option<f64>, MeterProblem> {
    match num(s, key, required)? {
        Some(x) if x < MIN_COEFFICIENT => Err(MeterProblem::Coefficient(key)),
        x => Ok(x.map(|x| x * 1e-6)),
    }
}

pub fn base_from_key(k: &str) -> Base {
    match k {
        "15C" => Base::C15,
        "20C" => Base::C20,
        _ => Base::F60,
    }
}

/// Unidades de densidad que acepta cada base: la base misma u observada.
pub fn density_units(base: Base) -> &'static [&'static str] {
    match base {
        Base::F60 => &["api", "dr", "obs", "hid"],
        Base::C15 => &["d15", "obs", "hid"],
        Base::C20 => &["d20", "obs", "hid"],
    }
}

pub fn vol_unit(base: Base) -> &'static str {
    match base {
        Base::F60 => "bbl",
        _ => "m³",
    }
}

pub fn temp_unit(base: Base) -> &'static str {
    match base {
        Base::F60 => "°F",
        _ => "°C",
    }
}

pub fn pressure_unit(k: &str) -> PressureUnit {
    p_unit_from_key(k)
}

fn p_unit_from_key(k: &str) -> PressureUnit {
    match k {
        "kpa" => PressureUnit::Kpa,
        "bar" => PressureUnit::Bar,
        _ => PressureUnit::Psig,
    }
}

pub fn p_label(k: &str) -> &'static str {
    match k {
        "kpa" => "kPa",
        "bar" => "bar",
        _ => "psig",
    }
}

/// Las corridas escritas: números separados por espacios, punto y coma o saltos de línea.
pub fn parse_runs(s: &str) -> Result<Vec<f64>, String> {
    s.split(|c: char| c.is_whitespace() || c == ';')
        .filter(|x| !x.is_empty())
        .map(|x| parse_num(x).ok_or_else(|| x.to_string()))
        .collect()
}

impl MeterForm {
    /// Cambia la base. Si cambia de verdad, borra lo que va en sus unidades (volúmenes,
    /// lecturas, densidades, temperaturas, factores K y coeficientes por grado), como en Tanque.
    pub fn set_base(&mut self, key: String) {
        if self.base != key {
            self.base = key;
            for x in [
                &mut self.iv,
                &mut self.mro,
                &mut self.mrc,
                &mut self.roll,
                &mut self.d,
                &mut self.d_t,
                &mut self.t,
                &mut self.bpv,
                &mut self.nkf,
                &mut self.nkfmm,
                &mut self.tp,
                &mut self.tm,
                &mut self.td_rod,
                &mut self.dp,
                &mut self.gl,
                &mut self.gld,
            ] {
                x.clear();
            }
        }
    }

    /// Cambia la unidad de presión. El módulo escrito va en ella: se borra.
    pub fn set_p_unit(&mut self, key: String) {
        if self.p_unit != key {
            self.p_unit = key;
            self.e.clear();
        }
    }

    /// El CTL y el CPL van en 1 (§9.2.5 y §9.6.4): la temperatura del medidor no hace falta.
    pub fn no_temperature(&self) -> bool {
        matches!(self.comp.as_str(), "t" | "tp") && (self.factor == "cmf" || self.comp == "tp")
    }

    /// La pared del probador se estira con la presión (CPSp): pide OD, WT y E.
    pub fn wall_stretches(&self) -> bool {
        !matches!(self.prover.as_str(), "doble" | "tanque" | "maestro")
    }

    pub fn base(&self) -> Base {
        base_from_key(&self.base)
    }

    pub fn density_unit(&self) -> &'static str {
        let units = density_units(self.base());
        units
            .iter()
            .copied()
            .find(|u| *u == self.d_unit)
            .unwrap_or(units[0])
    }

    pub fn group(&self) -> Group {
        group_from_key(&self.group)
    }

    pub fn uses_readings(&self) -> bool {
        self.iv_mode == "lecturas"
    }

    /// Densidad observada o de hidrómetro: lleva su temperatura.
    pub fn observed(&self) -> bool {
        matches!(self.density_unit(), "obs" | "hid")
    }

    pub fn hydrometer(&self) -> bool {
        self.density_unit() == "hid"
    }

    /// Los datos obligatorios del tiquete están vacíos.
    pub fn is_empty(&self) -> bool {
        let vol = if self.uses_readings() {
            self.mrc.trim().is_empty()
        } else {
            self.iv.trim().is_empty()
        };
        vol && self.d.trim().is_empty() && self.t.trim().is_empty()
    }

    /// El contador dio la vuelta: el cierre es menor que la apertura y hay una vuelta mayor
    /// que la apertura. Sin vuelta, un cierre menor es un error.
    pub fn rolled_over(&self) -> bool {
        let (o, c, r) = (
            parse_num(&self.mro),
            parse_num(&self.mrc),
            parse_num(&self.roll),
        );
        matches!((o, c, r), (Some(o), Some(c), Some(r)) if c < o && r > o)
    }

    /// Volumen indicado: el escrito o MRc − MRo (Ec. 10). Si el contador dio la vuelta, el
    /// cierre cuenta desde la vuelta: (vuelta − MRo) + MRc.
    pub fn indicated(&self) -> Result<f64, MeterProblem> {
        if self.uses_readings() {
            let o = num(&self.mro, "mro", true)?.unwrap_or(0.0);
            let c = num(&self.mrc, "mrc", true)?.unwrap_or(0.0);
            let roll = num(&self.roll, "roll", false)?;
            if c < o {
                return match roll {
                    Some(r) if r > o && c >= 0.0 => Ok(r - o + c),
                    _ => Err(MeterProblem::BadValues),
                };
            }
            Ok(c - o)
        } else {
            Ok(num(&self.iv, "iv", true)?.unwrap_or(0.0))
        }
    }

    pub fn compute(&self) -> Result<TicketResult, MeterProblem> {
        let iv = self.indicated()?;
        let mf = num(&self.mf, "mf", false)?.unwrap_or(1.0);
        let d = num(&self.d, "d", true)?.unwrap_or(0.0);
        let t = num(&self.t, "t", !self.no_temperature())?.unwrap_or(0.0);
        let p = num(&self.p, "p", false)?.unwrap_or(0.0);
        let sw = num(&self.sw, "sw", false)?.unwrap_or(0.0);
        let density = match self.density_unit() {
            "obs" => TicketDensity::Observed {
                value: d,
                t: num(&self.d_t, "d_t", true)?.unwrap_or(0.0),
                p: num(&self.d_p, "d_p", false)?.unwrap_or(0.0),
            },
            "hid" => TicketDensity::Hydrometer {
                value: d,
                t: num(&self.d_t, "d_t", true)?.unwrap_or(0.0),
            },
            k => TicketDensity::Base {
                kind: match k {
                    "dr" => BaseKind::Rd60,
                    "d15" => BaseKind::D15,
                    "d20" => BaseKind::D20,
                    _ => BaseKind::Api60,
                },
                value: d,
            },
        };
        if iv < 0.0 || mf <= 0.0 || !(0.0..100.0).contains(&sw) {
            return Err(MeterProblem::BadValues);
        }
        m12::ticket(&TicketInput {
            base: self.base(),
            iv,
            mf,
            density,
            group: self.group(),
            t,
            p,
            p_unit: p_unit_from_key(&self.p_unit),
            sw_percent: sw,
            factor: if self.factor == "cmf" {
                m12::FactorKind::Cmf
            } else {
                m12::FactorKind::Mf
            },
            temp_compensated: matches!(self.comp.as_str(), "t" | "tp"),
            press_compensated: matches!(self.comp.as_str(), "p" | "tp"),
        })
        .map_err(MeterProblem::Invalid)
    }

    /// Una corrida del probador (o los promedios). `None` mientras falten el BPV y los pulsos.
    pub fn prove_run(&self) -> Option<Result<m12::ProveResult, MeterProblem>> {
        if self.prove != "run"
            || (self.bpv.trim().is_empty()
                && self.pulses.trim().is_empty()
                && self.nmm.trim().is_empty())
        {
            return None;
        }
        Some(self.prove_inner())
    }

    fn prove_inner(&self) -> Result<m12::ProveResult, MeterProblem> {
        let base = self.base();
        let metric = base != Base::F60;
        let pu = p_unit_from_key(&self.p_unit);
        let master = self.prover == "maestro";
        let steel_needed = self.wall_stretches();
        let (gl_def, e_def) = steel_defaults(&self.material, metric, pu);
        // Con medidor maestro el acero no entra.
        let gl = if master {
            0.0
        } else {
            coefficient(&self.gl, "gl", gl_def.is_none())?
                .or(gl_def)
                .unwrap_or(0.0)
        };
        let e = match num(&self.e, "e", e_def.is_none() && steel_needed)? {
            Some(x) => x,
            None => e_def.unwrap_or(0.0),
        };
        let captive = self.prover == "cautivo";
        let d = num(&self.dp, "dp", true)?.unwrap_or(0.0);
        let rho60 = match base {
            Base::F60 => d,
            Base::C15 => {
                api_core::calculator::rho60_from_base(BaseKind::D15, d, self.group())
                    .map_err(MeterProblem::Invalid)?
                    .rho60
            }
            Base::C20 => {
                api_core::calculator::rho60_from_base(BaseKind::D20, d, self.group())
                    .map_err(MeterProblem::Invalid)?
                    .rho60
            }
        };
        let input = m12::ProveInput {
            base,
            group: self.group(),
            p_unit: pu,
            nkf: num(&self.nkf, "nkf", true)?.unwrap_or(0.0),
            steel: m12::ProverSteel {
                gl_p: gl,
                gl_d: if captive {
                    coefficient(&self.gld, "gld", true)?
                } else {
                    None
                },
                od: num(&self.od, "od", steel_needed)?.unwrap_or(0.0),
                wt: num(&self.wt, "wt", steel_needed)?.unwrap_or(1.0),
                e,
                no_pressure: !steel_needed,
            },
            master: if master {
                Some(m12::MasterMeter {
                    pulses: num(&self.nmm, "nmm", true)?.unwrap_or(0.0),
                    nkf: num(&self.nkfmm, "nkfmm", true)?.unwrap_or(0.0),
                    mmf: num(&self.mmf, "mmf", true)?.unwrap_or(0.0),
                })
            } else {
                None
            },
            run: m12::ProverRun {
                bpv: num(&self.bpv, "bpv", !master)?.unwrap_or(0.0),
                pulses: num(&self.pulses, "pulses", true)?.unwrap_or(0.0),
                tp: num(&self.tp, "tp", true)?.unwrap_or(0.0),
                // Un tanque atmosférico está a 0: CPLp = 1 (§10.5, nota 1).
                pp: if self.prover == "tanque" {
                    0.0
                } else {
                    num(&self.pp, "pp", false)?.unwrap_or(0.0)
                },
                tm: num(&self.tm, "tm", true)?.unwrap_or(0.0),
                pm: num(&self.pm, "pm", false)?.unwrap_or(0.0),
                td: if captive {
                    Some(num(&self.td_rod, "td_rod", true)?.unwrap_or(0.0))
                } else {
                    None
                },
                rho60,
            },
        };
        m12::prove_run(&input).map_err(|e| match e.0 {
            api_core::RangeError::InvalidReading => MeterProblem::BadProve,
            _ => MeterProblem::Invalid(e),
        })
    }

    /// Repetibilidad de las corridas escritas (`None` sin corridas).
    pub fn repeatability(&self) -> Option<Result<Repeatability, MeterProblem>> {
        if self.runs.trim().is_empty() {
            return None;
        }
        Some(match parse_runs(&self.runs) {
            Err(s) => Err(MeterProblem::NotANumber(s)),
            Ok(v) if v.len() < 2 => Err(MeterProblem::Missing("runs")),
            Ok(v) => m12::repeatability(&v).map_err(|_| MeterProblem::BadRuns),
        })
    }
}

fn num(s: &str, key: &'static str, required: bool) -> Result<Option<f64>, MeterProblem> {
    if s.trim().is_empty() {
        return if required {
            Err(MeterProblem::Missing(key))
        } else {
            Ok(None)
        };
    }
    parse_num(s)
        .map(Some)
        .ok_or_else(|| MeterProblem::NotANumber(s.trim().to_string()))
}

/// Coeficiente lineal y módulo de elasticidad por defecto del acero del probador (MPMS 12.2
/// Tablas 5 y 6), en la unidad de temperatura de la base y la de presión de la prueba. `otro`:
/// sin valor, hay que escribirlos.
pub fn steel_defaults(
    material: &str,
    metric: bool,
    pu: PressureUnit,
) -> (Option<f64>, Option<f64>) {
    let (gf, gc, e_psi) = match material {
        "carbono" => (6.20e-6, 11.16e-6, 30_000_000.0),
        "inox304" => (9.60e-6, 17.28e-6, 28_000_000.0),
        "inox316" => (8.90e-6, 16.02e-6, 28_000_000.0),
        "17-4ph" => (6.00e-6, 10.88e-6, 29_000_000.0),
        _ => return (None, None),
    };
    // 1 psi = 6,894757 kPa = 0,06894757 bar.
    let e = match pu {
        PressureUnit::Psig => e_psi,
        PressureUnit::Kpa => e_psi * 6.894757,
        PressureUnit::Bar => e_psi * 0.06894757,
    };
    (Some(if metric { gc } else { gf }), Some(e))
}

/// Resultado de una corrida del probador.
pub fn prove_rows(lang: Lang, r: &m12::ProveResult) -> Vec<Row> {
    let c = texts(lang);
    // «Sin redondear»: el valor antes de su propio redondeo (Tablas 7 y 8), con 9 decimales en
    // los factores y 10 cifras en los volúmenes.
    let f6 = |name: &str, x: f64, raw: f64| fixed(lang, name, x, 6, raw, 9);
    let v7 = |name: &str, x: f64, raw: f64| Row {
        unit: name.to_string(),
        rounded: n(lang, api_core::mpms11_5::significant(x, 7)),
        raw: n(lang, api_core::mpms11_5::significant(raw, 10)),
    };
    let w = &r.raw;
    vec![
        f6("CTSp", r.ctsp, w.ctsp),
        f6("CPSp", r.cpsp, w.cpsp),
        f6("CTLp", r.ctlp, w.ctlp),
        f6("CPLp", r.cplp, w.cplp),
        v7("GSVp", r.gsvp, w.gsvp),
        v7("IVm", r.ivm, w.ivm),
        f6("CTLm", r.ctlm, w.ctlm),
        f6("CPLm", r.cplm, w.cplm),
        v7("ISVm", r.isvm, w.isvm),
        f6(c.imf, r.imf, w.imf),
        fixed(lang, c.mf_run, r.mf, 4, r.gsvp / r.isvm, 9),
    ]
}

fn fixed(lang: Lang, unit: &str, x: f64, dec: usize, raw: f64, raw_dec: usize) -> Row {
    Row {
        unit: unit.to_string(),
        rounded: n(lang, format!("{x:.dec$}")),
        raw: n(lang, format!("{raw:.raw_dec$}")),
    }
}

fn vol_dec(base: Base) -> usize {
    match base {
        Base::F60 => 2,
        _ => 3,
    }
}

/// Factores del tiquete: CTL y CPL a 6 decimales, MF a 4 y CSW a 5 (Tabla 7).
pub fn factor_rows(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Row> {
    let mf_raw = parse_num(&f.mf).unwrap_or(1.0);
    vec![
        fixed(lang, "CTL", r.ctl, 6, r.ctl_raw, 9),
        fixed(lang, "CPL", r.cpl, 6, r.cpl_raw, 9),
        fixed(lang, "MF", r.mf, 4, mf_raw, 6),
        fixed(
            lang,
            "CSW",
            r.csw,
            5,
            m12::csw(parse_num(&f.sw).unwrap_or(0.0)),
            7,
        ),
    ]
}

/// Volúmenes del tiquete (Tabla 8): bbl a 0,01 y m³ a 0,001. Cada uno se redondea antes del
/// siguiente (método discreto); el valor «en la cadena» es el producto sin redondear.
pub fn volume_rows(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Row> {
    let base = f.base();
    let u = vol_unit(base);
    let d = vol_dec(base);
    let v = |name: &str, x: f64, raw: f64| fixed(lang, &format!("{name} ({u})"), x, d, raw, 6);
    vec![
        v("IV", r.iv, f.indicated().unwrap_or(r.iv)),
        v("GV", r.gv, r.iv * r.mf),
        v("ISV", r.isv, r.iv * r.ctl * r.cpl),
        v("GSV", r.gsv, r.iv * r.mf * r.ctl * r.cpl),
        v("NSV", r.nsv, r.gsv * r.csw),
        v("SWV", r.swv, r.gsv - r.nsv),
    ]
}

/// Densidad base ponderada (sin redondear, se reporta a 0,001 kg/m³) y la de precio.
pub fn density_rows(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Row> {
    let c = texts(lang);
    let base = f.base();
    let bl = base.label();
    let mut rows = vec![fixed(
        lang,
        &format!("RHObWA (kg/m³ @ {bl})"),
        round_half_up(r.rho_base, 0.001),
        3,
        r.rho_base,
        6,
    )];
    match base {
        Base::F60 => rows.push(fixed(
            lang,
            &format!("{} (°API @ 60 °F)", c.price),
            r.price_density,
            1,
            api_core::mpms11_1::kgm3_to_api(r.rho_base),
            6,
        )),
        _ => rows.push(fixed(
            lang,
            &format!("{} (kg/m³ @ {bl})", c.price),
            r.price_density,
            1,
            r.rho_base,
            6,
        )),
    }
    rows
}

/// Repetibilidad: rango en % (a 3 decimales) y, con IMF, el MF promedio a 4 decimales.
pub fn repeat_rows(lang: Lang, f: &MeterForm, r: &Repeatability) -> Vec<Row> {
    let c = texts(lang);
    // IMF a 6 decimales (MPMS 12.2, Tablas 7 y 8); los pulsos, enteros, o a 3 decimales si son
    // interpolados (Tabla 9).
    let interpolated = || parse_runs(&f.runs).is_ok_and(|v| v.iter().any(|x| x.fract() != 0.0));
    let dec = match f.runs_kind == "pulsos" {
        true if interpolated() => 3,
        true => 0,
        false => 6,
    };
    let mut rows = vec![
        fixed(lang, c.runs_count, r.runs as f64, 0, r.runs as f64, 0),
        fixed(lang, c.max, r.max, dec, r.max, 6),
        fixed(lang, c.min, r.min, dec, r.min, 6),
        fixed(
            lang,
            "R (%)",
            round_half_up(r.range_percent, 0.001),
            3,
            r.range_percent,
            6,
        ),
    ];
    if f.runs_kind != "pulsos" {
        rows.push(fixed(
            lang,
            c.mf_mean,
            round_half_up(r.mean, 1e-4),
            4,
            r.mean,
            7,
        ));
    }
    rows
}

/// Qué dice la norma del rango: si se cumple (`Some`) y el texto. Con 5 corridas, 0,05 %
/// (§12.3.1); con 3, 0,02 % (Anexo G); con 12 o más, la desviación estándar en lugar del rango
/// (§12.3.1). Para otro número remite a la Tabla A.3 de la 1.ª edición de MPMS 13.2, que no está
/// en la app (en la 2.ª, la A.3 es otra cosa).
pub fn repeat_verdict(lang: Lang, r: &Repeatability) -> (Option<bool>, String) {
    let c = texts(lang);
    let (limit, shown, section) = match r.runs {
        3 => (0.020, "0.02", c.annex_g),
        5 => (0.05, "0.05", "§12.3.1"),
        12.. => return (None, c.many_runs.to_string()),
        _ => return (None, c.other_runs.to_string()),
    };
    let ok = round_half_up(r.range_percent, 0.001) <= limit;
    let text = if ok { c.range_ok } else { c.range_bad }
        .replace("{n}", &r.runs.to_string())
        .replace("{x}", &n(lang, shown))
        .replace("{s}", section);
    (Some(ok), text)
}

/// Aviso con más de 3 % de agua y sedimento (§10.5 y Anexo C).
pub fn wet_note(lang: Lang, f: &MeterForm) -> Option<&'static str> {
    (parse_num(&f.sw)? > 3.0).then_some(texts(lang).wet)
}

/// Un rótulo con «×10⁻⁶», con la unidad de temperatura de la base («×10⁻⁶ /°F»).
pub fn per_degree(label: &str, base: Base) -> String {
    label.replace("×10⁻⁶", &format!("×10⁻⁶ /{}", temp_unit(base)))
}

/// Pasos del cálculo del tiquete.
pub fn meter_steps(lang: Lang, f: &MeterForm, r: &TicketResult) -> Vec<Step> {
    let c = texts(lang);
    let base = f.base();
    let tu = temp_unit(base);
    let vu = vol_unit(base);
    let pl = p_label(&f.p_unit);
    let num = |x: f64, d: usize| n(lang, format!("{x:.d$}"));
    let txt = |s: &str| {
        if s.trim().is_empty() {
            "0".to_string()
        } else {
            n(lang, s.trim())
        }
    };
    let step =
        |what: &str, section: &str, data: String, value: f64, digits: usize, unit: &str| Step {
            what: what.to_string(),
            // «Ec.», «Tabla», «y»… en el idioma de la pantalla.
            section: crate::modules::localize_cite(lang, section),
            data,
            value,
            digits,
            unit: unit.to_string(),
        };
    let vd = vol_dec(base);
    let mut s = Vec::new();
    if f.uses_readings() {
        s.push(step(
            c.st_iv,
            "MPMS 12.2 Ec. 10 (§10.2)",
            if f.rolled_over() {
                format!(
                    "MRc = {} {vu}; MRo = {} {vu}; {} = {} {vu}",
                    txt(&f.mrc),
                    txt(&f.mro),
                    c.roll_short,
                    txt(&f.roll)
                )
            } else {
                format!("MRc = {} {vu}; MRo = {} {vu}", txt(&f.mrc), txt(&f.mro))
            },
            r.iv,
            vd,
            vu,
        ));
    }
    let bl = base.label();
    if f.hydrometer() {
        // Lectura del hidrómetro: °API con 60 °F y kg/m³ con base métrica, sin presión; pasa
        // por ASTM D1298 §10 (con la corrección del vidrio) antes de MPMS 11.1.
        let ru = if base == Base::F60 { "°API" } else { "kg/m³" };
        s.push(step(
            c.st_rhob,
            "ASTM D1298 §10; MPMS 11.1",
            format!(
                "{} = {} {ru}; t = {} {tu}",
                c.d_hid_option,
                txt(&f.d),
                txt(&f.d_t)
            ),
            r.rho_base,
            6,
            &format!("kg/m³ @ {bl}"),
        ));
    } else if f.observed() {
        s.push(step(
            c.st_rhob,
            "MPMS 12.2 §9.2.1; MPMS 11.1",
            format!(
                "{} = {} kg/m³; t = {} {tu}; P = {} {pl}",
                c.d_obs_short,
                txt(&f.d),
                txt(&f.d_t),
                txt(&f.d_p)
            ),
            r.rho_base,
            6,
            &format!("kg/m³ @ {bl}"),
        ));
    }
    let tp = format!("t = {} {tu}; P = {} {pl}", txt(&f.t), txt(&f.p));
    // Un factor que va en 1 dice por qué (§9.6.4 con CMF, §9.2.5 con pulso compensado).
    let t_comp = matches!(f.comp.as_str(), "t" | "tp");
    let p_comp = matches!(f.comp.as_str(), "p" | "tp");
    let (ctl_sec, ctl_data) = if t_comp {
        ("MPMS 12.2 §9.2.5", format!("CTL {}", c.st_one_pulse))
    } else {
        ("MPMS 12.2 §9.2.2 y Tabla 7; MPMS 11.1", tp.clone())
    };
    let (cpl_sec, cpl_data) = if f.factor == "cmf" {
        ("MPMS 12.2 §9.6.4", format!("CPL {}", c.st_one_cmf))
    } else if p_comp {
        ("MPMS 12.2 §9.2.5", format!("CPL {}", c.st_one_pulse))
    } else {
        ("MPMS 12.2 §9.2.3 y Tabla 7; MPMS 11.1", tp)
    };
    s.push(step(c.st_ctl, ctl_sec, ctl_data, r.ctl, 6, ""));
    s.push(step(c.st_cpl, cpl_sec, cpl_data, r.cpl, 6, ""));
    s.push(step(
        c.st_gsv,
        "MPMS 12.2 Ec. 13 (§10.5) y Tabla 8",
        format!(
            "IV = {} {vu}; MF = {}; CTL = {}; CPL = {}",
            num(r.iv, vd),
            num(r.mf, 4),
            num(r.ctl, 6),
            num(r.cpl, 6)
        ),
        r.gsv,
        vd,
        vu,
    ));
    s.push(step(
        c.st_csw,
        "MPMS 12.2 Ec. 3 y Tabla 7",
        format!("S&W = {} %", txt(&f.sw)),
        r.csw,
        5,
        "",
    ));
    s.push(step(
        c.st_nsv,
        "MPMS 12.2 Ec. 17 (§10.6)",
        format!("GSV = {} {vu}; CSW = {}", num(r.gsv, vd), num(r.csw, 5)),
        r.nsv,
        vd,
        vu,
    ));
    s.push(step(
        c.st_swv,
        "MPMS 12.2 Ec. 18 (§10.7)",
        format!("GSV − NSV = {} − {}", num(r.gsv, vd), num(r.nsv, vd)),
        r.swv,
        vd,
        vu,
    ));
    s
}

/// Datos escritos, para el encabezado del texto que se copia.
pub fn meter_inputs(lang: Lang, f: &MeterForm) -> Vec<(String, String)> {
    let c = texts(lang);
    let base = f.base();
    let vu = vol_unit(base);
    let tu = temp_unit(base);
    let pl = p_label(&f.p_unit);
    let mut v = vec![(c.base.to_string(), base.label().to_string())];
    if f.uses_readings() {
        v.push(("MRo".into(), format!("{} {vu}", n(lang, f.mro.trim()))));
        v.push(("MRc".into(), format!("{} {vu}", n(lang, f.mrc.trim()))));
        if f.rolled_over() {
            v.push((
                c.roll_short.into(),
                format!("{} {vu}", n(lang, f.roll.trim())),
            ));
        }
    } else {
        v.push(("IV".into(), format!("{} {vu}", n(lang, f.iv.trim()))));
    }
    v.push(("MF".into(), n(lang, f.mf.trim())));
    let d_label = if f.hydrometer() {
        // «33,2 °API (hidrómetro)», no «33,2 Hidrómetro».
        let ru = if base == Base::F60 { "°API" } else { "kg/m³" };
        format!("{ru} ({})", texts(lang).d_hid_option.to_lowercase())
    } else {
        density_label(lang, f.density_unit(), base)
    };
    v.push((
        c.density.to_string(),
        format!("{} {d_label}", n(lang, f.d.trim())),
    ));
    if f.hydrometer() {
        v.push((c.d_t.to_string(), format!("{} {tu}", n(lang, f.d_t.trim()))));
    } else if f.observed() {
        v.push((
            c.d_t.to_string(),
            format!(
                "{} {tu}; {} {pl}",
                n(lang, f.d_t.trim()),
                n(lang, f.d_p.trim())
            ),
        ));
    }
    v.push((
        c.group.to_string(),
        i18n::group_label(lang, f.group()).to_string(),
    ));
    if !f.t.trim().is_empty() {
        v.push((
            c.t_short.to_string(),
            format!("{} {tu}", n(lang, f.t.trim())),
        ));
    }
    v.push((
        c.p_short.to_string(),
        format!("{} {pl}", n(lang, f.p.trim())),
    ));
    v.push(("S&W".into(), format!("{} %", n(lang, f.sw.trim()))));
    v
}

pub fn density_label(lang: Lang, k: &str, base: Base) -> String {
    match k {
        "dr" => format!("{} 60/60 °F", lang.tr().rd),
        "d15" => "kg/m³ @ 15 °C".into(),
        "d20" => "kg/m³ @ 20 °C".into(),
        "obs" => format!("{} (kg/m³)", texts(lang).d_obs_option),
        "hid" => texts(lang).d_hid_option.to_string(),
        _ => {
            let _ = base;
            "°API @ 60 °F".into()
        }
    }
}

/// Textos de la pantalla.
pub struct MeterTexts {
    pub title: &'static str,
    pub hint: &'static str,
    pub cite: &'static str,
    pub base: &'static str,
    pub group: &'static str,
    pub volume_head: &'static str,
    pub iv_mode: &'static str,
    pub iv_direct: &'static str,
    pub iv_readings: &'static str,
    pub roll: &'static str,
    pub roll_short: &'static str,
    pub roll_hint: &'static str,
    pub roll_needed: &'static str,
    pub iv: &'static str,
    pub mro: &'static str,
    pub mrc: &'static str,
    pub mf: &'static str,
    pub mf_hint: &'static str,
    pub liquid_head: &'static str,
    pub density: &'static str,
    pub d_obs_option: &'static str,
    pub d_obs_short: &'static str,
    pub d_t: &'static str,
    pub d_p: &'static str,
    pub obs_hint: &'static str,
    pub t: &'static str,
    pub t_short: &'static str,
    pub p: &'static str,
    pub p_short: &'static str,
    pub avg_hint: &'static str,
    pub sw: &'static str,
    pub results: &'static str,
    pub empty: &'static str,
    pub factors_head: &'static str,
    pub volumes_head: &'static str,
    pub density_head: &'static str,
    pub price: &'static str,
    pub reported: &'static str,
    pub chain_note: &'static str,
    pub missing: &'static str,
    pub bad_values: &'static str,
    pub invalid: &'static str,
    pub steps_meta: &'static str,
    pub proving_head: &'static str,
    pub proving_hint: &'static str,
    pub runs_kind: &'static str,
    pub runs_imf: &'static str,
    pub runs_pulses: &'static str,
    pub runs: &'static str,
    pub runs_count: &'static str,
    pub max: &'static str,
    pub min: &'static str,
    pub mf_mean: &'static str,
    pub range_ok: &'static str,
    pub range_bad: &'static str,
    pub annex_g: &'static str,
    pub other_runs: &'static str,
    pub many_runs: &'static str,
    pub wet: &'static str,
    pub bad_prove: &'static str,
    pub bad_runs: &'static str,
    pub bad_coefficient: &'static str,
    pub per_pulse: &'static str,
    pub prover_tank: &'static str,
    pub tank_hint: &'static str,
    pub cite_proving: &'static str,
    pub st_iv: &'static str,
    pub st_rhob: &'static str,
    pub st_ctl: &'static str,
    pub st_cpl: &'static str,
    pub st_one_cmf: &'static str,
    pub st_one_pulse: &'static str,
    pub st_gsv: &'static str,
    pub st_csw: &'static str,
    pub st_nsv: &'static str,
    pub st_swv: &'static str,
    pub factor: &'static str,
    pub factor_mf: &'static str,
    pub factor_cmf: &'static str,
    pub comp: &'static str,
    pub comp_no: &'static str,
    pub comp_t: &'static str,
    pub comp_p: &'static str,
    pub comp_tp: &'static str,
    pub comp_hint: &'static str,
    pub d_hid_option: &'static str,
    pub hid_hint: &'static str,
    pub prove_mode: &'static str,
    pub prove_rep: &'static str,
    pub prove_run: &'static str,
    pub prove_run_hint: &'static str,
    pub bpv: &'static str,
    pub nkf: &'static str,
    pub pulses: &'static str,
    pub tp: &'static str,
    pub pp: &'static str,
    pub tm: &'static str,
    pub pm: &'static str,
    pub td_rod: &'static str,
    pub dp: &'static str,
    pub material: &'static str,
    pub mat_carbon: &'static str,
    pub mat_304: &'static str,
    pub mat_316: &'static str,
    pub mat_174: &'static str,
    pub mat_other: &'static str,
    pub gl: &'static str,
    pub gld: &'static str,
    pub e_mod: &'static str,
    pub od: &'static str,
    pub wt: &'static str,
    pub prover: &'static str,
    pub prover_int: &'static str,
    pub prover_cap: &'static str,
    pub prover_dbl: &'static str,
    pub imf: &'static str,
    pub mf_run: &'static str,
    pub cite_prove: &'static str,
    pub prover_mm: &'static str,
    pub nmm: &'static str,
    pub nkfmm: &'static str,
    pub mmf_label: &'static str,
    pub tmm: &'static str,
    pub pmm: &'static str,
    pub mm_hint: &'static str,
}

pub fn texts(lang: Lang) -> &'static MeterTexts {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
        Lang::Pt => &PT,
    }
}

pub fn missing_name(lang: Lang, key: &str) -> &'static str {
    let c = texts(lang);
    match key {
        "iv" => "IV",
        "mro" => c.mro,
        "mrc" => c.mrc,
        "d" => c.density,
        "d_t" => c.d_t,
        "runs" => c.runs,
        "bpv" => c.bpv,
        "nkf" => c.nkf,
        "pulses" => c.pulses,
        "tp" => c.tp,
        "tm" => c.tm,
        "dp" => c.dp,
        "gl" => c.gl,
        "gld" => c.gld,
        "e" => c.e_mod,
        "od" => c.od,
        "wt" => c.wt,
        "td_rod" => c.td_rod,
        "nmm" => c.nmm,
        "nkfmm" => c.nkfmm,
        "mmf" => c.mmf_label,
        _ => c.t,
    }
}

static ES: MeterTexts = MeterTexts {
    title: "Tiquete de medidor",
    hint: "Lleva el volumen indicado por un medidor al volumen bruto y neto a la base, con el método discreto: un solo cálculo con los promedios del tiquete.",
    cite: "API MPMS 12.2 (2021), método discreto, con el CTL y el CPL de API MPMS 11.1-2004.",
    base: "Base",
    group: "Grupo de producto",
    volume_head: "Medidor",
    iv_mode: "Volumen indicado",
    iv_direct: "Escribir el IV",
    iv_readings: "Lecturas de apertura y cierre",
    roll: "Vuelta del contador (opcional)",
    roll_short: "Vuelta del contador",
    roll_hint: "Lectura en la que el contador vuelve a cero, por ejemplo 1000000 en uno de seis cifras. Se usa solo si el cierre es menor que la apertura: IV = (vuelta − MRo) + MRc.",
    roll_needed: "El cierre es menor que la apertura. Si el contador dio la vuelta, escribe la vuelta del contador.",
    iv: "Volumen indicado (IV)",
    mro: "Lectura de apertura (MRo)",
    mrc: "Lectura de cierre (MRc)",
    mf: "Factor del medidor (MF, opcional)",
    mf_hint: "Vacío: 1,0000, para cuando el factor K ya corrige el medidor (§9.6.3).",
    liquid_head: "Líquido",
    density: "Densidad",
    d_obs_option: "Observada",
    d_obs_short: "Densidad observada",
    d_t: "Temperatura de la densidad",
    d_p: "Presión de la densidad (opcional)",
    obs_hint: "La de un densímetro, o la de un hidrómetro ya corregida por el vidrio en Gravedad API (§9.2.1). Se lleva a la base con MPMS 11.1.",
    t: "Temperatura promedio en el medidor",
    t_short: "Temperatura",
    p: "Presión promedio en el medidor (opcional)",
    p_short: "Presión",
    avg_hint: "Promedios ponderados por flujo del tiquete, no por tiempo (§6.3).",
    sw: "Sedimentos y agua, % (opcional)",
    results: "Resultado",
    empty: "Escribe el volumen indicado, la densidad y la temperatura.",
    factors_head: "Factores",
    volumes_head: "Volúmenes",
    density_head: "Densidad",
    price: "Densidad de precio",
    reported: "Reportado",
    chain_note: "Cada factor entra redondeado (Tabla 7) y cada volumen se redondea antes del siguiente (Tabla 8), como en el ejemplo D.1. La segunda columna es el valor sin redondear.",
    missing: "Falta",
    bad_values: "Revisa los datos: el IV no puede ser negativo, el cierre debe ser mayor que la apertura, el MF mayor que 0 y el S&W menor de 100 %.",
    invalid: "La norma no define este caso: revisa la densidad, el grupo y la temperatura.",
    steps_meta: "Del volumen indicado al NSV",
    proving_head: "Prueba del medidor",
    proving_hint: "Escribe las corridas separadas por espacios o punto y coma. R = (máx − mín) / mín × 100 (§12.3).",
    runs_kind: "Qué se escribe",
    runs_imf: "Factores intermedios (IMF)",
    runs_pulses: "Pulsos (datos promedio)",
    runs: "Corridas",
    runs_count: "Corridas",
    max: "Máximo",
    min: "Mínimo",
    mf_mean: "MF, promedio de los IMF",
    range_ok: "Con {n} corridas el rango queda dentro del criterio de {x} % ({s}).",
    range_bad: "Con {n} corridas el rango pasa del criterio de {x} % ({s}).",
    annex_g: "Anexo G",
    other_runs: "Para otro número de corridas, el rango permitido está en la Tabla A.3 de la 1.ª edición de MPMS 13.2, que la app no trae (§12.3.1).",
    many_runs: "Con 12 corridas o más, considera la desviación estándar en lugar del rango (§12.3.1): la da Estadística, en Tipo A.",
    wet: "Con más de 3 % de S&W, la densidad medida es la de la mezcla con agua, y el volumen puede llevar un error apreciable (§10.5 y Anexo C).",
    bad_prove: "Revisa la prueba: los pulsos, el factor K, el BPV, el MMF, E y WT deben ser mayores que cero, y el OD mayor que dos veces WT.",
    bad_runs: "Cada corrida debe ser mayor que cero.",
    bad_coefficient: "ya va en ×10⁻⁶; escribe 6,2, no 0,0000062.",
    per_pulse: "pulsos",
    prover_tank: "Tanque atmosférico (CPSp y CPLp = 1)",
    tank_hint: "En un tanque, el BPV de la corrida es SRu − SRl (Ec. 16).",
    cite_proving: "API MPMS 12.2 (2021) §12.2 y §12.3, Ec. 20 y 26 a 28.",
    st_iv: "Volumen indicado, cierre menos apertura",
    st_rhob: "Densidad a la base (RHObWA)",
    st_ctl: "CTL a 6 decimales",
    st_cpl: "CPL a 6 decimales",
    st_one_cmf: "va en 1: el factor compuesto (CMF) ya lo trae",
    st_one_pulse: "va en 1: el pulso del medidor ya viene compensado",
    st_gsv: "Volumen bruto estándar (GSV)",
    st_csw: "Corrección por sedimentos y agua (CSW)",
    st_nsv: "Volumen neto estándar (NSV)",
    st_swv: "Volumen de sedimentos y agua (SWV)",
    factor: "Tipo de factor",
    factor_mf: "MF, factor del medidor",
    factor_cmf: "CMF, factor compuesto",
    comp: "Medidor compensado",
    comp_no: "No",
    comp_t: "Por temperatura",
    comp_p: "Por presión",
    comp_tp: "Por temperatura y presión",
    comp_hint: "Con CMF, el CPL del tiquete es 1 (§9.6.4). Si el pulso ya trae el CTL o el CPL, ese factor va en 1 (§9.2.5). Con los dos en 1, la temperatura puede quedar vacía.",
    d_hid_option: "Hidrómetro",
    hid_hint: "Lectura del hidrómetro de vidrio (°API con 60 °F; kg/m³ con base métrica) y su temperatura: pasa por ASTM D1298 §10, con la corrección del vidrio.",
    prove_mode: "Qué se calcula",
    prove_rep: "Repetibilidad de las corridas",
    prove_run: "Corrida del probador",
    prove_run_hint: "Una corrida, o los promedios de las corridas con el método de datos promedio (Ec. 24). Con el método del factor intermedio, el MF es el promedio de los IMF de cada corrida.",
    bpv: "Volumen base del probador (BPV)",
    nkf: "Factor K nominal",
    pulses: "Pulsos del medidor",
    tp: "Temperatura en el probador",
    pp: "Presión en el probador (opcional)",
    tm: "Temperatura en el medidor",
    pm: "Presión en el medidor (opcional)",
    td_rod: "Temperatura de la varilla de los detectores",
    dp: "Densidad del líquido a la base (RHOb)",
    material: "Acero del probador",
    mat_carbon: "Acero al carbono",
    mat_304: "Inoxidable 304",
    mat_316: "Inoxidable 316",
    mat_174: "17-4PH",
    mat_other: "Otro",
    gl: "Coeficiente lineal GLp, ×10⁻⁶ (opcional)",
    gld: "Coeficiente de la varilla GLd, ×10⁻⁶",
    e_mod: "Módulo de elasticidad E (opcional)",
    od: "Diámetro exterior (OD)",
    wt: "Espesor de pared (WT)",
    prover: "Tipo de probador",
    prover_int: "Detectores internos (Ec. 4)",
    prover_cap: "Cautivo, con detectores externos",
    prover_dbl: "Doble pared (CPSp = 1)",
    imf: "IMF de la corrida",
    mf_run: "MF, datos promedio",
    cite_prove: "API MPMS 12.2 (2021) §9.5, §10.5 y §12.2, Ec. 4 a 9, 11, 14, 19 y 24; valores por defecto del acero de las Tablas 5 y 6.",
    prover_mm: "Medidor maestro",
    nmm: "Pulsos del medidor maestro",
    nkfmm: "Factor K nominal del maestro",
    mmf_label: "Factor del maestro (MMF)",
    tmm: "Temperatura en el maestro",
    pmm: "Presión en el maestro (opcional)",
    mm_hint: "Con medidor maestro, GSVmm = pulsos / NKF · MMF · CTLmm · CPLmm; el acero del probador no entra.",
};

static EN: MeterTexts = MeterTexts {
    title: "Meter ticket",
    hint: "Takes a meter's indicated volume to gross and net standard volume, with the discrete method: a single calculation with the ticket averages.",
    cite: "API MPMS 12.2 (2021), discrete method, with the CTL and CPL from API MPMS 11.1-2004.",
    base: "Base",
    group: "Product group",
    volume_head: "Meter",
    iv_mode: "Indicated volume",
    iv_direct: "Type the IV",
    iv_readings: "Opening and closing readings",
    roll: "Counter rollover (optional)",
    roll_short: "Counter rollover",
    roll_hint: "Reading at which the counter goes back to zero, for example 1000000 on a six-digit counter. Used only when the closing reading is less than the opening one: IV = (rollover − MRo) + MRc.",
    roll_needed: "The closing reading is less than the opening one. If the counter rolled over, enter the counter rollover.",
    iv: "Indicated volume (IV)",
    mro: "Opening reading (MRo)",
    mrc: "Closing reading (MRc)",
    mf: "Meter factor (MF, optional)",
    mf_hint: "Empty: 1.0000, for when the K factor already corrects the meter (§9.6.3).",
    liquid_head: "Liquid",
    density: "Density",
    d_obs_option: "Observed",
    d_obs_short: "Observed density",
    d_t: "Density temperature",
    d_p: "Density pressure (optional)",
    obs_hint: "From a density meter, or a hydrometer reading already corrected for the glass in API gravity (§9.2.1). It is taken to base with MPMS 11.1.",
    t: "Average temperature at the meter",
    t_short: "Temperature",
    p: "Average pressure at the meter (optional)",
    p_short: "Pressure",
    avg_hint: "Flow-weighted ticket averages, not time-weighted (§6.3).",
    sw: "Sediment and water, % (optional)",
    results: "Result",
    empty: "Type the indicated volume, the density and the temperature.",
    factors_head: "Factors",
    volumes_head: "Volumes",
    density_head: "Density",
    price: "Price density",
    reported: "Reported",
    chain_note: "Each factor enters rounded (Table 7) and each volume is rounded before the next one (Table 8), as in example D.1. The second column is the unrounded value.",
    missing: "Missing",
    bad_values: "Check the data: the IV cannot be negative, the closing reading must exceed the opening one, the MF must be above 0 and S&W under 100 %.",
    invalid: "The standard does not define this case: check the density, the group and the temperature.",
    steps_meta: "From indicated volume to NSV",
    proving_head: "Meter proving",
    proving_hint: "Type the runs separated by spaces or semicolons. R = (max − min) / min × 100 (§12.3).",
    runs_kind: "What is typed",
    runs_imf: "Intermediate meter factors (IMF)",
    runs_pulses: "Pulses (average data)",
    runs: "Runs",
    runs_count: "Runs",
    max: "Maximum",
    min: "Minimum",
    mf_mean: "MF, average of the IMFs",
    range_ok: "With {n} runs the range is within the {x} % criterion ({s}).",
    range_bad: "With {n} runs the range exceeds the {x} % criterion ({s}).",
    annex_g: "Annex G",
    other_runs: "For another number of runs, the allowed range is in Table A.3 of the 1st edition of MPMS 13.2, which the app does not include (§12.3.1).",
    many_runs: "With 12 or more runs, consider the standard deviation instead of the range (§12.3.1): Statistics gives it, under Type A.",
    wet: "With more than 3 % S&W, the measured density is that of the mixture with water, and the volume may carry a significant error (§10.5 and Annex C).",
    bad_prove: "Check the proving data: pulses, K factor, BPV, MMF, E and WT must be greater than zero, and OD greater than twice WT.",
    bad_runs: "Each run must be greater than zero.",
    bad_coefficient: "it is already in ×10⁻⁶; write 6.2, not 0.0000062.",
    per_pulse: "pulses",
    prover_tank: "Atmospheric tank (CPSp and CPLp = 1)",
    tank_hint: "In a tank, the BPV of the run is SRu − SRl (Eq. 16).",
    cite_proving: "API MPMS 12.2 (2021) §12.2 and §12.3, Eq. 20 and 26 to 28.",
    st_iv: "Indicated volume, closing minus opening",
    st_rhob: "Density at base (RHObWA)",
    st_ctl: "CTL to 6 decimals",
    st_cpl: "CPL to 6 decimals",
    st_one_cmf: "is 1: the composite meter factor (CMF) already carries it",
    st_one_pulse: "is 1: the meter pulse is already compensated",
    st_gsv: "Gross standard volume (GSV)",
    st_csw: "Sediment and water correction (CSW)",
    st_nsv: "Net standard volume (NSV)",
    st_swv: "Sediment and water volume (SWV)",
    factor: "Factor type",
    factor_mf: "MF, meter factor",
    factor_cmf: "CMF, composite meter factor",
    comp: "Compensated meter",
    comp_no: "No",
    comp_t: "For temperature",
    comp_p: "For pressure",
    comp_tp: "For temperature and pressure",
    comp_hint: "With a CMF, the ticket CPL is 1 (§9.6.4). If the pulse already carries the CTL or CPL, that factor is 1 (§9.2.5). With both at 1, the temperature can be left empty.",
    d_hid_option: "Hydrometer",
    hid_hint: "Glass hydrometer reading (°API with 60 °F; kg/m³ with a metric base) and its temperature: it goes through ASTM D1298 section 10, with the glass correction.",
    prove_mode: "What is calculated",
    prove_rep: "Repeatability of the runs",
    prove_run: "Prover run",
    prove_run_hint: "One run, or the run averages with the average data method (Eq. 24). With the intermediate factor method, the MF is the average of each run's IMF.",
    bpv: "Base prover volume (BPV)",
    nkf: "Nominal K factor",
    pulses: "Meter pulses",
    tp: "Prover temperature",
    pp: "Prover pressure (optional)",
    tm: "Meter temperature",
    pm: "Meter pressure (optional)",
    td_rod: "Detector rod temperature",
    dp: "Liquid density at base (RHOb)",
    material: "Prover steel",
    mat_carbon: "Carbon steel",
    mat_304: "Stainless 304",
    mat_316: "Stainless 316",
    mat_174: "17-4PH",
    mat_other: "Other",
    gl: "Linear coefficient GLp, ×10⁻⁶ (optional)",
    gld: "Rod coefficient GLd, ×10⁻⁶",
    e_mod: "Modulus of elasticity E (optional)",
    od: "Outside diameter (OD)",
    wt: "Wall thickness (WT)",
    prover: "Prover type",
    prover_int: "Internal detectors (Eq. 4)",
    prover_cap: "Captive displacer, external detectors",
    prover_dbl: "Double wall (CPSp = 1)",
    imf: "Run IMF",
    mf_run: "MF, average data",
    cite_prove: "API MPMS 12.2 (2021) sections 9.5, 10.5 and 12.2, Eq. 4 to 9, 11, 14, 19 and 24; default steel values from Tables 5 and 6.",
    prover_mm: "Master meter",
    nmm: "Master meter pulses",
    nkfmm: "Master meter nominal K factor",
    mmf_label: "Master meter factor (MMF)",
    tmm: "Master meter temperature",
    pmm: "Master meter pressure (optional)",
    mm_hint: "With a master meter, GSVmm = pulses / NKF · MMF · CTLmm · CPLmm; no prover steel enters.",
};

static PT: MeterTexts = MeterTexts {
    title: "Tíquete de medidor",
    hint: "Leva o volume indicado por um medidor ao volume bruto e líquido na base, com o método discreto: um só cálculo com as médias do tíquete.",
    cite: "API MPMS 12.2 (2021), método discreto, com o CTL e o CPL da API MPMS 11.1-2004.",
    base: "Base",
    group: "Grupo de produto",
    volume_head: "Medidor",
    iv_mode: "Volume indicado",
    iv_direct: "Escrever o IV",
    iv_readings: "Leituras de abertura e fechamento",
    roll: "Volta do contador (opcional)",
    roll_short: "Volta do contador",
    roll_hint: "Leitura em que o contador volta a zero, por exemplo 1000000 num de seis dígitos. Usa-se só se o fechamento for menor que a abertura: IV = (volta − MRo) + MRc.",
    roll_needed: "O fechamento é menor que a abertura. Se o contador deu a volta, escreva a volta do contador.",
    iv: "Volume indicado (IV)",
    mro: "Leitura de abertura (MRo)",
    mrc: "Leitura de fechamento (MRc)",
    mf: "Fator do medidor (MF, opcional)",
    mf_hint: "Vazio: 1,0000, para quando o fator K já corrige o medidor (§9.6.3).",
    liquid_head: "Líquido",
    density: "Densidade",
    d_obs_option: "Observada",
    d_obs_short: "Densidade observada",
    d_t: "Temperatura da densidade",
    d_p: "Pressão da densidade (opcional)",
    obs_hint: "A de um densímetro digital, ou a de um densímetro de vidro já corrigida pelo vidro em Gravidade API (§9.2.1). Leva-se à base com a MPMS 11.1.",
    t: "Temperatura média no medidor",
    t_short: "Temperatura",
    p: "Pressão média no medidor (opcional)",
    p_short: "Pressão",
    avg_hint: "Médias do tíquete ponderadas pela vazão, não pelo tempo (§6.3).",
    sw: "Sedimentos e água, % (opcional)",
    results: "Resultado",
    empty: "Escreva o volume indicado, a densidade e a temperatura.",
    factors_head: "Fatores",
    volumes_head: "Volumes",
    density_head: "Densidade",
    price: "Densidade de preço",
    reported: "Reportado",
    chain_note: "Cada fator entra arredondado (Tabela 7) e cada volume é arredondado antes do seguinte (Tabela 8), como no exemplo D.1. A segunda coluna é o valor sem arredondar.",
    missing: "Falta",
    bad_values: "Revise os dados: o IV não pode ser negativo, o fechamento deve ser maior que a abertura, o MF maior que 0 e o S&W menor que 100 %.",
    invalid: "A norma não define este caso: revise a densidade, o grupo e a temperatura.",
    steps_meta: "Do volume indicado ao NSV",
    proving_head: "Prova do medidor",
    proving_hint: "Escreva as corridas separadas por espaços ou ponto e vírgula. R = (máx − mín) / mín × 100 (§12.3).",
    runs_kind: "O que se escreve",
    runs_imf: "Fatores intermediários (IMF)",
    runs_pulses: "Pulsos (dados médios)",
    runs: "Corridas",
    runs_count: "Corridas",
    max: "Máximo",
    min: "Mínimo",
    mf_mean: "MF, média dos IMF",
    range_ok: "Com {n} corridas a faixa fica dentro do critério de {x} % ({s}).",
    range_bad: "Com {n} corridas a faixa passa do critério de {x} % ({s}).",
    annex_g: "Anexo G",
    other_runs: "Para outro número de corridas, a faixa permitida está na Tabela A.3 da 1.ª edição da MPMS 13.2, que o app não traz (§12.3.1).",
    many_runs: "Com 12 corridas ou mais, considere o desvio padrão em vez da faixa (§12.3.1): Estatística o calcula, em Tipo A.",
    wet: "Com mais de 3 % de S&W, a densidade medida é a da mistura com água, e o volume pode ter um erro apreciável (§10.5 e Anexo C).",
    bad_prove: "Revise a prova: os pulsos, o fator K, o BPV, o MMF, E e WT devem ser maiores que zero, e o OD maior que duas vezes WT.",
    bad_runs: "Cada corrida deve ser maior que zero.",
    bad_coefficient: "já vai em ×10⁻⁶; escreva 6,2, não 0,0000062.",
    per_pulse: "pulsos",
    prover_tank: "Tanque atmosférico (CPSp e CPLp = 1)",
    tank_hint: "Num tanque, o BPV da corrida é SRu − SRl (Eq. 16).",
    cite_proving: "API MPMS 12.2 (2021) §12.2 e §12.3, Eq. 20 e 26 a 28.",
    st_iv: "Volume indicado, fechamento menos abertura",
    st_rhob: "Densidade na base (RHObWA)",
    st_ctl: "CTL com 6 decimais",
    st_cpl: "CPL com 6 decimais",
    st_one_cmf: "vale 1: o fator composto (CMF) já o traz",
    st_one_pulse: "vale 1: o pulso do medidor já vem compensado",
    st_gsv: "Volume bruto padrão (GSV)",
    st_csw: "Correção de sedimentos e água (CSW)",
    st_nsv: "Volume líquido padrão (NSV)",
    st_swv: "Volume de sedimentos e água (SWV)",
    factor: "Tipo de fator",
    factor_mf: "MF, fator do medidor",
    factor_cmf: "CMF, fator composto",
    comp: "Medidor compensado",
    comp_no: "Não",
    comp_t: "Por temperatura",
    comp_p: "Por pressão",
    comp_tp: "Por temperatura e pressão",
    comp_hint: "Com CMF, o CPL do tíquete é 1 (§9.6.4). Se o pulso já traz o CTL ou o CPL, esse fator é 1 (§9.2.5). Com os dois em 1, a temperatura pode ficar vazia.",
    d_hid_option: "Densímetro de vidro",
    hid_hint: "Leitura do densímetro de vidro (°API com 60 °F; kg/m³ com base métrica) e sua temperatura: passa pela ASTM D1298 §10, com a correção do vidro.",
    prove_mode: "O que se calcula",
    prove_rep: "Repetibilidade das corridas",
    prove_run: "Corrida do provador",
    prove_run_hint: "Uma corrida, ou as médias das corridas com o método de dados médios (Eq. 24). Com o método do fator intermediário, o MF é a média dos IMF de cada corrida.",
    bpv: "Volume base do provador (BPV)",
    nkf: "Fator K nominal",
    pulses: "Pulsos do medidor",
    tp: "Temperatura no provador",
    pp: "Pressão no provador (opcional)",
    tm: "Temperatura no medidor",
    pm: "Pressão no medidor (opcional)",
    td_rod: "Temperatura da haste dos detectores",
    dp: "Densidade do líquido na base (RHOb)",
    material: "Aço do provador",
    mat_carbon: "Aço carbono",
    mat_304: "Inoxidável 304",
    mat_316: "Inoxidável 316",
    mat_174: "17-4PH",
    mat_other: "Outro",
    gl: "Coeficiente linear GLp, ×10⁻⁶ (opcional)",
    gld: "Coeficiente da haste GLd, ×10⁻⁶",
    e_mod: "Módulo de elasticidade E (opcional)",
    od: "Diâmetro externo (OD)",
    wt: "Espessura da parede (WT)",
    prover: "Tipo de provador",
    prover_int: "Detectores internos (Eq. 4)",
    prover_cap: "Deslocador cativo, detectores externos",
    prover_dbl: "Parede dupla (CPSp = 1)",
    imf: "IMF da corrida",
    mf_run: "MF, dados médios",
    cite_prove: "API MPMS 12.2 (2021) §9.5, §10.5 e §12.2, Eq. 4 a 9, 11, 14, 19 e 24; valores padrão do aço das Tabelas 5 e 6.",
    prover_mm: "Medidor mestre",
    nmm: "Pulsos do medidor mestre",
    nkfmm: "Fator K nominal do mestre",
    mmf_label: "Fator do mestre (MMF)",
    tmm: "Temperatura no mestre",
    pmm: "Pressão no mestre (opcional)",
    mm_hint: "Com medidor mestre, GSVmm = pulsos / NKF · MMF · CTLmm · CPLmm; o aço do provador não entra.",
};

/// Parámetros del enlace (`?pantalla=medidor&…`): `base` (`60F`, `15C`, `20C`), `iv` o `mro` y
/// `mrc` (lecturas), `vuelta` (vuelta del contador), `mf`, `d`, `ud` (`api`, `dr`, `d15`, `d20`, `obs`), `td` y `pd` (de la
/// densidad observada), `grupo`, `t`, `p`, `up` (`psi`, `kpa`, `bar`), `sw`, `corridas` y
/// `tipo` (`imf`, `pulsos`); `factor` (`mf`, `cmf`), `comp` (`no`, `t`, `p`, `tp`); la prueba con
/// `prueba` (`rep`, `run`), `probador` (`interno`, `cautivo`, `doble`, `tanque`), `bpv`, `nkf`, `pulsos`,
/// `tp`, `pp`, `tm`, `pm`, `tdr`, `dp`, `mat` (`carbono`, `inox304`, `inox316`, `17-4ph`, `otro`),
/// `gl` y `gld` (×10⁻⁶), `e`, `od` y `wt`; con `probador=maestro`, `nmm`, `nkfmm` y `mmf`. Un valor que no sirve se ignora y se reporta por su
/// nombre.
pub const METER_LINK_PARAMS: [&str; 39] = [
    "base", "iv", "mro", "mrc", "vuelta", "mf", "d", "ud", "td", "pd", "grupo", "t", "p", "up",
    "sw", "corridas", "tipo", "factor", "comp", "prueba", "bpv", "nkf", "pulsos", "tp", "pp", "tm",
    "pm", "tdr", "dp", "mat", "gl", "gld", "e", "od", "wt", "probador", "nmm", "nkfmm", "mmf",
];

impl MeterForm {
    /// Datos borrados para escribir otro caso; quedan la base, las unidades y las opciones.
    pub fn cleared(&self) -> Self {
        Self {
            iv: String::new(),
            mro: String::new(),
            mrc: String::new(),
            roll: String::new(),
            mf: String::new(),
            d: String::new(),
            d_t: String::new(),
            d_p: String::new(),
            t: String::new(),
            p: String::new(),
            sw: String::new(),
            runs: String::new(),
            bpv: String::new(),
            nkf: String::new(),
            pulses: String::new(),
            tp: String::new(),
            pp: String::new(),
            tm: String::new(),
            pm: String::new(),
            td_rod: String::new(),
            dp: String::new(),
            gl: String::new(),
            gld: String::new(),
            e: String::new(),
            od: String::new(),
            wt: String::new(),
            nmm: String::new(),
            nkfmm: String::new(),
            mmf: String::new(),
            ..self.clone()
        }
    }

    /// Enlace con los datos de Medidor (lo lee `meter_from_query`). Con lecturas del contador
    /// van `mro`, `mrc` y `vuelta`; si no, `iv`.
    pub fn to_query(&self) -> String {
        let readings = self.iv_mode == "lecturas";
        let (iv, mro, mrc, roll) = if readings {
            ("", self.mro.as_str(), self.mrc.as_str(), self.roll.as_str())
        } else {
            (self.iv.as_str(), "", "", "")
        };
        build_query(&[
            ("pantalla", "medidor"),
            ("base", &self.base),
            ("iv", iv),
            ("mro", mro),
            ("mrc", mrc),
            ("vuelta", roll),
            ("mf", &self.mf),
            ("d", &self.d),
            ("ud", &self.d_unit),
            ("td", &self.d_t),
            ("pd", &self.d_p),
            ("grupo", &self.group),
            ("t", &self.t),
            ("p", &self.p),
            ("up", &self.p_unit),
            ("sw", &self.sw),
            ("corridas", &self.runs),
            ("tipo", &self.runs_kind),
            ("factor", &self.factor),
            ("comp", &self.comp),
            ("prueba", &self.prove),
            ("probador", &self.prover),
            ("bpv", &self.bpv),
            ("nkf", &self.nkf),
            ("pulsos", &self.pulses),
            ("tp", &self.tp),
            ("pp", &self.pp),
            ("tm", &self.tm),
            ("pm", &self.pm),
            ("tdr", &self.td_rod),
            ("dp", &self.dp),
            ("mat", &self.material),
            ("gl", &self.gl),
            ("gld", &self.gld),
            ("e", &self.e),
            ("od", &self.od),
            ("wt", &self.wt),
            ("nmm", &self.nmm),
            ("nkfmm", &self.nkfmm),
            ("mmf", &self.mmf),
        ])
    }
}

pub fn meter_from_query(query: &str) -> (MeterForm, Vec<&'static str>) {
    let mut f = MeterForm::default();
    let mut problems = Vec::new();
    for pair in query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
    {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(key) = url_decode(k) else { continue };
        let Some(name) = METER_LINK_PARAMS.iter().copied().find(|x| *x == key) else {
            continue;
        };
        let v = url_decode(v)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        let choice: Option<&[&str]> = match name {
            "base" => Some(&["60F", "15C", "20C"]),
            "ud" => Some(&["api", "dr", "d15", "d20", "obs", "hid"]),
            "factor" => Some(&["mf", "cmf"]),
            "comp" => Some(&["no", "t", "p", "tp"]),
            "prueba" => Some(&["rep", "run"]),
            "mat" => Some(&["carbono", "inox304", "inox316", "17-4ph", "otro"]),
            "probador" => Some(&["interno", "cautivo", "doble", "tanque", "maestro"]),
            "grupo" => Some(&["crudo", "producto", "lubricante"]),
            "up" => Some(&["psi", "kpa", "bar"]),
            "tipo" => Some(&["imf", "pulsos"]),
            _ => None,
        };
        let ok = match (name, choice) {
            (_, Some(allowed)) => {
                let u = if name == "base" {
                    v.to_uppercase()
                } else {
                    v.to_lowercase()
                };
                let ok = allowed.contains(&u.as_str());
                if ok {
                    match name {
                        "base" => f.base = u,
                        "ud" => f.d_unit = u,
                        "grupo" => f.group = u,
                        "up" => f.p_unit = u,
                        "factor" => f.factor = u,
                        "comp" => f.comp = u,
                        "prueba" => f.prove = u,
                        "mat" => f.material = u,
                        "probador" => f.prover = u,
                        _ => f.runs_kind = u,
                    }
                }
                ok
            }
            ("corridas", None) => {
                let ok = v.chars().count() <= 400 && parse_runs(&v).is_ok();
                if ok {
                    f.runs = v;
                }
                ok
            }
            (_, None) => {
                let ok = v.chars().count() <= 24 && parse_num(&v).is_some();
                if ok {
                    match name {
                        "iv" => f.iv = v,
                        "mro" => {
                            f.mro = v;
                            f.iv_mode = "lecturas".into();
                        }
                        "mrc" => {
                            f.mrc = v;
                            f.iv_mode = "lecturas".into();
                        }
                        "vuelta" => f.roll = v,
                        "mf" => f.mf = v,
                        "d" => f.d = v,
                        "td" => f.d_t = v,
                        "pd" => f.d_p = v,
                        "t" => f.t = v,
                        "bpv" => f.bpv = v,
                        "nkf" => f.nkf = v,
                        "pulsos" => f.pulses = v,
                        "tp" => f.tp = v,
                        "pp" => f.pp = v,
                        "tm" => f.tm = v,
                        "pm" => f.pm = v,
                        "tdr" => f.td_rod = v,
                        "dp" => f.dp = v,
                        "gl" => f.gl = v,
                        "gld" => f.gld = v,
                        "e" => f.e = v,
                        "od" => f.od = v,
                        "wt" => f.wt = v,
                        "nmm" => f.nmm = v,
                        "nkfmm" => f.nkfmm = v,
                        "mmf" => f.mmf = v,
                        "p" => f.p = v,
                        _ => f.sw = v,
                    }
                }
                ok
            }
        };
        if !ok && !problems.contains(&name) {
            problems.push(name);
        }
    }
    // Una unidad de densidad que no va con la base (por ejemplo kg/m³ a 15 °C con base 20 °C)
    // no se toma callada como otra: se nombra en el aviso.
    let had_ud = query
        .trim_start_matches('?')
        .split('&')
        .any(|p| p.starts_with("ud="));
    if had_ud && f.density_unit() != f.d_unit && !problems.contains(&"ud") {
        problems.push("ud");
    }
    if !problems.is_empty() {
        // No se calcula con datos a medias (README, «Enlaces»).
        f.iv.clear();
        f.mro.clear();
        f.mrc.clear();
    }
    (f, problems)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Ejemplo D.1 de MPMS 12.2 por enlace (tablas de productos, sin corrección del vidrio).
    pub const D1: &str = "?pantalla=medidor&base=15C&iv=15892.594&mf=0.9989&d=844.15&ud=obs&td=22.05&grupo=producto&t=22.125&p=1034.21&up=kpa&sw=0.2";

    /// Pasos con hidrómetro: la lectura en °API, sin presión, y la cita de D1298.
    #[test]
    fn hydrometer_steps_use_its_unit_and_standard() {
        let (f, _) = meter_from_query("?pantalla=medidor&iv=1000&mf=1&d=33.2&ud=hid&td=77&t=80");
        let r = f.compute().unwrap();
        let st = meter_steps(Lang::Es, &f, &r);
        assert_eq!(st[0].data, "Hidrómetro = 33,2 °API; t = 77 °F");
        assert_eq!(st[0].section, "ASTM D1298 §10; MPMS 11.1");
        let inp = meter_inputs(Lang::Es, &f);
        assert!(
            inp.iter().any(|(_, v)| v == "33,2 °API (hidrómetro)"),
            "{inp:?}"
        );
        assert!(!inp.iter().any(|(_, v)| v.contains(";  ")));
    }

    #[test]
    fn example_d1_from_link() {
        let (f, p) = meter_from_query(D1);
        assert!(p.is_empty(), "{p:?}");
        let r = f.compute().unwrap();
        let fac = factor_rows(Lang::Es, &f, &r);
        assert_eq!(fac[0].rounded, "0,994062");
        assert_eq!(fac[1].rounded, "1,000783");
        assert_eq!(fac[2].rounded, "0,9989");
        assert_eq!(fac[3].rounded, "0,99800");
        let vol = volume_rows(Lang::En, &f, &r);
        let get = |u: &str| {
            vol.iter()
                .find(|x| x.unit.starts_with(u))
                .unwrap()
                .rounded
                .clone()
        };
        assert_eq!(get("GSV"), "15793.202");
        assert_eq!(get("NSV"), "15761.616");
        assert_eq!(get("SWV"), "31.586");
        let d = density_rows(Lang::En, &f, &r);
        assert_eq!(d[0].rounded, "849.139");
        assert_eq!(d[1].rounded, "849.1");
        let st = meter_steps(Lang::Pt, &f, &r);
        assert_eq!(st.last().unwrap().value, 31.586);
        // La cita va en el idioma de la pantalla.
        assert!(st.iter().any(|s| s.section.starts_with("MPMS 12.2 Eq. 13")));
        assert!(
            st.iter()
                .all(|s| !s.section.contains("Tabla ") && !s.section.contains(" y "))
        );
    }

    #[test]
    fn readings_and_repeatability() {
        // Las lecturas dan el mismo IV de D.1.
        let (f, p) = meter_from_query(&format!(
            "{}&mro=100000&mrc=115892.594",
            D1.replace("&iv=15892.594", "")
        ));
        assert!(p.is_empty(), "{p:?}");
        assert!(f.uses_readings());
        assert_eq!(f.compute().unwrap().gsv, 15_793.202);
        let (f, _) = meter_from_query("?mro=10&mrc=5&d=30&t=60");
        assert_eq!(f.compute(), Err(MeterProblem::BadValues));
        // Vuelta del contador: el mismo IV de D.1 con un contador de seis cifras que pasó por
        // cero (999 000 → 14 892,594).
        let (f, p) = meter_from_query(&format!(
            "{}&mro=999000&mrc=14892.594&vuelta=1000000",
            D1.replace("&iv=15892.594", "")
        ));
        assert!(p.is_empty(), "{p:?}");
        assert!(f.rolled_over());
        assert_eq!(f.compute().unwrap().gsv, 15_793.202);
        let st = meter_steps(Lang::Es, &f, &f.compute().unwrap());
        assert!(
            st[0].data.contains("Vuelta del contador = 1000000"),
            "{}",
            st[0].data
        );
        // Una vuelta que no pasa la apertura no sirve.
        let (f, _) = meter_from_query("?mro=10&mrc=5&vuelta=8&d=30&t=60");
        assert_eq!(f.compute(), Err(MeterProblem::BadValues));
        // Tablas F.2 (IMF) y F.1 (pulsos).
        let (f, _) = meter_from_query("?corridas=0.99321;0.99330;0.99337;0.99343;0.99319");
        let r = f.repeatability().unwrap().unwrap();
        let rows = repeat_rows(Lang::Es, &f, &r);
        assert_eq!(rows[3].rounded, "0,024");
        assert_eq!(rows[4].rounded, "0,9933");
        assert_eq!(rows[1].rounded, "0,993430");
        // IMF de E.2 (6 decimales): el máximo no pierde la última cifra.
        let (f2, _) = meter_from_query("?corridas=0.996735;0.996930;0.996719;0.996848;0.996755");
        let r2 = f2.repeatability().unwrap().unwrap();
        assert_eq!(repeat_rows(Lang::Es, &f2, &r2)[1].rounded, "0,996930");
        assert_eq!(
            repeat_verdict(Lang::Es, &r),
            (
                Some(true),
                "Con 5 corridas el rango queda dentro del criterio de 0,05 % (§12.3.1)."
                    .to_string()
            )
        );
        let (f, _) =
            meter_from_query("?tipo=pulsos&corridas=12234%2012232%2012237%2012237%2012233");
        let r = f.repeatability().unwrap().unwrap();
        let rows = repeat_rows(Lang::En, &f, &r);
        assert_eq!(rows[3].rounded, "0.041");
        assert_eq!(rows.len(), 4);
        let (f, _) = meter_from_query("?corridas=1.0");
        assert_eq!(f.repeatability(), Some(Err(MeterProblem::Missing("runs"))));
    }

    #[test]
    fn out_of_range_names_its_section() {
        let (f, _) = meter_from_query("?iv=100&d=30&t=400");
        let Err(MeterProblem::Invalid(e)) = f.compute() else {
            panic!("debía salir de rango");
        };
        let txt = i18n::error_text(Lang::Es, &crate::form::FormError::Range(e));
        assert!(txt.contains("§11.1.6.1 paso 1"), "{txt}");
        // Densidad fuera del grupo: la sección la agrega el núcleo.
        let (f, _) = meter_from_query("?base=15C&ud=d15&iv=100&d=400&t=20");
        let Err(MeterProblem::Invalid(e)) = f.compute() else {
            panic!("debía salir de rango");
        };
        let txt = i18n::error_text(Lang::En, &crate::form::FormError::Range(e));
        assert!(txt.contains("§11.1"), "{txt}");
    }

    #[test]
    fn hydrometer_and_composite_factor_d3() {
        let (f, p) = meter_from_query(
            "?iv=100000&factor=cmf&mf=1.0012&ud=hid&d=47.2&td=76&grupo=producto&t=77.52",
        );
        assert!(p.is_empty(), "{p:?}");
        let r = f.compute().unwrap();
        assert_eq!((r.ctl, r.cpl), (0.990875, 1.0));
        assert_eq!(r.gsv, 99_206.41);
        // D.4: compensado por temperatura.
        let (f, _) = meter_from_query(
            "?iv=95970&factor=cmf&mf=1.0009&comp=t&ud=hid&d=37.5&td=87&grupo=producto&t=60",
        );
        let r = f.compute().unwrap();
        assert_eq!(r.gsv, 96_056.37);
        // Los pasos dicen por qué CTL y CPL van en 1.
        let st = meter_steps(Lang::Es, &f, &r);
        let ctl = st
            .iter()
            .find(|x| x.what == texts(Lang::Es).st_ctl)
            .unwrap();
        let cpl = st
            .iter()
            .find(|x| x.what == texts(Lang::Es).st_cpl)
            .unwrap();
        assert!(ctl.section.contains("§9.2.5") && ctl.data.contains("compensado"));
        assert!(cpl.section.contains("§9.6.4") && cpl.data.contains("CMF"));
    }

    #[test]
    fn prover_run_e1_and_e2() {
        let (f, p) = meter_from_query(
            "?grupo=crudo&prueba=run&bpv=11.90482&nkf=1000&pulsos=11850.80&tp=78.61&pp=39.4\
             &tm=78.77&pm=44.5&dp=810.852&mat=carbono&od=20&wt=0.5",
        );
        assert!(p.is_empty(), "{p:?}");
        let r = f.prove_run().unwrap().unwrap();
        assert_eq!((r.gsvp, r.isvm, r.mf), (11.79701, 11.73822, 1.0050));
        let rows = prove_rows(Lang::Es, &r);
        assert_eq!(rows[4].rounded, "11,79701");
        // E.2, corrida 1: desplazador cautivo de inoxidable 316.
        let (f, p) = meter_from_query(
            "?grupo=producto&prueba=run&probador=cautivo&bpv=0.7109500&nkf=525&pulsos=374.650\
             &tp=85.41&pp=81.0&tm=85.42&pm=84.2&tdr=75.11&gld=0.8&dp=741.614&mat=inox316&od=20&wt=1.5",
        );
        assert!(p.is_empty(), "{p:?}");
        let r = f.prove_run().unwrap().unwrap();
        assert_eq!((r.ctsp, r.cpsp, r.imf), (1.000464, 1.000033, 0.996735));
        // E.4, corrida 1: medidor maestro.
        let (f, p) = meter_from_query(
            "?grupo=crudo&prueba=run&probador=maestro&nmm=22852&nkfmm=2000&mmf=1.0001&nkf=1000\
             &pulsos=11433&tp=85.82&pp=100.6&tm=85.77&pm=120.3&dp=873.171",
        );
        assert!(p.is_empty(), "{p:?}");
        let r = f.prove_run().unwrap().unwrap();
        assert_eq!((r.gsvp, r.isvm, r.imf), (11.30043, 11.30760, 0.999366));
        // Sin datos de la corrida no hay resultado; con el modo de repetibilidad tampoco.
        assert!(MeterForm::default().prove_run().is_none());
    }

    /// Tres corridas en 0,02 % (Anexo G), 12 o más con la desviación
    /// estándar y los demás casos con la edición de 13.2 que cita la norma.
    #[test]
    fn repeatability_criteria_by_runs() {
        let verdict = |q: &str| {
            let (f, p) = meter_from_query(q);
            assert!(p.is_empty(), "{p:?}");
            repeat_verdict(Lang::Es, &f.repeatability().unwrap().unwrap())
        };
        let (ok, text) = verdict("?corridas=1.0000;1.0001;1.0002");
        assert_eq!(ok, Some(true));
        assert!(text.contains("0,02 % (Anexo G)"), "{text}");
        assert_eq!(verdict("?corridas=1.0000;1.0001;1.0003").0, Some(false));
        let (ok, text) = verdict("?corridas=1.0000;1.0001;1.0002;1.0001");
        assert!(ok.is_none() && text.contains("1.ª edición"), "{text}");
        let twelve = ["1.0001"; 12].join(";");
        let (ok, text) = verdict(&format!("?corridas={twelve}"));
        assert!(
            ok.is_none() && text.contains("desviación estándar"),
            "{text}"
        );
    }

    /// Pulsos interpolados con sus tres decimales (Tabla 9): los de E.2.
    #[test]
    fn interpolated_pulses_keep_three_decimals() {
        let (f, _) =
            meter_from_query("?tipo=pulsos&corridas=374.650;374.579;374.650;374.613;374.634");
        let r = f.repeatability().unwrap().unwrap();
        let rows = repeat_rows(Lang::Es, &f, &r);
        assert_eq!(
            (&*rows[1].rounded, &*rows[2].rounded),
            ("374,650", "374,579")
        );
    }

    /// Ejemplo D.4 como lo imprime la norma, sin temperatura en el medidor. Sin CMF sí hace falta.
    #[test]
    fn example_d4_without_meter_temperature() {
        let q = "?iv=95970&mf=1.0009&comp=t&ud=hid&d=37.5&td=87&grupo=producto&factor=";
        let (f, _) = meter_from_query(&format!("{q}cmf"));
        let r = f.compute().unwrap();
        assert_eq!(r.gsv, 96_056.37);
        let rows = factor_rows(Lang::Es, &f, &r);
        assert_eq!(
            (&*rows[0].raw, &*rows[1].raw),
            ("1,000000000", "1,000000000")
        );
        assert!(
            meter_inputs(Lang::Es, &f)
                .iter()
                .all(|(k, _)| k != "Temperatura")
        );
        let (f, _) = meter_from_query(&format!("{q}mf"));
        assert_eq!(f.compute(), Err(MeterProblem::Missing("t")));
    }

    /// La mitad exacta sube en el IV (§6.2.2 a).
    #[test]
    fn indicated_volume_rounds_the_half_up() {
        let (f, _) = meter_from_query("?iv=145311.705&d=40&t=60");
        let r = f.compute().unwrap();
        assert_eq!(volume_rows(Lang::Es, &f, &r)[0].rounded, "145311,71");
    }

    #[test]
    fn wet_oil_has_a_warning() {
        let note = |sw: &str| {
            let (f, _) = meter_from_query(&format!("?iv=100000&d=35&t=80&sw={sw}"));
            assert!(f.compute().is_ok());
            wet_note(Lang::Es, &f)
        };
        assert!(note("12").unwrap().contains("Anexo C"));
        assert_eq!(note("3"), None);
    }

    const E1: &str = "?grupo=crudo&prueba=run&bpv=11.90482&nkf=1000&pulsos=11850.80&tp=78.61\
                      &pp=39.4&tm=78.77&pm=44.5&dp=810.852&mat=carbono&od=20&wt=0.5";

    /// Un GLp escrito como lo imprime la norma dejaba el CTSp en 1 sin aviso.
    #[test]
    fn coefficients_are_in_millionths() {
        let run = |q: &str| meter_from_query(&format!("{E1}{q}")).0.prove_run().unwrap();
        assert_eq!(run("&gl=6.2").unwrap().ctsp, 1.000346);
        for bad in ["0.0000062", "-6", "0"] {
            let e = run(&format!("&gl={bad}")).unwrap_err();
            assert_eq!(e, MeterProblem::Coefficient("gl"));
            assert_eq!(
                problem_text(Lang::Es, &e).unwrap(),
                "GLp: ya va en ×10⁻⁶; escribe 6,2, no 0,0000062."
            );
        }
        assert_eq!(
            run("&probador=cautivo&tdr=75&gld=0.0000008"),
            Err(MeterProblem::Coefficient("gld"))
        );
        // Con medidor maestro el acero no entra, tampoco uno que quedó escrito.
        assert!(run("&probador=maestro&nmm=22852&nkfmm=2000&mmf=1&gl=-6").is_ok());
    }

    /// Los datos malos de la prueba tienen su propio mensaje, no el del tiquete.
    #[test]
    fn proving_problems_have_their_own_text() {
        let e = meter_from_query(&E1.replace("nkf=1000", "nkf=0"))
            .0
            .prove_run()
            .unwrap()
            .unwrap_err();
        assert!(problem_text(Lang::Es, &e).unwrap().contains("factor K"));
        let e = meter_from_query("?corridas=1.0;0")
            .0
            .repeatability()
            .unwrap()
            .unwrap_err();
        assert!(
            problem_text(Lang::Es, &e)
                .unwrap()
                .starts_with("Cada corrida")
        );
        // Presión negativa: cuenta como 0 en los dos factores.
        let r = meter_from_query(&E1.replace("pp=39.4", "pp=-39.4"))
            .0
            .prove_run()
            .unwrap()
            .unwrap();
        assert_eq!((r.cpsp, r.cplp), (1.0, 1.0));
    }

    /// Tanque atmosférico (E.3, corrida 1): sin presión ni pared aunque queden escritas.
    #[test]
    fn atmospheric_tank_has_no_pressure_factors() {
        let (f, p) = meter_from_query(
            "?grupo=producto&prueba=run&probador=tanque&bpv=1001.5&nkf=200&pulsos=200327&tp=76.77\
             &pp=39&tm=76.58&pm=44.2&dp=852.576",
        );
        assert!(p.is_empty(), "{p:?}");
        let r = f.prove_run().unwrap().unwrap();
        assert_eq!((r.ctsp, r.cpsp, r.cplp), (1.000312, 1.0, 1.0));
        assert_eq!(r.gsvp, 994.0695);
        assert_eq!(meter_from_query(&f.to_query()).0.prover, "tanque");
    }

    /// Al cambiar la base no queda nada en la unidad anterior; al cambiar la presión, tampoco E.
    #[test]
    fn unit_changes_clear_the_proving_data() {
        let (mut f, _) = meter_from_query(&format!(
            "{E1}&probador=cautivo&tdr=75&gl=6.2&gld=0.8&e=30000000&nkfmm=2000&vuelta=1000000"
        ));
        f.set_p_unit("psi".into());
        assert_eq!(f.e, "30000000");
        f.set_p_unit("bar".into());
        assert_eq!(f.e, "");
        f.set_base("60F".into());
        assert_eq!(f.dp, "810.852");
        f.set_base("15C".into());
        for x in [
            &f.dp, &f.td_rod, &f.gl, &f.gld, &f.nkf, &f.nkfmm, &f.bpv, &f.roll,
        ] {
            assert_eq!(x, "");
        }
        // Lo que no depende de la base se queda.
        assert_eq!((&*f.pulses, &*f.od), ("11850.80", "20"));
        assert_eq!(
            per_degree(texts(Lang::Es).gl, f.base()),
            "Coeficiente lineal GLp, ×10⁻⁶ /°C (opcional)"
        );
    }

    #[test]
    fn link_problems() {
        let (f, p) = meter_from_query("?base=10C&ud=x&iv=abc&up=atm");
        assert_eq!(p, vec!["base", "ud", "iv", "up"]);
        assert_eq!(f, MeterForm::default());
        let (f, _) = meter_from_query("?base=15C&ud=api");
        // El °API no es unidad de la base de 15 °C: se usa la primera de esa base.
        assert_eq!(f.density_unit(), "d15");
    }
}
