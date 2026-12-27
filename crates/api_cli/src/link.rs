//! Enlace a la calculadora web con los datos ya puestos.
//!
//! La dirección base está en un solo lugar: `skill/scripts/web_base_url.txt`. Los lanzadores la
//! pasan en la variable `CALCULADORA_API_WEB`, así que cambiarla no obliga a compilar. Vacía o
//! mal escrita = no se imprime enlace. Los parámetros se llaman como las opciones del programa, salvo `convertir` y `masa`.

/// `None` si no hay dirección publicada.
pub fn build(params: &[(&str, String)]) -> Option<String> {
    let base = std::env::var("CALCULADORA_API_WEB").unwrap_or_default();
    with_base(base.trim(), params)
}

fn with_base(base: &str, params: &[(&str, String)]) -> Option<String> {
    let clean = base.starts_with("https://")
        && base.ends_with('/')
        && !base.contains(|c: char| c.is_whitespace() || "?#\"'<>()".contains(c));
    // La web acepta números de hasta 24 caracteres.
    if !clean || params.iter().any(|(_, v)| v.chars().count() > 24) {
        return None;
    }
    let query: Vec<String> = params.iter().map(|(k, v)| format!("{k}={v}")).collect();
    Some(format!("{base}?{}", query.join("&")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_needs_a_clean_published_address() {
        let p = [("tipo", "api".to_string()), ("valor", "40".to_string())];
        for bad in [
            "",
            "http://example.com/",
            "https://example.com",
            "https://e.com/?a=/",
        ] {
            assert_eq!(with_base(bad, &p), None, "{bad}");
        }
        assert_eq!(
            with_base("https://example.com/calc/", &p).unwrap(),
            "https://example.com/calc/?tipo=api&valor=40"
        );
    }
}
