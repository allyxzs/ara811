//! JSON mínimo (só stdlib): escapar texto e ler campos de um objeto plano.

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Lê um campo string de um objeto JSON (com escapes comuns e \uXXXX).
pub fn campo_texto(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' { return None; }
    let mut saida = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(saida),
            '\\' => match chars.next()? {
                'n' => saida.push('\n'),
                't' => saida.push('\t'),
                'r' => saida.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let n = u32::from_str_radix(&hex, 16).ok()?;
                    saida.push(char::from_u32(n)?);
                }
                outro => saida.push(outro),
            },
            c => saida.push(c),
        }
    }
    None
}

pub fn campo_numero(corpo: &str, campo: &str) -> Option<f64> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || ".-+eE".contains(c)))
        .unwrap_or(resto.len());
    resto[..fim].parse().ok()
}
