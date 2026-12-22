//! Safe, zero-eval numeric expression and unit parser for scrubbable inputs.
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq)]
enum UnitFamily {
    Len,
    Ang,
    Pct,
    Time,
}

fn unit_spec(unit: &str) -> Option<(UnitFamily, f64)> {
    match unit {
        "px" => Some((UnitFamily::Len, 1.0)),
        "rem" | "em" => Some((UnitFamily::Len, 16.0)),
        "pt" => Some((UnitFamily::Len, 4.0 / 3.0)),
        "deg" | "°" => Some((UnitFamily::Ang, 1.0)),
        "rad" => Some((UnitFamily::Ang, 180.0 / PI)),
        "turn" => Some((UnitFamily::Ang, 360.0)),
        "%" => Some((UnitFamily::Pct, 1.0)),
        "ms" => Some((UnitFamily::Time, 1.0)),
        "s" => Some((UnitFamily::Time, 1000.0)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Op(char),
}

fn tokenize(src: &str, target_unit: Option<&str>) -> Option<Vec<Tok>> {
    let mut out = Vec::with_capacity(16);
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let rest = &src[i..];
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }
        if matches!(ch, '+' | '-' | '*' | '/' | '(' | ')') {
            out.push(Tok::Op(ch));
            i += 1;
            continue;
        }
        if ch == '×' {
            out.push(Tok::Op('*'));
            i += ch.len_utf8();
            continue;
        }
        if ch == '÷' {
            out.push(Tok::Op('/'));
            i += ch.len_utf8();
            continue;
        }
        if !ch.is_ascii_digit() && ch != '.' {
            return None;
        }
        let num_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        let mut saw_dot = false;
        if i < b.len() && b[i] == b'.' {
            saw_dot = true;
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
        if i == num_start || (saw_dot && i == num_start + 1) {
            return None;
        }
        if i < b.len() && matches!(b[i], b'e' | b'E') {
            let exp_digits = if i + 1 < b.len() && matches!(b[i + 1], b'+' | b'-') {
                i + 2 < b.len() && b[i + 2].is_ascii_digit()
            } else {
                i + 1 < b.len() && b[i + 1].is_ascii_digit()
            };
            if exp_digits {
                i += 1;
                if i < b.len() && matches!(b[i], b'+' | b'-') {
                    i += 1;
                }
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
        }
        let mut val: f64 = src[num_start..i].parse().ok()?;
        if !val.is_finite() {
            return None;
        }
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let u_start = i;
        while i < b.len() {
            let Some(uc) = src[i..].chars().next() else {
                break;
            };
            if uc.is_ascii_alphabetic() || matches!(uc, '%' | '°') {
                i += uc.len_utf8();
            } else {
                break;
            }
        }
        if i > u_start {
            let u = src[u_start..i].to_ascii_lowercase();
            if target_unit != Some(u.as_str()) {
                let (f_in, k_in) = unit_spec(&u)?;
                let (f_tgt, k_tgt) = unit_spec(target_unit?)?;
                if f_in != f_tgt {
                    return None;
                }
                val = (val * k_in) / k_tgt;
                if !val.is_finite() {
                    return None;
                }
            }
        }
        out.push(Tok::Num(val));
    }
    (!out.is_empty()).then_some(out)
}

struct Parser<'a> {
    tokens: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn expr(&mut self, depth: usize) -> Option<f64> {
        if depth > 16 {
            return None;
        }
        let mut val = self.term(depth + 1)?;
        while let Some(Tok::Op(op @ ('+' | '-'))) = self.tokens.get(self.pos).copied() {
            self.pos += 1;
            let rhs = self.term(depth + 1)?;
            val = if op == '+' { val + rhs } else { val - rhs };
            if !val.is_finite() {
                return None;
            }
        }
        Some(val)
    }

    fn term(&mut self, depth: usize) -> Option<f64> {
        if depth > 16 {
            return None;
        }
        let mut val = self.unary(depth + 1)?;
        while let Some(Tok::Op(op @ ('*' | '/'))) = self.tokens.get(self.pos).copied() {
            self.pos += 1;
            let rhs = self.unary(depth + 1)?;
            val = if op == '*' {
                val * rhs
            } else {
                if rhs == 0.0 {
                    return None;
                }
                val / rhs
            };
            if !val.is_finite() {
                return None;
            }
        }
        Some(val)
    }

    fn unary(&mut self, depth: usize) -> Option<f64> {
        if depth > 16 {
            return None;
        }
        match self.tokens.get(self.pos).copied() {
            Some(Tok::Op('+')) => {
                self.pos += 1;
                self.unary(depth + 1)
            }
            Some(Tok::Op('-')) => {
                self.pos += 1;
                self.unary(depth + 1).map(|v| -v)
            }
            _ => self.primary(depth),
        }
    }

    fn primary(&mut self, depth: usize) -> Option<f64> {
        if depth > 16 {
            return None;
        }
        match self.tokens.get(self.pos).copied()? {
            Tok::Num(v) => {
                self.pos += 1;
                Some(v)
            }
            Tok::Op('(') => {
                self.pos += 1;
                let v = self.expr(depth + 1)?;
                match self.tokens.get(self.pos).copied() {
                    Some(Tok::Op(')')) => {
                        self.pos += 1;
                        Some(v)
                    }
                    _ => None,
                }
            }
            Tok::Op(_) => None,
        }
    }
}

/// Evaluate a bounded numeric expression with optional unit conversion and relative prefix.
///
/// Supports arithmetic `+`, `-`, `*` (`×`), `/` (`÷`), parentheses, relative prefixes
/// (`+8`, `*2`, `/2` applied to `current`; negative literals such as `-8` remain absolute),
/// and same-family unit conversion (`px`/`rem`/`em`/`pt`, `deg`/`°`/`rad`/`turn`, `%`, `ms`/`s`).
/// Rejects strings longer than 64 bytes, nesting deeper than 16 levels, division by zero,
/// non-finite values, and cross-family unit mismatches.
pub fn parse_scrub_expression(text: &str, current: f64, unit: Option<&str>) -> Option<f64> {
    if !current.is_finite() {
        return None;
    }
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return None;
    }
    let normalized = trimmed.replace(',', ".").replace('\u{2212}', "-");
    let mut src = normalized.as_str();
    let rel = match src.chars().next()? {
        '+' => {
            src = &src[1..];
            Some('+')
        }
        '*' => {
            src = &src[1..];
            Some('*')
        }
        '×' => {
            src = &src['×'.len_utf8()..];
            Some('*')
        }
        '/' => {
            src = &src[1..];
            Some('/')
        }
        '÷' => {
            src = &src['÷'.len_utf8()..];
            Some('/')
        }
        _ => None,
    };
    let target_unit = unit
        .map(|u| u.trim().to_ascii_lowercase())
        .filter(|u| !u.is_empty());
    let tokens = tokenize(src.trim_start(), target_unit.as_deref())?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
    };
    let val = parser.expr(0)?;
    if parser.pos != tokens.len() || !val.is_finite() {
        return None;
    }
    let out = match rel {
        Some('+') => current + val,
        Some('*') => current * val,
        Some('/') => {
            if val == 0.0 {
                return None;
            }
            current / val
        }
        _ => val,
    };
    out.is_finite().then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_relative_and_unicode_ops() {
        assert_eq!(parse_scrub_expression("12", 5.0, None), Some(12.0));
        assert_eq!(parse_scrub_expression("-8", 10.0, None), Some(-8.0));
        assert_eq!(parse_scrub_expression("+8", 10.0, None), Some(18.0));
        assert_eq!(parse_scrub_expression("*2", 12.0, None), Some(24.0));
        assert_eq!(parse_scrub_expression("÷4", 20.0, None), Some(5.0));
        assert_eq!(
            parse_scrub_expression("(2 + 3) × 4 − 6", 0.0, None),
            Some(14.0)
        );
        assert_eq!(parse_scrub_expression("1,5 * 2", 0.0, None), Some(3.0));
    }

    #[test]
    fn unit_conversions_and_rejections() {
        assert_eq!(
            parse_scrub_expression("1.5rem", 0.0, Some("px")),
            Some(24.0)
        );
        assert_eq!(parse_scrub_expression("2em", 0.0, Some("px")), Some(32.0));
        assert_eq!(parse_scrub_expression("12pt", 0.0, Some("px")), Some(16.0));
        assert_eq!(parse_scrub_expression("+1rem", 8.0, Some("px")), Some(24.0));
        assert_eq!(
            parse_scrub_expression("0.5turn", 0.0, Some("deg")),
            Some(180.0)
        );
        assert_eq!(parse_scrub_expression("90°", 0.0, Some("deg")), Some(90.0));
        assert_eq!(
            parse_scrub_expression("1.5s", 0.0, Some("ms")),
            Some(1500.0)
        );
        assert_eq!(parse_scrub_expression("2.5 EV", 0.0, Some("EV")), Some(2.5));
        assert!(parse_scrub_expression("2s", 0.0, Some("px")).is_none());
        assert!(parse_scrub_expression("10/0", 0.0, None).is_none());
        assert!(parse_scrub_expression("/0", 10.0, None).is_none());
        assert!(parse_scrub_expression(&"1".repeat(65), 0.0, None).is_none());
        assert!(
            parse_scrub_expression(&format!("{}{}", "(".repeat(20), "1)"), 0.0, None).is_none()
        );
    }
}
