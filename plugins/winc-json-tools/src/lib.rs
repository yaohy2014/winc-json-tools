//! JSON operations for the Winc JSON Tools plugin.
//!
//! This is a dependency-free port of the reference JSON helper operations
//! (`isValid`, `escape`, `unescape`, `beautify`, `uglify`) plus a validation
//! report. `beautify` and `uglify` validate the document and then rewrite only
//! insignificant whitespace from the original text, so every token and its
//! order is preserved. The `Value` parser still keeps json-bigint-style number
//! and key handling for validation and library use.

use std::collections::HashMap;
use std::fmt;

const MAX_DEPTH: usize = 1000;

/// A JSON syntax error with a 1-based line and column in its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for JsonError {}

/// A JSON number: either a float formatted like JavaScript or an exact
/// decimal literal produced from a long source token.
#[derive(Debug, Clone, PartialEq)]
pub enum Number {
    Float(f64),
    Exact(String),
}

/// One UTF-16-style unit of a JSON string. Lone surrogates can be produced by
/// `\uXXXX` escapes; valid surrogate pairs are combined into a `char` while
/// parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    Char(char),
    Surrogate(u16),
}

/// The contents of a JSON string (without the surrounding quotes).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct JsonString {
    pub units: Vec<Unit>,
}

impl JsonString {
    pub fn from_text(text: &str) -> Self {
        Self {
            units: text.chars().map(Unit::Char).collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// The text as UTF-8, replacing lone surrogates with U+FFFD. This matches
    /// what writing a JavaScript string with lone surrogates to UTF-8 does.
    pub fn to_text(&self) -> String {
        self.units
            .iter()
            .map(|unit| match unit {
                Unit::Char(c) => *c,
                Unit::Surrogate(_) => '\u{fffd}',
            })
            .collect()
    }

    /// JavaScript treats canonical non-negative integer key strings below
    /// 2^32 - 1 as array indexes and lists them first in ascending order.
    fn array_index(&self) -> Option<u32> {
        let mut text = String::with_capacity(self.units.len());
        for unit in &self.units {
            match unit {
                Unit::Char(c) if c.is_ascii_digit() => text.push(*c),
                _ => return None,
            }
        }
        if text.is_empty() || (text.len() > 1 && text.starts_with('0')) {
            return None;
        }
        match text.parse::<u64>() {
            Ok(value) if value <= 4_294_967_294 => Some(value as u32),
            _ => None,
        }
    }
}

impl From<&str> for JsonString {
    fn from(text: &str) -> Self {
        Self::from_text(text)
    }
}

/// A parsed JSON value. Objects keep their insertion order as key/value pairs;
/// serialization applies JavaScript's key-order rules.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(Number),
    String(JsonString),
    Array(Vec<Value>),
    Object(Vec<(JsonString, Value)>),
}

fn line_column(text: &str, index: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut column = 1usize;
    let mut chars = text.char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        if offset >= index {
            break;
        }
        match ch {
            '\n' => {
                line += 1;
                column = 1;
            }
            '\r' => {
                if matches!(chars.peek(), Some((_, '\n'))) {
                    chars.next();
                }
                line += 1;
                column = 1;
            }
            _ => column += 1,
        }
    }
    (line, column)
}

fn error_at(text: &str, index: usize, message: &str) -> JsonError {
    let (line, column) = line_column(text, index);
    JsonError {
        message: format!("{message} at line {line}, column {column}"),
    }
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self { text, at: 0 }
    }

    fn bytes(&self) -> &'a [u8] {
        self.text.as_bytes()
    }

    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }

    fn error(&self, message: impl AsRef<str>, index: usize) -> JsonError {
        error_at(self.text, index, message.as_ref())
    }

    fn skip_whitespace(&mut self) {
        while let Some(byte) = self.bytes().get(self.at) {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<Value, JsonError> {
        self.skip_whitespace();
        let Some(ch) = self.peek() else {
            return Err(self.error("Unexpected end of input", self.at));
        };
        match ch {
            '{' => {
                if depth >= MAX_DEPTH {
                    return Err(self.error("Maximum nesting depth exceeded", self.at));
                }
                self.parse_object(depth + 1)
            }
            '[' => {
                if depth >= MAX_DEPTH {
                    return Err(self.error("Maximum nesting depth exceeded", self.at));
                }
                self.parse_array(depth + 1)
            }
            '"' => self.parse_string().map(Value::String),
            't' => self.parse_literal("true", Value::Bool(true)),
            'f' => self.parse_literal("false", Value::Bool(false)),
            'n' => self.parse_literal("null", Value::Null),
            _ if ch == '-' || ch.is_ascii_digit() => self.parse_number().map(Value::Number),
            _ => Err(self.error(format!("Unexpected token '{ch}'"), self.at)),
        }
    }

    fn parse_literal(&mut self, word: &str, value: Value) -> Result<Value, JsonError> {
        if self.text[self.at..].starts_with(word) {
            self.at += word.len();
            return Ok(value);
        }
        let rest = &self.text[self.at..];
        if word.starts_with(rest) {
            return Err(self.error("Unexpected end of input", self.at));
        }
        let ch = self.peek().unwrap_or(' ');
        Err(self.error(format!("Unexpected token '{ch}'"), self.at))
    }

    fn parse_object(&mut self, depth: usize) -> Result<Value, JsonError> {
        self.at += 1; // '{'
        let mut entries: Vec<(JsonString, Value)> = Vec::new();
        let mut positions: HashMap<JsonString, usize> = HashMap::new();
        self.skip_whitespace();
        if self.bytes().get(self.at) == Some(&b'}') {
            self.at += 1;
            return Ok(Value::Object(entries));
        }
        loop {
            self.skip_whitespace();
            if self.bytes().get(self.at) != Some(&b'"') {
                if self.at >= self.text.len() {
                    return Err(self.error("Unexpected end of input", self.at));
                }
                return Err(self.error("Expected property name enclosed in double quotes", self.at));
            }
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.bytes().get(self.at) != Some(&b':') {
                if self.at >= self.text.len() {
                    return Err(self.error("Unexpected end of input", self.at));
                }
                return Err(self.error("Expected ':' after property name", self.at));
            }
            self.at += 1;
            let value = self.parse_value(depth)?;
            if let Some(&index) = positions.get(&key) {
                entries[index].1 = value;
            } else {
                positions.insert(key.clone(), entries.len());
                entries.push((key, value));
            }
            self.skip_whitespace();
            match self.bytes().get(self.at) {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(entries));
                }
                None => return Err(self.error("Unexpected end of input", self.at)),
                Some(_) => {
                    return Err(self.error("Expected ',' or '}' after property value", self.at));
                }
            }
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<Value, JsonError> {
        self.at += 1; // '['
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.bytes().get(self.at) == Some(&b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_whitespace();
            match self.bytes().get(self.at) {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                None => return Err(self.error("Unexpected end of input", self.at)),
                Some(_) => {
                    return Err(self.error("Expected ',' or ']' after array element", self.at))
                }
            }
        }
    }

    fn parse_string(&mut self) -> Result<JsonString, JsonError> {
        self.at += 1; // opening quote
        let mut units = Vec::new();
        loop {
            let Some(ch) = self.peek() else {
                return Err(self.error("Unterminated string", self.at));
            };
            match ch {
                '"' => {
                    self.at += 1;
                    return Ok(JsonString { units });
                }
                '\\' => {
                    let backslash = self.at;
                    self.at += 1;
                    let Some(escaped) = self.peek() else {
                        return Err(self.error("Unterminated string", self.at));
                    };
                    self.at += escaped.len_utf8();
                    match escaped {
                        '"' => units.push(Unit::Char('"')),
                        '\\' => units.push(Unit::Char('\\')),
                        '/' => units.push(Unit::Char('/')),
                        'b' => units.push(Unit::Char('\u{8}')),
                        'f' => units.push(Unit::Char('\u{c}')),
                        'n' => units.push(Unit::Char('\n')),
                        'r' => units.push(Unit::Char('\r')),
                        't' => units.push(Unit::Char('\t')),
                        'u' => {
                            let Some(high) = self.hex4() else {
                                return Err(self.error("Bad Unicode escape", backslash));
                            };
                            self.at += 4;
                            if (0xd800..=0xdbff).contains(&high) {
                                let next = self.at;
                                if self.bytes().get(next) == Some(&b'\\')
                                    && self.bytes().get(next + 1) == Some(&b'u')
                                {
                                    if let Some(low) = hex4_at(self.bytes(), next + 2) {
                                        if (0xdc00..=0xdfff).contains(&low) {
                                            let scalar = 0x10000
                                                + (((high - 0xd800) as u32) << 10)
                                                + (low - 0xdc00) as u32;
                                            if let Some(combined) = char::from_u32(scalar) {
                                                units.push(Unit::Char(combined));
                                                self.at += 6;
                                                continue;
                                            }
                                        }
                                    }
                                }
                                units.push(Unit::Surrogate(high));
                            } else if (0xdc00..=0xdfff).contains(&high) {
                                units.push(Unit::Surrogate(high));
                            } else if let Some(ch) = char::from_u32(u32::from(high)) {
                                units.push(Unit::Char(ch));
                            } else {
                                return Err(self.error("Bad Unicode escape", backslash));
                            }
                        }
                        other => {
                            return Err(
                                self.error(format!("Bad escaped character '{other}'"), backslash)
                            );
                        }
                    }
                }
                ch if (ch as u32) < 0x20 => {
                    return Err(self.error("Bad control character in string", self.at));
                }
                ch => {
                    self.at += ch.len_utf8();
                    units.push(Unit::Char(ch));
                }
            }
        }
    }

    fn hex4(&self) -> Option<u16> {
        hex4_at(self.bytes(), self.at)
    }

    fn parse_number(&mut self) -> Result<Number, JsonError> {
        let bytes = self.bytes();
        let start = self.at;
        let mut i = start;
        if bytes.get(i) == Some(&b'-') {
            i += 1;
        }
        match bytes.get(i) {
            Some(b'0') => i += 1,
            Some(b'1'..=b'9') => {
                i += 1;
                while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
            }
            _ => return Err(self.error("Unexpected token", i)),
        }
        if bytes.get(i) == Some(&b'.') {
            i += 1;
            if !bytes.get(i).is_some_and(u8::is_ascii_digit) {
                return Err(self.error("Unexpected token", i));
            }
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
        if matches!(bytes.get(i), Some(b'e' | b'E')) {
            i += 1;
            if matches!(bytes.get(i), Some(b'+' | b'-')) {
                i += 1;
            }
            if !bytes.get(i).is_some_and(u8::is_ascii_digit) {
                return Err(self.error("Unexpected token", i));
            }
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
        let token = &self.text[start..i];
        self.at = i;
        let numeric: f64 = match token.parse() {
            Ok(value) => value,
            Err(_) => return Err(self.error("Bad number", start)),
        };
        if !numeric.is_finite() {
            return Err(self.error("Bad number", start));
        }
        if token.len() > 15 {
            if let Some(exact) = exact_decimal(token) {
                return Ok(Number::Exact(exact));
            }
        }
        Ok(Number::Float(numeric))
    }
}

fn hex4_at(bytes: &[u8], at: usize) -> Option<u16> {
    let slice = bytes.get(at..at + 4)?;
    let mut value = 0u16;
    for byte in slice {
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return None,
        };
        value = (value << 4) | u16::from(digit);
    }
    Some(value)
}

/// Normalize a number token to a canonical decimal literal. The formatting
/// thresholds match JavaScript's Number#toString and BigNumber#toString:
/// plain decimal notation for decimal exponents -6..20, scientific otherwise.
fn exact_decimal(token: &str) -> Option<String> {
    let mut rest = token;
    let negative = rest.starts_with('-');
    if negative {
        rest = &rest[1..];
    }
    let (mantissa, exponent_text) = match rest.find(['e', 'E']) {
        Some(index) => (&rest[..index], Some(&rest[index + 1..])),
        None => (rest, None),
    };
    let mut exponent: i128 = match exponent_text {
        Some(text) => text.parse::<i128>().ok()?,
        None => 0,
    };
    let (whole, fraction) = match mantissa.find('.') {
        Some(index) => (&mantissa[..index], &mantissa[index + 1..]),
        None => (mantissa, ""),
    };
    exponent -= fraction.len() as i128;

    let combined = format!("{whole}{fraction}");
    let mut digits = combined.trim_start_matches('0').to_string();
    if digits.is_empty() {
        return Some("0".to_string());
    }
    while digits.ends_with('0') {
        digits.pop();
        exponent += 1;
    }

    let e10 = digits.len() as i128 - 1 + exponent;
    let sign = if negative { "-" } else { "" };
    if e10 >= 21 || e10 <= -7 {
        let mantissa = if digits.len() == 1 {
            digits.clone()
        } else {
            format!("{}.{}", &digits[..1], &digits[1..])
        };
        let plus = if e10 >= 0 { "+" } else { "" };
        Some(format!("{sign}{mantissa}e{plus}{e10}"))
    } else if e10 >= 0 {
        let point = e10 as usize + 1;
        if digits.len() <= point {
            Some(format!(
                "{sign}{digits}{}",
                "0".repeat(point - digits.len())
            ))
        } else {
            Some(format!("{sign}{}.{}", &digits[..point], &digits[point..]))
        }
    } else {
        Some(format!(
            "{sign}0.{}{}",
            "0".repeat((-e10 - 1) as usize),
            digits
        ))
    }
}

/// Format a finite float like JavaScript's `String(number)` / `JSON.stringify`.
fn format_js_number(value: f64) -> String {
    if !value.is_finite() {
        return "null".to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let negative = value.is_sign_negative();
    let absolute = value.abs();
    // Rust's exponential Display uses the shortest round-trip digits.
    let scientific = format!("{absolute:e}");
    let (mantissa, exponent_text) = scientific
        .split_once('e')
        .expect("exponential formatting contains e");
    let exponent: i32 = exponent_text.parse().expect("exponent is an integer");
    let digits: String = mantissa.chars().filter(|ch| *ch != '.').collect();
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    if exponent >= 21 || exponent <= -7 {
        out.push(digits.chars().next().expect("mantissa has a digit"));
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        if exponent >= 0 {
            out.push('+');
        }
        out.push_str(&exponent.to_string());
    } else if exponent >= 0 {
        let point = exponent as usize + 1;
        if digits.len() <= point {
            out.push_str(&digits);
            out.push_str(&"0".repeat(point - digits.len()));
        } else {
            out.push_str(&digits[..point]);
            out.push('.');
            out.push_str(&digits[point..]);
        }
    } else {
        out.push_str("0.");
        out.push_str(&"0".repeat((-exponent - 1) as usize));
        out.push_str(&digits);
    }
    out
}

/// Characters json-bigint escapes in addition to the ones JSON requires.
fn is_extra_escapable(ch: char) -> bool {
    let code = ch as u32;
    (0x7f..=0x9f).contains(&code)
        || code == 0xad
        || (0x600..=0x604).contains(&code)
        || code == 0x70f
        || code == 0x17b4
        || code == 0x17b5
        || (0x200c..=0x200f).contains(&code)
        || (0x2028..=0x202f).contains(&code)
        || (0x2060..=0x206f).contains(&code)
        || code == 0xfeff
        || (0xfff0..=0xffff).contains(&code)
}

fn push_escaped_char(ch: char, out: &mut String) {
    match ch {
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\u{8}' => out.push_str("\\b"),
        '\u{c}' => out.push_str("\\f"),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        ch if (ch as u32) < 0x20 || is_extra_escapable(ch) => {
            out.push_str(&format!("\\u{:04x}", ch as u32));
        }
        ch => out.push(ch),
    }
}

fn push_escaped_unit(unit: &Unit, out: &mut String) {
    match unit {
        Unit::Char(ch) => push_escaped_char(*ch, out),
        // Lone surrogates cannot be written as UTF-8. Writing the JavaScript
        // string to a UTF-8 pipe produces U+FFFD, so keep that output.
        Unit::Surrogate(_) => out.push('\u{fffd}'),
    }
}

fn push_quoted_string(text: &JsonString, out: &mut String) {
    out.push('"');
    for unit in &text.units {
        push_escaped_unit(unit, out);
    }
    out.push('"');
}

/// Return the body of the JSON string literal for `text`, without quotes.
fn quote_body_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        push_escaped_char(ch, &mut out);
    }
    out
}

fn ordered_entries(entries: &[(JsonString, Value)]) -> Vec<&(JsonString, Value)> {
    let mut indexes: Vec<(u32, &(JsonString, Value))> = Vec::new();
    let mut strings: Vec<&(JsonString, Value)> = Vec::new();
    for entry in entries {
        match entry.0.array_index() {
            Some(index) => indexes.push((index, entry)),
            None => strings.push(entry),
        }
    }
    indexes.sort_by_key(|(index, _)| *index);
    let mut ordered: Vec<&(JsonString, Value)> = indexes.into_iter().map(|(_, e)| e).collect();
    ordered.extend(strings);
    ordered
}

fn serialize(value: &Value, gap: &str, indent: &str, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(Number::Float(number)) => out.push_str(&format_js_number(*number)),
        Value::Number(Number::Exact(number)) => out.push_str(number),
        Value::String(text) => push_quoted_string(text, out),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            if gap.is_empty() {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    serialize(item, gap, indent, out);
                }
                out.push(']');
                return;
            }
            let next = format!("{indent}{gap}");
            out.push_str("[\n");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&next);
                serialize(item, gap, &next, out);
            }
            out.push('\n');
            out.push_str(indent);
            out.push(']');
        }
        Value::Object(entries) => {
            if entries.is_empty() {
                out.push_str("{}");
                return;
            }
            let ordered = ordered_entries(entries);
            if gap.is_empty() {
                out.push('{');
                for (index, (key, item)) in ordered.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    push_quoted_string(key, out);
                    out.push(':');
                    serialize(item, gap, indent, out);
                }
                out.push('}');
                return;
            }
            let next = format!("{indent}{gap}");
            out.push_str("{\n");
            for (index, (key, item)) in ordered.iter().enumerate() {
                if index > 0 {
                    out.push_str(",\n");
                }
                out.push_str(&next);
                push_quoted_string(key, out);
                out.push_str(": ");
                serialize(item, gap, &next, out);
            }
            out.push('\n');
            out.push_str(indent);
            out.push('}');
        }
    }
}

/// Parse strict RFC 8259 JSON.
pub fn parse(text: &str) -> Result<Value, JsonError> {
    let mut parser = Parser::new(text);
    parser.skip_whitespace();
    let value = parser.parse_value(0)?;
    parser.skip_whitespace();
    if parser.at < text.len() {
        let ch = parser.peek().unwrap_or(' ');
        return Err(parser.error(
            format!("Unexpected token '{ch}' after JSON value"),
            parser.at,
        ));
    }
    Ok(value)
}

/// Serialize a parsed value like `JSON.stringify(value, null, space)`.
/// `gap` is the indentation string; an empty string gives compact output.
pub fn stringify(value: &Value, gap: &str) -> String {
    let gap: String = gap.chars().take(10).collect();
    let mut out = String::new();
    serialize(value, &gap, "", &mut out);
    out
}

/// Rewrites insignificant whitespace of validated JSON while copying every
/// original token from the source text unchanged.
struct TokenFormatter<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
}

impl<'a> TokenFormatter<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            at: 0,
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(byte) = self.bytes.get(self.at) {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn format_value(&mut self, gap: &str, indent: &str, out: &mut String) {
        self.skip_whitespace();
        match self.peek() {
            Some(b'{') => self.format_object(gap, indent, out),
            Some(b'[') => self.format_array(gap, indent, out),
            Some(b'"') => self.copy_string(out),
            Some(_) => self.copy_scalar(out),
            None => {}
        }
    }

    /// Copies a number or literal token (`true`, `false`, `null`) verbatim.
    fn copy_scalar(&mut self, out: &mut String) {
        let start = self.at;
        while let Some(byte) = self.peek() {
            if matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b',' | b']' | b'}') {
                break;
            }
            self.at += 1;
        }
        out.push_str(&self.text[start..self.at]);
    }

    /// Copies a complete JSON string token, escapes included, verbatim.
    fn copy_string(&mut self, out: &mut String) {
        let start = self.at;
        self.at += 1; // opening quote
        while let Some(byte) = self.peek() {
            match byte {
                b'\\' => self.at += 2,
                b'"' => {
                    self.at += 1;
                    break;
                }
                _ => self.at += 1,
            }
        }
        out.push_str(&self.text[start..self.at]);
    }

    fn format_object(&mut self, gap: &str, indent: &str, out: &mut String) {
        self.at += 1; // '{'
        out.push('{');
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.at += 1;
            out.push('}');
            return;
        }
        let next = format!("{indent}{gap}");
        loop {
            if gap.is_empty() {
                self.skip_whitespace();
            } else {
                out.push('\n');
                out.push_str(&next);
                self.skip_whitespace();
            }
            self.copy_string(out); // key
            self.skip_whitespace();
            self.at += 1; // ':'
            out.push(':');
            if !gap.is_empty() {
                out.push(' ');
            }
            self.format_value(gap, &next, out);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => {
                    self.at += 1;
                    out.push(',');
                }
                Some(b'}') => {
                    self.at += 1;
                    if !gap.is_empty() {
                        out.push('\n');
                        out.push_str(indent);
                    }
                    out.push('}');
                    return;
                }
                _ => return,
            }
        }
    }

    fn format_array(&mut self, gap: &str, indent: &str, out: &mut String) {
        self.at += 1; // '['
        out.push('[');
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.at += 1;
            out.push(']');
            return;
        }
        let next = format!("{indent}{gap}");
        loop {
            if gap.is_empty() {
                self.skip_whitespace();
            } else {
                out.push('\n');
                out.push_str(&next);
                self.skip_whitespace();
            }
            self.format_value(gap, &next, out);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => {
                    self.at += 1;
                    out.push(',');
                }
                Some(b']') => {
                    self.at += 1;
                    if !gap.is_empty() {
                        out.push('\n');
                        out.push_str(indent);
                    }
                    out.push(']');
                    return;
                }
                _ => return,
            }
        }
    }
}

fn format_tokens(text: &str, gap: &str) -> String {
    let gap: String = gap.chars().take(10).collect();
    let mut formatter = TokenFormatter::new(text);
    let mut out = String::with_capacity(text.len());
    formatter.format_value(&gap, "", &mut out);
    out
}

fn is_transformable(value: &Value) -> bool {
    matches!(value, Value::Null | Value::Array(_) | Value::Object(_))
}

/// Reference `isValid(text)`: true for a JSON object, array or null.
pub fn is_valid(text: &str) -> bool {
    matches!(parse(text), Ok(value) if is_transformable(&value))
}

/// Reference `escape(text)`: escape valid JSON text as a JSON string body.
pub fn escape(text: &str) -> String {
    if is_valid(text) {
        quote_body_text(text)
    } else {
        text.to_string()
    }
}

/// Reference `unescape(text)`: parse text, adding missing outer quotes first.
pub fn unescape(text: &str) -> String {
    let mut formatted = String::with_capacity(text.len() + 2);
    if !text.starts_with('"') {
        formatted.push('"');
    }
    formatted.push_str(text);
    if !text.ends_with('"') {
        formatted.push('"');
    }
    match parse(&formatted) {
        Ok(Value::String(value)) => value.to_text(),
        _ => text.to_string(),
    }
}

/// Beautify a JSON object, array or `null` by changing only insignificant
/// whitespace. Every original token — including duplicate object keys, key
/// order, number literals and string escapes — is kept exactly as written.
pub fn beautify(text: &str, gap: Option<&str>) -> String {
    match parse(text) {
        Ok(value) if is_transformable(&value) => format_tokens(text, gap.unwrap_or("")),
        _ => text.to_string(),
    }
}

/// Compact a JSON object, array or `null` by removing insignificant
/// whitespace, keeping every original token and its order.
pub fn uglify(text: &str) -> String {
    match parse(text) {
        Ok(value) if is_transformable(&value) => format_tokens(text, ""),
        _ => text.to_string(),
    }
}

fn describe_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Result of the validation command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    pub ok: bool,
    pub message: String,
}

/// Check JSON syntax and report the top-level type.
pub fn validate(text: &str) -> Validation {
    match parse(text) {
        Err(error) => Validation {
            ok: false,
            message: format!("Invalid JSON: {}", error.message),
        },
        Ok(value) => {
            let kind = describe_type(&value);
            if matches!(kind, "object" | "array" | "null") {
                Validation {
                    ok: true,
                    message: format!("Valid JSON ({kind})."),
                }
            } else {
                Validation {
                    ok: true,
                    message: format!(
                        "Valid JSON ({kind}). Only objects, arrays and null are transformed by this helper."
                    ),
                }
            }
        }
    }
}

/// Indentation string for the manifest's choice setting ("2", "4" or "tab").
pub fn indent_for_setting(value: Option<&str>) -> Option<String> {
    match value {
        None | Some("") => None,
        Some("tab") | Some("\\t") => Some("\t".to_string()),
        Some(text) if is_canonical_integer(text) => {
            let count = text.parse::<usize>().unwrap_or(10).min(10);
            if count >= 1 {
                Some(" ".repeat(count))
            } else {
                None
            }
        }
        Some(text) => Some(text.chars().take(10).collect()),
    }
}

fn is_canonical_integer(text: &str) -> bool {
    text == "0"
        || (!text.is_empty()
            && !text.starts_with('0')
            && text.bytes().all(|byte| byte.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_formatting_follows_javascript() {
        let cases = [
            ("1e-7", "1e-7"),
            ("1.2e-7", "1.2e-7"),
            ("0.0000012", "0.0000012"),
            ("1e21", "1e+21"),
            ("1e20", "100000000000000000000"),
            ("123.45", "123.45"),
            ("1.0", "1"),
            ("-0.0", "0"),
            ("1e23", "1e+23"),
            ("1.2345678901234567e20", "123456789012345670000"),
            ("0.1", "0.1"),
            ("1234567890123456.0", "1234567890123456"),
            ("5e-324", "5e-324"),
            ("1.7976931348623157e308", "1.7976931348623157e+308"),
            ("9007199254740992.0", "9007199254740992"),
            ("1.234567890123456", "1.234567890123456"),
        ];
        for (token, expected) in cases {
            let value: f64 = token.parse().unwrap();
            assert_eq!(format_js_number(value), expected, "token {token}");
        }
    }

    #[test]
    fn exact_decimal_matches_json_bigint_formatting() {
        assert_eq!(
            exact_decimal("9007199254740993").unwrap(),
            "9007199254740993"
        );
        assert_eq!(
            exact_decimal("123456789012345678901234567890").unwrap(),
            "1.2345678901234567890123456789e+29"
        );
        assert_eq!(exact_decimal("1.2300000000000000").unwrap(), "1.23");
        assert_eq!(exact_decimal("-0.000000").unwrap(), "0");
        assert_eq!(
            exact_decimal("100000000000000000000").unwrap(),
            "100000000000000000000"
        );
        assert_eq!(exact_decimal("1e20").unwrap(), "100000000000000000000");
        assert_eq!(exact_decimal("1e21").unwrap(), "1e+21");
    }

    #[test]
    fn long_numbers_use_exact_decimal() {
        let value = parse(r#"{"a":9007199254740993,"b":12345678901234567890}"#).unwrap();
        assert_eq!(
            stringify(&value, ""),
            r#"{"a":9007199254740993,"b":12345678901234567890}"#
        );
    }

    #[test]
    fn format_preserves_lone_surrogates_while_unescape_replaces_them() {
        assert_eq!(beautify(r#"{"a":"\ud800"}"#, None), r#"{"a":"\ud800"}"#);
        assert_eq!(unescape(r#""\ud800""#), "\u{fffd}");
        assert_eq!(
            beautify(r#"{"a":"\ud83d\ude00"}"#, None),
            r#"{"a":"\ud83d\ude00"}"#
        );
    }

    #[test]
    fn formatters_preserve_tokens_and_order() {
        let input = r#"{"b":1.0,"a":"\ud800","b":2,"2":3,"1":4}"#;
        assert_eq!(uglify(input), input);
        assert_eq!(
            beautify(input, Some("  ")),
            "{\n  \"b\": 1.0,\n  \"a\": \"\\ud800\",\n  \"b\": 2,\n  \"2\": 3,\n  \"1\": 4\n}"
        );
    }

    #[test]
    fn large_objects_parse_in_linear_time() {
        let mut text = String::from("{");
        for index in 0..10_000 {
            if index > 0 {
                text.push(',');
            }
            text.push_str(&format!("\"key{index}\":{index}"));
        }
        text.push('}');
        let value = parse(&text).unwrap();
        let Value::Object(entries) = value else {
            panic!("object expected");
        };
        assert_eq!(entries.len(), 10_000);
        assert_eq!(uglify(&text), text);
    }

    #[test]
    fn integer_like_keys_sort_first() {
        let value = parse(r#"{"2":1,"1":2,"a":3,"b":4,"0":5}"#).unwrap();
        assert_eq!(stringify(&value, ""), r#"{"0":5,"1":2,"2":1,"a":3,"b":4}"#);
    }

    #[test]
    fn duplicate_keys_keep_last_value_and_position() {
        let value = parse(r#"{"a":1,"b":2,"a":3}"#).unwrap();
        assert_eq!(stringify(&value, ""), r#"{"a":3,"b":2}"#);
    }

    #[test]
    fn nesting_limit_is_enforced() {
        let deep = format!(
            "{}1{}",
            "[".repeat(MAX_DEPTH + 1),
            "]".repeat(MAX_DEPTH + 1)
        );
        assert!(parse(&deep).is_err());
        let shallow = format!("{}1{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        assert!(parse(&shallow).is_ok());
    }

    #[test]
    fn line_columns_count_unicode_scalars() {
        let error = parse("{\n  \"名字\": 🚀\n}").unwrap_err();
        assert!(
            error.message.contains("at line 2, column 9"),
            "{}",
            error.message
        );
    }
}
