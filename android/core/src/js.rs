//! JavaScript number semantics that the website (`app.js`) uses to show numbers.
//!
//! The app must show the same text as the website for the same inputs, so these
//! functions follow the ECMAScript algorithms, not Rust's own formatting:
//! - [`to_string`] is `Number.prototype.toString()`.
//! - [`to_fixed`] is `Number.prototype.toFixed(digits)`.
//! - [`format_number`] is the website's `formatNumber(n, decimals)`.
//! - [`parse_float`] is the global `parseFloat(string)`.
//! - [`round`] is `Math.round(x)`.
//! - [`to_string_12_significant`] is `String(parseFloat(x.toPrecision(12)))`.

/// The exact decimal value of a finite, non-negative `f64`: significant digits
/// (no leading or trailing zeros) and the decimal exponent of the first digit.
/// The value is `0.d1d2d3... x 10^point`. Zero gives empty digits.
struct Decimal {
    digits: Vec<u8>,
    point: i32,
}

impl Decimal {
    /// The exact value. Rust prints the exact binary value when the precision
    /// is large enough, and 1100 digits covers every `f64`.
    fn exact(x: f64) -> Decimal {
        debug_assert!(x.is_finite() && x >= 0.0);
        if x == 0.0 {
            return Decimal {
                digits: Vec::new(),
                point: 0,
            };
        }
        Self::from_sci(&format!("{:.1100e}", x))
    }

    /// The shortest digits that give the same `f64` back (Rust's own choice).
    fn shortest(x: f64) -> Decimal {
        debug_assert!(x.is_finite() && x > 0.0);
        Self::from_sci(&format!("{:e}", x))
    }

    /// Parses Rust's scientific format, for example "1.2345e-7".
    fn from_sci(s: &str) -> Decimal {
        let (mantissa, exp) = s.split_once('e').expect("scientific format");
        let exp: i32 = exp.parse().expect("exponent");
        let mut digits: Vec<u8> = mantissa
            .bytes()
            .filter(u8::is_ascii_digit)
            .map(|b| b - b'0')
            .collect();
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Decimal {
            digits,
            point: exp + 1,
        }
    }

    fn to_f64(&self) -> f64 {
        if self.digits.is_empty() {
            return 0.0;
        }
        let s: String = self.digits.iter().map(|d| char::from(b'0' + d)).collect();
        format!("0.{}e{}", s, self.point).parse().expect("decimal")
    }
}

/// Adds one unit in the last place of `digits`. Returns `None` when the
/// number of digits grows (999 + 1).
fn increment(digits: &[u8]) -> Option<Vec<u8>> {
    let mut out = digits.to_vec();
    for i in (0..out.len()).rev() {
        if out[i] == 9 {
            out[i] = 0;
        } else {
            out[i] += 1;
            return Some(out);
        }
    }
    None
}

/// The digits that `Number.prototype.toString` uses for a finite `x > 0`.
///
/// ECMAScript takes the shortest digits that give `x` back; when two such
/// digit strings are equally close to `x`, it takes the one with the even last
/// digit. Rust takes the shortest and closest digits, so only the tie needs
/// extra work: a tie means that the exact value of `x` is the midpoint
/// `P5` of the candidates `P` and `P + 1`.
fn js_digits(x: f64) -> Decimal {
    let shortest = Decimal::shortest(x);
    let exact = Decimal::exact(x);
    let k = shortest.digits.len();
    if exact.point == shortest.point && exact.digits.len() == k + 1 && exact.digits[k] == 5 {
        let low = exact.digits[..k].to_vec();
        if let Some(high) = increment(&low) {
            let even = if low[k - 1].is_multiple_of(2) {
                low
            } else {
                high
            };
            let mut candidate = Decimal {
                digits: even,
                point: shortest.point,
            };
            while candidate.digits.last() == Some(&0) {
                candidate.digits.pop();
            }
            if candidate.to_f64() == x {
                return candidate;
            }
        }
    }
    shortest
}

/// `Number.prototype.toString()` for any `f64`.
pub fn to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let d = js_digits(x.abs());
    let k = d.digits.len() as i32;
    let n = d.point;
    let digits: String = d.digits.iter().map(|v| char::from(b'0' + v)).collect();
    let body = if k <= n && n <= 21 {
        format!("{}{}", digits, "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{}", "0".repeat((-n) as usize), digits)
    } else {
        let e = n - 1;
        let exp = if e >= 0 {
            format!("e+{}", e)
        } else {
            format!("e-{}", -e)
        };
        if k == 1 {
            format!("{}{}", digits, exp)
        } else {
            format!("{}.{}{}", &digits[..1], &digits[1..], exp)
        }
    };
    format!("{}{}", sign, body)
}

/// `Number.prototype.toFixed(f)`: rounds the exact value, with a tie going to
/// the larger magnitude.
pub fn to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.abs() >= 1e21 || x.is_infinite() {
        return to_string(x);
    }
    let (sign, x) = if x < 0.0 { ("-", -x) } else { ("", x) };
    let exact = format!("{:.1100}", x);
    let (int_part, frac_part) = exact.split_once('.').expect("fixed format");
    let mut digits: Vec<u8> = int_part
        .bytes()
        .chain(frac_part.bytes().take(f))
        .map(|b| b - b'0')
        .collect();
    let round_up = frac_part.as_bytes()[f] >= b'5';
    let mut int_len = int_part.len();
    if round_up {
        match increment(&digits) {
            Some(d) => digits = d,
            None => {
                digits = std::iter::once(1)
                    .chain(std::iter::repeat_n(0, digits.len()))
                    .collect();
                int_len += 1;
            }
        }
    }
    let text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    if f == 0 {
        format!("{}{}", sign, text)
    } else {
        format!("{}{}.{}", sign, &text[..int_len], &text[int_len..])
    }
}

/// `parseFloat(x.toPrecision(p))` for `p >= 1`: the exact value of `x` rounded to `p`
/// significant digits, with a tie going to the larger magnitude, read back as a number.
fn to_precision_value(x: f64, p: usize) -> f64 {
    debug_assert!(p >= 1);
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    let mut d = Decimal::exact(x.abs());
    if d.digits.len() > p {
        let up = d.digits[p] >= 5;
        d.digits.truncate(p);
        if up {
            match increment(&d.digits) {
                Some(v) => d.digits = v,
                None => {
                    d.digits = vec![1];
                    d.point += 1;
                }
            }
        }
    }
    let v = d.to_f64();
    if x < 0.0 {
        -v
    } else {
        v
    }
}

/// `String(parseFloat(x.toPrecision(12)))`: 12 significant digits remove the float noise
/// of a unit conversion (1.005 g gives 1004.9999999999999 mg, shown as "1005").
pub fn to_string_12_significant(x: f64) -> String {
    to_string(to_precision_value(x, 12))
}

/// The website's `formatNumber(n, decimals)`:
/// `NaN` shows "—"; an integer shows as is when `decimals <= 2`;
/// any other number shows `parseFloat(n.toFixed(decimals)).toString()`.
pub fn format_number(n: f64, decimals: usize) -> String {
    if n.is_nan() {
        return "—".to_string();
    }
    if n.is_finite() && n.fract() == 0.0 && decimals <= 2 {
        return to_string(n);
    }
    to_string(parse_float(&to_fixed(n, decimals)))
}

/// `formatNumber(n)` with the default of 2 decimals.
pub fn fmt(n: f64) -> String {
    format_number(n, 2)
}

/// The global `parseFloat(string)`: the longest prefix that is a decimal
/// literal, after leading white space. Returns `NaN` when there is none.
pub fn parse_float(s: &str) -> f64 {
    let s = s.trim_start();
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    if s[i..].starts_with("Infinity") {
        return if b.first() == Some(&b'-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut digits = i - int_start;
    if i < b.len() && b[i] == b'.' {
        let frac_start = i + 1;
        let mut j = frac_start;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        digits += j - frac_start;
        if digits > 0 {
            i = j;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_start {
            i = j;
        }
    }
    let literal = &s[..i];
    // Rust does not accept "5." or ".5" with a sign in every form, so normalise.
    let normalised = literal.replace("+.", "+0.").replace("-.", "-0.");
    let normalised = if normalised.starts_with('.') {
        format!("0{}", normalised)
    } else {
        normalised
    };
    let normalised = normalised.replacen(".e", ".0e", 1).replacen(".E", ".0E", 1);
    let normalised = if normalised.ends_with('.') {
        format!("{}0", normalised)
    } else {
        normalised
    };
    normalised.parse().unwrap_or(f64::NAN)
}

/// The value of a number field, as the website reads it with
/// `parseFloat(input.value)`.
///
/// A browser number field gives an empty value for text that is not a number,
/// so text that is not a complete number gives `NaN` here. A "," also gives `NaN`,
/// as in the browser: "25,000" must not become 25. A number that ends in "."
/// (while the user types "5.") counts as complete. A number too large for a double
/// ("1e400") also gives `NaN` (Android 0.1 review finding F10), so a field never holds Infinity.
pub fn parse_input(text: &str) -> f64 {
    let t = text.trim();
    if t.is_empty() {
        return f64::NAN;
    }
    let b = t.as_bytes();
    let mut i = 0;
    if b[0] == b'-' {
        i = 1;
    }
    let mut digits = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return f64::NAN;
        }
    }
    if i != b.len() {
        return f64::NAN;
    }
    let v = parse_float(t);
    if v.is_finite() {
        v
    } else {
        f64::NAN
    }
}

/// `true` when `text` is an HTML "valid floating-point number", which a browser number
/// input keeps as its value: no spaces around it, and a digit after each ".". The
/// calculators accept "5." while the user types; Quick Reference uses this stricter rule,
/// as its paired fields copy the value at once.
pub fn is_html_number(text: &str) -> bool {
    let b = text.as_bytes();
    text.trim() == text
        && is_filled(text)
        && b.iter()
            .enumerate()
            .all(|(i, &c)| c != b'.' || b.get(i + 1).is_some_and(u8::is_ascii_digit))
}

/// `true` when the website would treat the field as filled: the browser keeps
/// the text of a valid number and empties any other text.
pub fn is_filled(text: &str) -> bool {
    !parse_input(text).is_nan()
}

/// `Math.round(x)`: the nearest integer, with a tie going towards +Infinity.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let floor = x.floor();
    if x - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// JavaScript truthiness of a number: `false` for 0, -0, and NaN.
pub fn truthy(x: f64) -> bool {
    !(x == 0.0 || x.is_nan())
}

/// `n.toLocaleString('en-US')` with the default of at most 3 fraction digits.
pub fn to_locale(n: f64) -> String {
    group_thousands(&to_string(parse_float(&to_fixed(n, 3))))
}

/// `n.toLocaleString('en-US', { maximumSignificantDigits: 12 })`.
/// ICU rounds the shortest decimal form of `n`, with a tie going away from zero.
pub fn to_locale_12_significant(n: f64) -> String {
    if !n.is_finite() || n == 0.0 {
        return group_thousands(&to_string(n));
    }
    let sign = if n < 0.0 { "-" } else { "" };
    let mut d = js_digits(n.abs());
    if d.digits.len() > 12 {
        let up = d.digits[12] >= 5;
        d.digits.truncate(12);
        if up {
            match increment(&d.digits) {
                Some(v) => d.digits = v,
                None => {
                    d.digits = vec![1];
                    d.point += 1;
                }
            }
        }
        while d.digits.last() == Some(&0) {
            d.digits.pop();
        }
    }
    let digits: String = d.digits.iter().map(|v| char::from(b'0' + v)).collect();
    let k = digits.len() as i32;
    let n10 = d.point;
    let plain = if n10 <= 0 {
        format!("0.{}{}", "0".repeat((-n10) as usize), digits)
    } else if n10 >= k {
        format!("{}{}", digits, "0".repeat((n10 - k) as usize))
    } else {
        format!("{}.{}", &digits[..n10 as usize], &digits[n10 as usize..])
    };
    format!("{}{}", sign, group_thousands(&plain))
}

/// Puts "," between each group of three integer digits.
fn group_thousands(plain: &str) -> String {
    let (sign, rest) = match plain.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", plain),
    };
    if !rest.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        return plain.to_string();
    }
    let (int_part, frac) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };
    let mut grouped = String::new();
    for (i, c) in int_part.chars().enumerate() {
        if i > 0 && (int_part.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    match frac {
        Some(f) => format!("{}{}.{}", sign, grouped, f),
        None => format!("{}{}", sign, grouped),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values in this module are the results of the same expressions in node.

    #[test]
    // 1125899906842624.25 is exact in f64 (the step is 0.25 above 2^50): keep the literal.
    #[allow(clippy::excessive_precision)]
    fn to_string_follows_ecmascript() {
        assert_eq!(to_string(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(to_string(1e21), "1e+21");
        assert_eq!(to_string(123456789012345680000.0), "123456789012345680000");
        assert_eq!(to_string(0.000001), "0.000001");
        assert_eq!(to_string(0.0000001), "1e-7");
        assert_eq!(to_string(-1.5e-7), "-1.5e-7");
        assert_eq!(to_string(-0.0), "0");
        assert_eq!(to_string(1125899906842624.25), "1125899906842624.2");
        assert_eq!(to_string(28306372149692448.0), "28306372149692450");
        assert_eq!(to_string(f64::INFINITY), "Infinity");
    }

    #[test]
    fn to_fixed_rounds_the_exact_value_half_up() {
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(0.015, 2), "0.01");
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(-0.001, 2), "-0.00");
        assert_eq!(to_fixed(9.995, 2), "9.99");
        assert_eq!(to_fixed(99.5, 0), "100");
        assert_eq!(to_fixed(1e21, 2), "1e+21");
    }

    #[test]
    fn format_number_matches_the_website() {
        assert_eq!(format_number(26.25, 2), "26.25");
        assert_eq!(format_number(13.125, 2), "13.13");
        assert_eq!(format_number(0.015, 2), "0.01");
        assert_eq!(format_number(21.0, 2), "21");
        assert_eq!(format_number(21.0, 4), "21");
        assert_eq!(format_number(f64::NAN, 2), "—");
        assert_eq!(format_number(-0.001, 2), "0");
        assert_eq!(format_number(f64::INFINITY, 2), "Infinity");
    }

    #[test]
    fn parse_float_reads_the_longest_number_prefix() {
        assert_eq!(parse_float("12abc"), 12.0);
        assert_eq!(parse_float("  .5"), 0.5);
        assert_eq!(parse_float("5."), 5.0);
        assert_eq!(parse_float("-.5e1x"), -5.0);
        assert_eq!(parse_float("1e"), 1.0);
        assert!(parse_float("Error5").is_nan());
        assert_eq!(parse_float("-Infinity"), f64::NEG_INFINITY);
        assert!(parse_float(".").is_nan());
    }

    #[test]
    fn parse_input_accepts_only_complete_numbers() {
        assert!(parse_input("70,5").is_nan());
        assert!(parse_input("25,000").is_nan());
        assert_eq!(parse_input(" 70 "), 70.0);
        assert_eq!(parse_input("5."), 5.0);
        assert!(parse_input("7a").is_nan());
        assert!(parse_input("").is_nan());
        assert!(parse_input("-").is_nan());
        assert!(parse_input("1e").is_nan());
        // Review finding F10: too large for a double is empty, not Infinity.
        assert!(parse_input("1e400").is_nan());
        assert!(parse_input("-1e400").is_nan());
        assert_eq!(parse_input("1e308"), 1e308);
    }

    #[test]
    fn html_number_is_the_browser_number_input_rule() {
        // HTML standard, "valid floating-point number": -?(\d+(\.\d+)?|\.\d+)([eE][+-]?\d+)?
        for ok in ["70", "-5", "3.25", ".5", "-.5", "1e3", "1E-7", "0"] {
            assert!(is_html_number(ok), "{ok}");
        }
        for bad in [
            "5.", " 70 ", "70 ", " 70", "5.e2", "-", "", "abc", "25,000", "+5",
        ] {
            assert!(!is_html_number(bad), "{bad:?}");
        }
    }

    #[test]
    fn math_round_takes_ties_up() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(0.49999999999999994), 0.0);
    }

    #[test]
    fn locale_formats_group_thousands() {
        assert_eq!(to_locale(10000.0), "10,000");
        assert_eq!(to_locale(1500000.0), "1,500,000");
        assert_eq!(to_locale_12_significant(1000000.0), "1,000,000");
        assert_eq!(to_locale_12_significant(0.1 + 0.2), "0.3");
        assert_eq!(to_locale_12_significant(1234.5678), "1,234.5678");
    }

    #[test]
    fn to_string_12_significant_matches_to_precision_12() {
        // String(parseFloat(x.toPrecision(12))) in node.
        assert_eq!(to_string_12_significant(1.005 * 1000.0), "1005");
        assert_eq!(to_string_12_significant(-1.005 * 1000.0), "-1005");
        assert_eq!(to_string_12_significant(0.07 / 1000.0), "0.00007");
        assert_eq!(to_string_12_significant(0.0001 / 1000.0), "1e-7");
        assert_eq!(to_string_12_significant(1e-7 * 1000.0), "0.0001");
        assert_eq!(
            to_string_12_significant(123456789012345.0 * 1000.0),
            "123456789012000000"
        );
        assert_eq!(to_string_12_significant(250.0), "250");
        assert_eq!(to_string_12_significant(0.5 * 1000.0), "500");
        assert_eq!(to_string_12_significant(0.1 + 0.2), "0.3");
        assert_eq!(to_string_12_significant(999999999999.5), "1000000000000");
        assert_eq!(
            to_string_12_significant(1.23456789012345e-30),
            "1.23456789012e-30"
        );
    }
}
