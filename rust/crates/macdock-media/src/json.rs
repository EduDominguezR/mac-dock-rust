//! Parser JSON mínimo y estricto para las respuestas de lrclib.net y de
//! Open-Meteo (equivalente a los `DataContractJsonSerializer` del
//! original para estas formas: array/objetos, textos, números).

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Text(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_num(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Array(a) => Some(a),
            _ => None,
        }
    }
}

pub fn parse(text: &str) -> Option<Json> {
    let mut p = Parser {
        chars: text.chars().collect(),
        i: 0,
    };
    let value = p.value(0)?;
    p.ws();
    if p.i == p.chars.len() {
        Some(value)
    } else {
        None
    }
}

struct Parser {
    chars: Vec<char>,
    i: usize,
}

impl Parser {
    fn ws(&mut self) {
        while matches!(self.chars.get(self.i), Some(c) if c.is_whitespace()) {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn value(&mut self, depth: usize) -> Option<Json> {
        if depth > 64 {
            return None;
        }
        self.ws();
        match self.peek()? {
            '{' => {
                self.i += 1;
                let mut fields = Vec::new();
                self.ws();
                if self.peek() == Some('}') {
                    self.i += 1;
                    return Some(Json::Object(fields));
                }
                loop {
                    self.ws();
                    let key = match self.value(depth + 1)? {
                        Json::Text(s) => s,
                        _ => return None,
                    };
                    self.ws();
                    if self.peek() != Some(':') {
                        return None;
                    }
                    self.i += 1;
                    let value = self.value(depth + 1)?;
                    fields.push((key, value));
                    self.ws();
                    match self.peek() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            break;
                        }
                        _ => return None,
                    }
                }
                Some(Json::Object(fields))
            }
            '[' => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.peek() == Some(']') {
                    self.i += 1;
                    return Some(Json::Array(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.peek() {
                        Some(',') => {
                            self.i += 1;
                        }
                        Some(']') => {
                            self.i += 1;
                            break;
                        }
                        _ => return None,
                    }
                }
                Some(Json::Array(items))
            }
            '"' => self.string().map(Json::Text),
            't' => self.keyword("true").map(|_| Json::Bool(true)),
            'f' => self.keyword("false").map(|_| Json::Bool(false)),
            'n' => self.keyword("null").map(|_| Json::Null),
            '-' | '0'..='9' => self.number(),
            _ => None,
        }
    }
    fn number(&mut self) -> Option<Json> {
        let start = self.i;
        if self.peek() == Some('-') {
            self.i += 1;
        }
        if self.peek() == Some('0') {
            self.i += 1;
        } else if !self.digits() {
            return None;
        }
        if self.peek() == Some('.') {
            self.i += 1;
            if !self.digits() {
                return None;
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.i += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.i += 1;
            }
            if !self.digits() {
                return None;
            }
        }
        let text: String = self.chars[start..self.i].iter().collect();
        text.parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Json::Num)
    }
    fn digits(&mut self) -> bool {
        let start = self.i;
        while matches!(self.peek(), Some('0'..='9')) {
            self.i += 1;
        }
        self.i != start
    }
    fn keyword(&mut self, word: &str) -> Option<()> {
        for expected in word.chars() {
            if self.peek() != Some(expected) {
                return None;
            }
            self.i += 1;
        }
        Some(())
    }
    fn hex4(&mut self) -> Option<u32> {
        let mut value: u32 = 0;
        for _ in 0..4 {
            let c = self.peek()?;
            self.i += 1;
            value = value * 16 + c.to_digit(16)?;
        }
        Some(value)
    }
    fn string(&mut self) -> Option<String> {
        if self.peek() != Some('"') {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let c = self.peek()?;
            self.i += 1;
            match c {
                '"' => break,
                '\\' => {
                    let e = self.peek()?;
                    self.i += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000C}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let first = self.hex4()?;
                            if (0xD800..0xDC00).contains(&first) {
                                // Par surrogado: espera \uDC00-\uDFFF.
                                if self.peek() == Some('\\') {
                                    self.i += 1;
                                    if self.peek() == Some('u') {
                                        self.i += 1;
                                        let second = self.hex4()?;
                                        if (0xDC00..0xE000).contains(&second) {
                                            let cp = 0x10000
                                                + (((first - 0xD800) << 10) | (second - 0xDC00));
                                            out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                                            continue;
                                        }
                                    }
                                }
                                out.push('\u{FFFD}');
                            } else {
                                out.push(char::from_u32(first).unwrap_or('\u{FFFD}'));
                            }
                        }
                        _ => return None,
                    }
                }
                c if (c as u32) < 0x20 => return None,
                c => out.push(c),
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_shapes() {
        let value = parse(r#"{"a":[1,2.5,-3e2],"b":"x\nA","c":true,"d":null}"#).unwrap();
        assert_eq!(value.get("a").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(value.get("b").unwrap().as_str(), Some("x\nA"));
        assert_eq!(value.get("c"), Some(&Json::Bool(true)));
        assert_eq!(value.get("d"), Some(&Json::Null));
        assert_eq!(
            value.get("a").unwrap().as_array().unwrap()[2].as_num(),
            Some(-300.0)
        );
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("{").is_none());
        assert!(parse("[1,]").is_none());
        assert!(parse("{\"a\":}").is_none());
        assert!(parse("").is_none());
    }

    #[test]
    fn numbers_must_match_json_and_be_finite() {
        for invalid in ["1e309", "-1e309", "01", "-.5", "1.", "1e+", "0x10", "NaN"] {
            assert!(parse(invalid).is_none(), "{invalid}");
        }
        assert_eq!(
            parse("-0").unwrap().as_num().unwrap().to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(parse("5e-324").unwrap().as_num(), Some(f64::from_bits(1)));
    }
}
