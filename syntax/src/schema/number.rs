use bigdecimal::BigDecimal;
use num_bigint::BigInt;
use num_bigint::Sign;
use num_traits::Zero;

use crate::type_::Decimal;
use crate::type_::Int;

pub(crate) enum Number {
    Int(Int),
    Decimal(Decimal),
}

pub(crate) fn parse_word_number(text: &str) -> Option<Number> {
    if let Some(number) = parse_plain_number(text, false) {
        return Some(number);
    }
    let rest = text.strip_prefix('0')?;
    if let Some(int) = parse_int_content(rest) {
        return Some(Number::Int(int));
    }
    parse_decimal_content(rest).map(Number::Decimal)
}

pub(crate) fn parse_int_content(text: &str) -> Option<Int> {
    let (sign, rest) = parse_sign(text);
    let (radix, digits) = match rest.chars().next()? {
        'B' => (2, &rest[1 ..]),
        'D' => (10, &rest[1 ..]),
        'X' => (16, &rest[1 ..]),
        _ => (10, rest),
    };
    if digits.is_empty() || !digits.chars().all(|c| is_radix_digit(c, radix)) {
        return None;
    }
    let magnitude = BigInt::from_str_radix_checked(digits, radix)?;
    build_int(sign, magnitude).map(Int::new)
}

pub(crate) fn parse_decimal_content(text: &str) -> Option<Decimal> {
    parse_plain_decimal(text).or_else(|| parse_normalized_decimal(text))
}

fn parse_plain_number(text: &str, allow_sign: bool) -> Option<Number> {
    let (sign, rest) = parse_sign(text);
    if !allow_sign && sign != Sign::NoSign {
        return None;
    }
    let (integral, rest) = take_digits(rest);
    if integral.is_empty() {
        return None;
    }
    if let Some(fraction) = rest.strip_prefix('.') {
        if !fraction.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let decimal = build_decimal(sign, integral, fraction, 0)?;
        return Some(Number::Decimal(Decimal::new(decimal)));
    }
    if !rest.is_empty() {
        return None;
    }
    let magnitude = BigInt::from_str_radix_checked(integral, 10)?;
    build_int(sign, magnitude).map(|int| Number::Int(Int::new(int)))
}

fn parse_plain_decimal(text: &str) -> Option<Decimal> {
    let (sign, rest) = parse_sign(text);
    let (integral, rest) = take_digits(rest);
    if integral.is_empty() {
        return None;
    }
    let fraction = rest.strip_prefix('.')?;
    if !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    build_decimal(sign, integral, fraction, 0).map(Decimal::new)
}

fn parse_normalized_decimal(text: &str) -> Option<Decimal> {
    let (sign, rest) = parse_sign(text);
    let (exp, rest) = if let Some(rest) = rest.strip_prefix('E') {
        let (exp_sign, rest) = parse_sign(rest);
        let (digits, rest) = take_digits(rest);
        if digits.is_empty() {
            return None;
        }
        let mut exp: i64 = digits.parse().ok()?;
        if exp_sign == Sign::Minus {
            exp = -exp;
        }
        (exp, rest)
    } else {
        (0, rest)
    };
    let rest = rest.strip_prefix('*')?;
    let mut chars = rest.chars();
    let head = chars.next()?;
    if !head.is_ascii_digit() {
        return None;
    }
    let rest = &rest[head.len_utf8() ..];
    let tail = rest.strip_prefix('.')?;
    if !tail.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut significand = String::with_capacity(1 + tail.len());
    significand.push(head);
    significand.push_str(tail);
    let magnitude = BigInt::from_str_radix_checked(&significand, 10)?;
    if magnitude.is_zero() {
        if sign != Sign::NoSign {
            return None;
        }
    } else if head == '0' {
        return None;
    }
    let scale = tail.len() as i64 - exp;
    let significand = if sign == Sign::Minus { -magnitude } else { magnitude };
    Some(Decimal::new(BigDecimal::from_bigint(significand, scale)))
}

fn build_int(sign: Sign, magnitude: BigInt) -> Option<BigInt> {
    if magnitude.is_zero() && sign != Sign::NoSign {
        return None;
    }
    Some(if sign == Sign::Minus { -magnitude } else { magnitude })
}

fn build_decimal(sign: Sign, integral: &str, fraction: &str, exp: i64) -> Option<BigDecimal> {
    let mut significand = String::with_capacity(integral.len() + fraction.len());
    significand.push_str(integral);
    significand.push_str(fraction);
    let magnitude = BigInt::from_str_radix_checked(&significand, 10)?;
    if magnitude.is_zero() && sign != Sign::NoSign {
        return None;
    }
    let significand = if sign == Sign::Minus { -magnitude } else { magnitude };
    let scale = fraction.len() as i64 - exp;
    Some(BigDecimal::from_bigint(significand, scale))
}

fn parse_sign(text: &str) -> (Sign, &str) {
    if let Some(rest) = text.strip_prefix('+') {
        (Sign::Plus, rest)
    } else if let Some(rest) = text.strip_prefix('-') {
        (Sign::Minus, rest)
    } else {
        (Sign::NoSign, text)
    }
}

fn take_digits(text: &str) -> (&str, &str) {
    let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    text.split_at(end)
}

fn is_radix_digit(c: char, radix: u32) -> bool {
    match radix {
        2 => matches!(c, '0' | '1'),
        10 => c.is_ascii_digit(),
        16 => matches!(c, '0' ..= '9' | 'a' ..= 'f'),
        _ => false,
    }
}

trait FromStrRadixChecked {
    fn from_str_radix_checked(text: &str, radix: u32) -> Option<BigInt>;
}

impl FromStrRadixChecked for BigInt {
    fn from_str_radix_checked(text: &str, radix: u32) -> Option<BigInt> {
        use num_traits::Num;
        BigInt::from_str_radix(text, radix).ok()
    }
}
