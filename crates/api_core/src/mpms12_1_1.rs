//! API MPMS 12.1.1 (4.ª ed., 2019) / EI HM 1 parte 1: cantidades estáticas en tanques
//! cilíndricos verticales en tierra.
//!
//! Secuencia de §14.2: TOV → GOV → GSV → NSV → peso (NSW) o masa (NSM).
//!
//! - GOV de tanque en tierra (§9.2): se resta el agua libre, se corrige por la temperatura de
//!   la pared (CTSh, §9.2.3) y se suma el ajuste o la corrección del techo flotante (§9.2.4).
//! - GSV = GOV × CTPL, con el CTPL de MPMS 11.1-2004 a presión atmosférica (§10).
//! - TCV = GSV + agua libre (§10.3).
//! - NSV = GSV × CSW y volumen de S&W = GSV − NSV (§11).
//! - Peso o masa = NSV × densidad en aire o en vacío, con los factores de MPMS 11.5 (§12).
//!
//! Redondeo (§6 y §14.2 i): los volúmenes se encadenan sin redondear y solo se redondea lo
//! que se reporta. Los factores CTSh, CTPL y CSW entran a la cadena redondeados a 5
//! decimales, como en los ejemplos del Anexo A; la temperatura de la pared, al grado entero
//! (Tabla 1). Los factores de masa por volumen entran con los decimales de la Tabla 6.
//!
//! Buques (§9.3, Ec. 4): GOV = (TOV ± corrección de trimado o escora) − agua libre, sin CTSh
//! (§9.2.3.7) ni techo; el resto de la secuencia es igual (ejemplo A.4).

use crate::calculator::{self, BaseKind, TempUnit, VcfInput};
use crate::d1298::Base;
use crate::mpms11_1::{self as m, Group, OutOfRange, PressureUnit, RangeError, Result};
use crate::mpms11_5::{self as q, DensityBasis};
use crate::norm::{Cite, Cited, Norm};

/// Redondeo de MPMS 12.1.1 (§6.2): la mitad sube.
fn round_half_up(x: f64, inc: f64) -> f64 {
    Norm::Mpms12_1_1.round(x, inc)
}

/// Base de los volúmenes: barriles a 60 °F, o metros cúbicos a 15 o 20 °C.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TankBase {
    /// Barriles a 60 °F; temperaturas en °F.
    F60,
    /// Metros cúbicos a 15 °C; temperaturas en °C.
    C15,
    /// Metros cúbicos a 20 °C; temperaturas en °C.
    C20,
}

impl TankBase {
    /// Incremento de los volúmenes (Tabla 1): bbl .xx, m³ .xxx.
    pub fn volume_increment(self) -> f64 {
        match self {
            TankBase::F60 => 0.01,
            TankBase::C15 | TankBase::C20 => 0.001,
        }
    }

    /// Temperatura de referencia de la pared por omisión: la de la base.
    pub fn default_shell_ref(self) -> f64 {
        match self {
            TankBase::F60 => 60.0,
            TankBase::C15 => 15.0,
            TankBase::C20 => 20.0,
        }
    }

    fn temp_unit(self) -> TempUnit {
        match self {
            TankBase::F60 => TempUnit::F,
            TankBase::C15 | TankBase::C20 => TempUnit::C,
        }
    }

    fn vcf_base(self) -> Base {
        match self {
            TankBase::F60 => Base::F60,
            TankBase::C15 => Base::C15,
            TankBase::C20 => Base::C20,
        }
    }
}

/// Material de la pared, con su coeficiente lineal de expansión (Anexo D, Tabla D.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Material {
    CarbonSteel,
    Stainless304,
    Stainless316,
    Monel,
    /// Coeficiente escrito por el usuario, en 1/°F con base 60 °F o en 1/°C con base métrica.
    Custom(f64),
}

impl Material {
    pub const PRESETS: [Material; 4] = [
        Material::CarbonSteel,
        Material::Stainless304,
        Material::Stainless316,
        Material::Monel,
    ];

    /// α lineal en la unidad de temperatura de la base.
    pub fn alpha(self, base: TankBase) -> f64 {
        let (f, c) = match self {
            Material::CarbonSteel => (0.00000620, 0.0000112),
            Material::Stainless304 => (0.00000961, 0.0000173),
            Material::Stainless316 => (0.00000899, 0.0000160),
            Material::Monel => (0.00000772, 0.0000139),
            Material::Custom(a) => (a, a),
        };
        match base {
            TankBase::F60 => f,
            TankBase::C15 | TankBase::C20 => c,
        }
    }
}

/// Corrección por la temperatura de la pared (§9.2.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shell {
    /// Temperatura ambiente; `None` si el tanque está aislado (TSh = TL, §9.2.3.3).
    pub ambient: Option<f64>,
    /// Temperatura de la pared con la que se hizo la tabla de aforo (TShREF).
    pub reference: f64,
    pub material: Material,
}

/// Techo flotante (§9.2.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Roof {
    None,
    /// Ajuste (FRA) en la unidad de volumen de la base, con su signo: la tabla de aforo ya
    /// descontó el techo con una densidad de referencia.
    Adjustment(f64),
    /// Corrección (FRC) a partir del peso del techo, en libras con base 60 °F o en kilogramos
    /// con base métrica: la tabla no descontó el techo. Siempre negativa (Anexo C.2).
    Weight(f64),
    /// Ajuste (FRA) calculado con lo que dice la tabla de aforo (Anexo C.1): la gravedad API
    /// observada de referencia con que la tabla descontó el techo y los barriles que se restan
    /// por cada 1,0 °API por encima de ella (y se suman por debajo). Solo con base 60 °F.
    Reference {
        api_ref: f64,
        bbl_per_api: f64,
    },
}

/// Toneladas en que se reporta el peso o la masa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tons {
    Metric,
    Long,
    Short,
}

impl Tons {
    pub const ALL: [Tons; 3] = [Tons::Metric, Tons::Long, Tons::Short];

    fn kg(self) -> f64 {
        match self {
            Tons::Metric => q::MT_KG,
            Tons::Long => q::LT_KG,
            Tons::Short => q::ST_KG,
        }
    }
}

/// Datos de un tanque en tierra o de la cisterna de un buque (Tabla 2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TankInput {
    pub base: TankBase,
    /// Cisterna de buque (§9.3): sin CTSh ni techo, con corrección de trimado o escora.
    pub vessel: bool,
    /// Volumen total observado, de la tabla de aforo.
    pub tov: f64,
    /// Buque: corrección de trimado o escora en volumen, con su signo (0 si se corrigió el
    /// nivel antes de entrar a la tabla). En tierra, 0.
    pub trim: f64,
    /// Agua libre, de la tabla de aforo con su nivel.
    pub free_water: f64,
    /// Densidad a la base: °API o densidad relativa a 60 °F, o kg/m³ a 15 o 20 °C.
    pub density: f64,
    pub density_kind: BaseKind,
    pub group: Group,
    /// Temperatura promedio del líquido, en °F (base 60 °F) o °C (base métrica).
    pub liquid_t: f64,
    /// `None`: no se aplica CTSh (CTSh = 1, §9.2.3.6).
    pub shell: Option<Shell>,
    pub roof: Roof,
    /// Porcentaje de sedimentos y agua.
    pub sw_percent: f64,
    /// Peso en aire (`true`) o masa en vacío (`false`).
    pub in_air: bool,
    pub tons: Tons,
}

/// Resultado de la secuencia de §14.2, sin redondear salvo los factores.
#[derive(Debug, Clone, PartialEq)]
pub struct TankResult {
    /// Temperatura de la pared, redondeada al grado entero (`None` sin CTSh).
    pub shell_t: Option<f64>,
    /// Temperatura de la pared sin redondear (Ec. 3, o la del líquido si está aislado).
    pub shell_t_raw: Option<f64>,
    /// Coeficiente lineal usado (`None` sin CTSh).
    pub alpha: Option<f64>,
    /// CTSh redondeado a 5 decimales (1 sin CTSh).
    pub ctsh: f64,
    /// CTSh sin redondear.
    pub ctsh_raw: f64,
    /// TOV − agua libre.
    pub tov_less_fw: f64,
    /// (TOV − agua libre) × CTSh.
    pub after_ctsh: f64,
    /// Ajuste o corrección del techo, con su signo (0 sin techo).
    pub roof: f64,
    /// Densidad en aire con que se calculó la corrección del techo (lb/gal o kg/m³), redondeada.
    pub roof_density: Option<f64>,
    /// Con el FRA del Anexo C.1: °API observada a la temperatura del tanque, a 0,1.
    pub roof_api_obs: Option<f64>,
    /// Buque: TOV corregido por trimado o escora (TOV ± corrección).
    pub tov_trimmed: f64,
    /// Cisterna de buque (§9.3).
    pub vessel: bool,
    pub gov: f64,
    /// CTPL redondeado a 5 decimales (MPMS 11.1).
    pub ctpl: f64,
    pub vcf: calculator::Vcf,
    pub gsv: f64,
    pub tcv: f64,
    /// CSW redondeado a 5 decimales.
    pub csw: f64,
    /// CSW sin redondear.
    pub csw_raw: f64,
    pub nsv: f64,
    pub sw_volume: f64,
    /// Toneladas por unidad de volumen de la base, en aire o en vacío (Tabla 6, x.xxxxx).
    pub mass_factor: f64,
    /// El mismo factor sin redondear.
    pub mass_factor_raw: f64,
    /// Peso (NSW) o masa (NSM) neta, en las toneladas pedidas.
    pub net_mass: f64,
    pub densities: q::Densities,
    /// Con base 20 °C, densidad en vacío a 20 °C (kg/m³) con que se pasa a 15 °C.
    pub kgm3_20: Option<f64>,
}

/// Kilogramos por m³ de la base métrica, en aire o en vacío. A 15 °C es la densidad de 11.5.3
/// (Ec. 14 en aire). A 20 °C la masa es la misma que la del volumen llevado a 15 °C, así que
/// por m³ a 20 °C vale la de 15 °C × ρ20/ρ15.
fn per_m3(dens: &q::Densities, kgm3_20: Option<f64>, in_air: bool) -> f64 {
    let d15 = if in_air {
        q::air_density(dens.kgm3_15)
    } else {
        dens.kgm3_15
    };
    match kgm3_20 {
        Some(d20) => d15 * d20 / dens.kgm3_15,
        None => d15,
    }
}

/// Temperatura de la pared de un tanque sin aislar (Ec. 3), sin redondear.
pub fn shell_temperature(liquid: f64, ambient: f64) -> f64 {
    (7.0 * liquid + ambient) / 8.0
}

/// CTSh (Ec. 2) sin redondear: 1 + 2αΔT + α²ΔT², ΔT = TSh − TShREF.
pub fn ctsh(shell_t: f64, reference: f64, alpha: f64) -> f64 {
    let dt = shell_t - reference;
    1.0 + 2.0 * alpha * dt + (alpha * dt).powi(2)
}

/// CSW (Ec. 8) sin redondear.
pub fn csw(sw_percent: f64) -> f64 {
    (100.0 - sw_percent) / 100.0
}

fn finite(xs: &[f64]) -> Result<()> {
    if xs.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(OutOfRange(RangeError::MissingValue))
    }
}

/// Secuencia de §14.2 para un tanque en tierra.
pub fn tank(input: &TankInput) -> Result<TankResult> {
    finite(&[
        input.tov,
        input.trim,
        input.free_water,
        input.density,
        input.liquid_t,
        input.sw_percent,
    ])?;
    let tov_trimmed = input.tov + input.trim;
    if input.tov < 0.0
        || input.free_water < 0.0
        || input.free_water > tov_trimmed
        || !(0.0..100.0).contains(&input.sw_percent)
        // §9.2.3.7: en buques no hay CTSh ni techo; en tierra no hay trimado.
        || (input.vessel && (input.shell.is_some() || input.roof != Roof::None))
        || (!input.vessel && input.trim != 0.0)
    {
        return Err(OutOfRange(RangeError::InvalidReading));
    }
    let base = input.base;
    // MPMS 11.1: densidad a 60 °F, y con ella las de 60 °F y 15 °C de MPMS 11.5.
    let rho60 = calculator::rho60_from_base(input.density_kind, input.density, input.group)?.rho60;
    let dens = match input.density_kind {
        BaseKind::Api60 => q::densities(input.density, DensityBasis::Api60, input.group)?,
        BaseKind::D15 => q::densities(input.density, DensityBasis::Kgm3At15, input.group)?,
        _ => q::densities(m::kgm3_to_dr(rho60), DensityBasis::Rd60, input.group)?,
    };
    // Con base 20 °C la densidad a 20 °C sale de la de 15 °C con el VCF de 15 a 20 °C
    // (Tipo 1M), redondeado como en 11.5.3: la norma da peso y masa solo a 15 °C.
    let kgm3_20 = match base {
        TankBase::C20 => {
            let t = m::type1m(
                dens.kgm3_15,
                15.0,
                20.0,
                0.0,
                PressureUnit::Kpa,
                input.group,
                None,
            )?;
            Some(dens.kgm3_15 * t.ctpl_rounded)
        }
        _ => None,
    };

    // §9.2.3: temperatura de la pared al grado entero y CTSh a 5 decimales.
    let (shell_t, shell_t_raw, alpha, ctsh_raw, ctsh) = match input.shell {
        None => (None, None, None, 1.0, 1.0),
        Some(s) => {
            let alpha = s.material.alpha(base);
            finite(&[s.reference, alpha, s.ambient.unwrap_or(0.0)])?;
            if alpha <= 0.0 {
                return Err(OutOfRange(RangeError::InvalidReading));
            }
            let raw = match s.ambient {
                Some(ta) => shell_temperature(input.liquid_t, ta),
                None => input.liquid_t,
            };
            let tsh = round_half_up(raw, 1.0);
            let c_raw = ctsh(tsh, s.reference, alpha);
            (
                Some(tsh),
                Some(raw),
                Some(alpha),
                c_raw,
                round_half_up(c_raw, 1e-5),
            )
        }
    };

    // §10.2: CTPL de MPMS 11.1 a la temperatura del líquido y presión atmosférica.
    let vcf = calculator::volume_correction(&VcfInput {
        rho60,
        group: input.group,
        t: input.liquid_t,
        t_unit: base.temp_unit(),
        p: 0.0,
        p_unit: PressureUnit::Psig,
        base: base.vcf_base(),
    })?;
    let ctpl = vcf.ctpl_rounded;

    // Ec. 1 y §9.2.4 (en buques, Ec. 4 con CTSh = 1 y sin techo).
    let tov_less_fw = tov_trimmed - input.free_water;
    let after_ctsh = tov_less_fw * ctsh;
    let mut roof_api_obs = None;
    let (roof, roof_density) = match input.roof {
        Roof::None => (0.0, None),
        Roof::Adjustment(v) => {
            finite(&[v])?;
            (v, None)
        }
        Roof::Reference {
            api_ref,
            bbl_per_api,
        } => {
            finite(&[api_ref, bbl_per_api])?;
            if base != TankBase::F60 || bbl_per_api < 0.0 {
                return Err(OutOfRange(RangeError::InvalidReading));
            }
            // Anexo C.1, paso 1: °API a la temperatura del tanque (ρ60 · CTPL a 0 psig), a 0,1
            // como la lee la tabla; paso 2: se restan los barriles por cada °API por encima de
            // la referencia y se suman por debajo.
            let api_obs = round_half_up(m::kgm3_to_api(vcf.rho_tp), 0.1);
            roof_api_obs = Some(api_obs);
            (-(api_obs - api_ref) * bbl_per_api, None)
        }
        Roof::Weight(w) => {
            finite(&[w])?;
            if w < 0.0 {
                return Err(OutOfRange(RangeError::InvalidReading));
            }
            // Anexo C.2: peso del techo / (densidad en aire × CTPL), en galones o m³.
            match base {
                TankBase::F60 => {
                    let lb_gal = round_half_up(q::factors(&dens, true).lb_per_gal, 0.001);
                    (-(w / (lb_gal * ctpl)) / 42.0, Some(lb_gal))
                }
                TankBase::C15 | TankBase::C20 => {
                    let kg_m3 = round_half_up(per_m3(&dens, kgm3_20, true), 0.1);
                    (-(w / (kg_m3 * ctpl)), Some(kg_m3))
                }
            }
        }
    };
    let gov = after_ctsh + roof;

    let gsv = gov * ctpl;
    let tcv = gsv + input.free_water;
    let csw_raw = csw(round_half_up(input.sw_percent, 0.001));
    let csw = round_half_up(csw_raw, 1e-5);
    let nsv = gsv * csw;

    // §12 y Tabla 6: toneladas por barril o por 1000 L, a 5 decimales.
    let kg_per_unit = match base {
        TankBase::F60 => {
            let d60 = if input.in_air {
                q::air_density(dens.kgm3_60)
            } else {
                dens.kgm3_60
            };
            d60 * q::BBL_L / 1000.0
        }
        TankBase::C15 | TankBase::C20 => per_m3(&dens, kgm3_20, input.in_air),
    };
    let mass_factor_raw = kg_per_unit / input.tons.kg();
    let mass_factor = round_half_up(mass_factor_raw, 1e-5);

    Ok(TankResult {
        shell_t,
        shell_t_raw,
        alpha,
        ctsh,
        ctsh_raw,
        tov_less_fw,
        after_ctsh,
        roof,
        roof_density,
        roof_api_obs,
        tov_trimmed,
        vessel: input.vessel,
        gov,
        ctpl,
        vcf,
        gsv,
        tcv,
        csw,
        csw_raw,
        nsv,
        sw_volume: gsv - nsv,
        mass_factor,
        mass_factor_raw,
        net_mass: nsv * mass_factor,
        densities: dens,
        kgm3_20,
    })
}

/// Redondeo para reportar (Tabla 1): volúmenes de la base, toneladas .xxx.
pub fn report_volume(base: TankBase, v: f64) -> f64 {
    round_half_up(v, base.volume_increment())
}

pub fn report_tons(t: f64) -> f64 {
    round_half_up(t, 0.001)
}

impl Cited for TankResult {
    fn cite(&self) -> Cite {
        Norm::Mpms12_1_1.at(if self.vessel {
            "§9.3 (Ec. 4) y §14.2"
        } else {
            "§9.2 (Ec. 1) y §14.2"
        })
    }
}
