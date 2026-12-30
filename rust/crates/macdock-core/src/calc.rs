//! Puerto de `Calc.cs`: calculadora sin red (aritmética + conversiones de
//! unidades). Fiel al parser original (precedencia, `%` postfix, `^`
//! asociativo a la derecha vía `Unary`) y a sus formatos con redondeo al
//! par (`Math.Round` por defecto en .NET es ties-to-even).

/// `Calc.Try`: devuelve el resultado formateado o `None`.
pub fn try_eval(q: &str) -> Option<String> {
    if q.is_empty() {
        return None;
    }
    if let Some(u) = units(q) {
        return Some(u);
    }
    let e = normalize(q)?;
    let mut p = Parser::new(&e);
    let d = p.expr().ok()?;
    p.end().ok()?;
    if d.is_nan() || d.is_infinite() {
        return None;
    }
    Some(fmt(d))
}

fn round10(d: f64) -> f64 {
    // Math.Round(d, 10) en .NET: ties-to-even sobre el decimal escalado.
    (d * 1e10).round_ties_even() / 1e10
}

fn fmt(d: f64) -> String {
    let d = round10(d);
    if d == d.trunc() && d.abs() < 9.2e18 {
        return format!("{}", d as i64);
    }
    // "0.##########": fijo a 10 decimales, sin ceros finales.
    trim_fixed(format!("{d:.10}"))
}

fn trim_fixed(s: String) -> String {
    if s.contains('.') {
        let t = s.trim_end_matches('0').trim_end_matches('.');
        if t.is_empty() || t == "-" {
            return "0".to_string();
        }
        return t.to_string();
    }
    s
}

fn normalize(q: &str) -> Option<String> {
    let mut sb = String::with_capacity(q.len());
    let (mut digit, mut op) = (false, false);
    for c in q.chars() {
        let x = match c {
            '×' | 'x' | 'X' => '*',
            '÷' => '/',
            '−' | '–' => '-',
            ',' => '.',
            ' ' => {
                sb.push(' ');
                continue;
            }
            other => other,
        };
        if x.is_ascii_digit() {
            digit = true;
        } else if "+-*/%^().".contains(x) {
            op = true;
        } else {
            return None;
        }
        sb.push(x);
    }
    if !digit || !op {
        return None;
    }
    Some(sb)
}

struct Parser<'a> {
    chars: Vec<char>,
    text: &'a str,
    i: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Parser {
            chars: text.chars().collect(),
            text,
            i: 0,
        }
    }
    fn ws(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i] == ' ' {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn end(&mut self) -> Result<(), ()> {
        self.ws();
        if self.i != self.chars.len() {
            return Err(());
        }
        Ok(())
    }
    fn expr(&mut self) -> Result<f64, ()> {
        let mut v = self.term()?;
        loop {
            self.ws();
            match self.peek() {
                Some('+') => {
                    self.i += 1;
                    v += self.term()?;
                }
                Some('-') => {
                    self.i += 1;
                    v -= self.term()?;
                }
                _ => return Ok(v),
            }
        }
    }
    fn term(&mut self) -> Result<f64, ()> {
        let mut v = self.unary()?;
        loop {
            self.ws();
            match self.peek() {
                Some('*') => {
                    self.i += 1;
                    v *= self.unary()?;
                }
                Some('/') => {
                    self.i += 1;
                    let d = self.unary()?;
                    if d == 0.0 {
                        return Err(());
                    }
                    v /= d;
                }
                _ => return Ok(v),
            }
        }
    }
    fn unary(&mut self) -> Result<f64, ()> {
        self.ws();
        match self.peek() {
            Some('+') => {
                self.i += 1;
                self.unary()
            }
            Some('-') => {
                self.i += 1;
                Ok(-self.unary()?)
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> Result<f64, ()> {
        let v = self.postfix()?;
        self.ws();
        if self.peek() == Some('^') {
            self.i += 1;
            return Ok(v.powf(self.unary()?));
        }
        Ok(v)
    }
    fn postfix(&mut self) -> Result<f64, ()> {
        let mut v = self.primary()?;
        self.ws();
        while self.peek() == Some('%') {
            self.i += 1;
            v /= 100.0;
            self.ws();
        }
        Ok(v)
    }
    fn primary(&mut self) -> Result<f64, ()> {
        self.ws();
        if self.peek() == Some('(') {
            self.i += 1;
            let v = self.expr()?;
            self.ws();
            if self.peek() != Some(')') {
                return Err(());
            }
            self.i += 1;
            return Ok(v);
        }
        let start = self.i;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == '.') {
            self.i += 1;
        }
        if self.i == start {
            return Err(());
        }
        let token: String = self.chars[start..self.i].iter().collect();
        let _ = self.text;
        token.parse::<f64>().map_err(|_| ())
    }
}

// ---------- unidades ----------

fn factor(unit: &str) -> Option<(f64, i32)> {
    // dim: 1 longitud (m), 2 masa (kg), 3 volumen (l), 4 datos (byte),
    // 5 velocidad (m/s), 6 tiempo (s). Factores idénticos a Calc.cs.
    let (f, dim): (f64, i32) = match unit {
        "mm" | "milimetro" | "milimetros" => (0.001, 1),
        "cm" | "centimetro" | "centimetros" => (0.01, 1),
        "m" | "metro" | "metros" => (1.0, 1),
        "km" | "kilometro" | "kilometros" => (1000.0, 1),
        "in" | "pulgada" | "pulgadas" => (0.0254, 1),
        "ft" | "pie" | "pies" => (0.3048, 1),
        "yd" | "yarda" | "yardas" => (0.9144, 1),
        "mi" | "milla" | "millas" => (1609.344, 1),
        "mg" | "miligramo" | "miligramos" => (0.000001, 2),
        "g" | "gramo" | "gramos" => (0.001, 2),
        "kg" | "kilo" | "kilos" => (1.0, 2),
        "t" | "tonelada" | "toneladas" => (1000.0, 2),
        "oz" | "onza" | "onzas" => (0.028349523125, 2),
        "lb" | "libra" | "libras" => (0.45359237, 2),
        "ml" | "mililitro" | "mililitros" => (0.001, 3),
        "l" | "litro" | "litros" => (1.0, 3),
        "gal" | "galon" | "galones" => (3.785411784, 3),
        "qt" | "cuarto" | "cuartos" => (0.946352946, 3),
        "pt" | "pinta" | "pintas" => (0.473176473, 3),
        "cup" | "taza" | "tazas" => (0.2365882365, 3),
        "floz" => (0.0295735295625, 3),
        "bit" | "bits" => (0.125, 4),
        "byte" | "bytes" | "b" => (1.0, 4),
        "kb" | "kilobyte" | "kilobytes" => (1000.0, 4),
        "kib" => (1024.0, 4),
        "mb" | "megabyte" | "megabytes" => (1e6, 4),
        "mib" => (1048576.0, 4),
        "gb" | "gigabyte" | "gigabytes" => (1e9, 4),
        "gib" => (1073741824.0, 4),
        "tb" | "terabyte" | "terabytes" => (1e12, 4),
        "tib" => (1099511627776.0, 4),
        "mps" => (1.0, 5),
        "kmh" | "kph" => (1.0 / 3.6, 5),
        "mph" => (0.44704, 5),
        "kn" | "nudo" | "nudos" => (0.5144444444444445, 5),
        "s" | "seg" | "segs" | "segundo" | "segundos" => (1.0, 6),
        "min" | "mins" | "minuto" | "minutos" => (60.0, 6),
        "h" | "hr" | "horas" | "hora" => (3600.0, 6),
        "d" | "dia" | "dias" => (86400.0, 6),
        _ => return None,
    };
    Some((f, dim))
}

fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            other => other,
        })
        .filter(|c| *c != '°')
        .collect()
}

fn is_temp(u: &str) -> bool {
    matches!(
        u,
        "c" | "f" | "k" | "celsius" | "fahrenheit" | "kelvin" | "centigrados"
    )
}

fn to_kelvin(v: f64, u: &str) -> f64 {
    if u == "f" || u == "fahrenheit" {
        (v - 32.0) * 5.0 / 9.0 + 273.15
    } else if u == "k" || u == "kelvin" {
        v
    } else {
        v + 273.15
    }
}

fn from_kelvin(v: f64, u: &str) -> f64 {
    if u == "f" || u == "fahrenheit" {
        (v - 273.15) * 9.0 / 5.0 + 32.0
    } else if u == "k" || u == "kelvin" {
        v
    } else {
        v - 273.15
    }
}

fn is_unit_char(c: char) -> bool {
    // Clase [a-z°áéíóúüñ] con IgnoreCase del regex original.
    c.is_alphabetic() || c == '°'
}

/// Equivalente sin regex de `UnitQuery` + `Calc.Units`.
fn units(q: &str) -> Option<String> {
    let text: String = q
        .chars()
        .map(|c| match c {
            '−' | '–' => '-',
            other => other,
        })
        .collect();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let skip_ws = |i: &mut usize| {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
    };
    skip_ws(&mut i);
    // número: [+-]?\d+(?:[.,]\d+)?
    let num_start = i;
    if matches!(chars.get(i), Some('+') | Some('-')) {
        i += 1;
    }
    let digits_start = i;
    while matches!(chars.get(i), Some(c) if c.is_ascii_digit()) {
        i += 1;
    }
    if i == digits_start {
        return None;
    }
    if matches!(chars.get(i), Some('.') | Some(',')) {
        let save = i;
        i += 1;
        let frac_start = i;
        while matches!(chars.get(i), Some(c) if c.is_ascii_digit()) {
            i += 1;
        }
        if i == frac_start {
            i = save; // el separador no forma parte si no hay dígitos
        }
    }
    let num_text: String = chars[num_start..i]
        .iter()
        .collect::<String>()
        .replace(',', ".");
    let value: f64 = num_text.parse().ok()?;
    skip_ws(&mut i);
    let a_start = i;
    while matches!(chars.get(i), Some(c) if is_unit_char(*c)) {
        i += 1;
    }
    if i == a_start {
        return None;
    }
    let a_raw: String = chars[a_start..i].iter().collect();
    skip_ws(&mut i);
    // separador: to|a|en|->|>|=
    let rest: String = chars[i..].iter().collect();
    let lower = rest.to_lowercase();
    let sep_len = if lower.starts_with("->") {
        Some(2)
    } else if lower.starts_with('>') || lower.starts_with('=') {
        Some(1)
    } else if (lower.starts_with("to") || lower.starts_with("en"))
        && chars.get(i + 2).is_none_or(|c| !is_unit_char(*c))
    {
        Some(2)
    } else if lower.starts_with('a') && chars.get(i + 1).is_none_or(|c| !is_unit_char(*c)) {
        Some(1)
    } else {
        None
    }?;
    // Ojo: "a" como separador pegado a la unidad destino quedaría ambiguo en
    // el regex también (greedy); el regex retrocede. Aquí exigimos que tras
    // el separador haya una unidad válida completa hasta el final.
    i += sep_len;
    skip_ws(&mut i);
    let b_start = i;
    while matches!(chars.get(i), Some(c) if is_unit_char(*c)) {
        i += 1;
    }
    if i == b_start {
        return None;
    }
    let b_raw: String = chars[b_start..i].iter().collect();
    skip_ws(&mut i);
    if i != chars.len() {
        return None;
    }
    let a = fold(&a_raw.to_lowercase());
    let b = fold(&b_raw.to_lowercase());
    let r = if is_temp(&a) && is_temp(&b) {
        from_kelvin(to_kelvin(value, &a), &b)
    } else {
        let (fa, da) = factor(&a)?;
        let (fb, db) = factor(&b)?;
        if da != db {
            return None;
        }
        value * fa / fb
    };
    if r.is_nan() || r.is_infinite() {
        return None;
    }
    let rounded = (r * 1e6).round_ties_even() / 1e6;
    Some(format!("{} {b_raw}", trim_fixed(format!("{rounded:.6}"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        assert_eq!(try_eval("2+3*4").as_deref(), Some("14"));
        assert_eq!(try_eval("(2+3)*4").as_deref(), Some("20"));
        assert_eq!(try_eval("10/4").as_deref(), Some("2.5"));
        assert_eq!(try_eval("2^10").as_deref(), Some("1024"));
        assert_eq!(try_eval("50%").as_deref(), Some("0.5"));
        assert_eq!(try_eval("200+10%").as_deref(), Some("200.1"));
        assert_eq!(try_eval("-3+5").as_deref(), Some("2"));
        assert_eq!(try_eval("2×3÷2").as_deref(), Some("3"));
        assert_eq!(try_eval("1,5+1,5").as_deref(), Some("3"));
        assert_eq!(try_eval("1/3").as_deref(), Some("0.3333333333"));
    }

    #[test]
    fn rejects() {
        assert_eq!(try_eval(""), None);
        assert_eq!(try_eval("42"), None);
        assert_eq!(try_eval("hola"), None);
        assert_eq!(try_eval("1/0"), None);
        assert_eq!(try_eval("2+"), None);
        assert_eq!(try_eval("2++"), None);
        assert_eq!(try_eval("(2+3"), None);
        assert_eq!(try_eval("1.2.3+1"), None);
    }

    #[test]
    fn conversions() {
        assert_eq!(try_eval("1 km to m").as_deref(), Some("1000 m"));
        assert_eq!(try_eval("100 cm to in").as_deref(), Some("39.370079 in"));
        assert_eq!(try_eval("0 c to f").as_deref(), Some("32 f"));
        assert_eq!(try_eval("300 k to c").as_deref(), Some("26.85 c"));
        assert_eq!(try_eval("2 h to min").as_deref(), Some("120 min"));
        assert_eq!(try_eval("1024 kib to b").as_deref(), Some("1048576 b"));
        // Dimensiones distintas: no es conversión (y normalize lo rechaza).
        assert_eq!(try_eval("1 km to kg"), None);
    }
}
