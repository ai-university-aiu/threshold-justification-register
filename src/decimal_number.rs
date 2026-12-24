// Import the ordering type - Purpose: Numbers are compared by hand, without binary rounding
use std::cmp::Ordering;

// Set the longest accepted number text - Purpose: Bound hostile input
const DECIMAL_NUMBER_TEXT_LIMIT: usize = 100;
// Set the largest accepted power of ten - Purpose: Bound hostile input
const DECIMAL_NUMBER_POWER_LIMIT: i64 = 100_000;

// Derive comparing for equality and copying - Purpose: The normal form makes equal numbers identical
#[derive(Clone, Debug, PartialEq, Eq)]
// Define the structure Decimal - Purpose: The value is zero point digits times ten to the point
pub struct Decimal {
    // The sign - Purpose: Zero is never negative
    negative: bool,
    // The significant digits - Purpose: No leading and no trailing zeros, empty for zero
    digits: String,
    // The place of the decimal point - Purpose: Orders numbers by size
    point: i64,
}

// Define a function called decimal_number_parse with a text - Purpose: Read one finite decimal exactly, or nothing
pub fn decimal_number_parse(text: &str) -> Option<Decimal> {
    // Refuse very long text - Purpose: Bound hostile input
    if text.len() > DECIMAL_NUMBER_TEXT_LIMIT { return None; }
    // Take off the sign - Purpose: Plus and minus are allowed once
    let (negative, body) = match text.strip_prefix('-') { Some(rest) => (true, rest), None => (false, text.strip_prefix('+').unwrap_or(text)) };
    // Split off the exponent - Purpose: 3e-1 equals 0.3
    let (mantissa, power) = match body.split_once(['e', 'E']) { Some((left, right)) => (left, decimal_number_power(right)?), None => (body, 0) };
    // Split at the point - Purpose: Whole and fraction parts
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    // Join the parts - Purpose: One digit string
    let joined = format!("{whole}{fraction}");
    // Require digits only - Purpose: Words such as nan and inf are refused
    if joined.is_empty() || !joined.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    // Drop leading zeros - Purpose: Normal form
    let trimmed = joined.trim_start_matches('0');
    // Place the point - Purpose: Count the dropped zeros
    let point = whole.len() as i64 - (joined.len() - trimmed.len()) as i64 + power;
    // Drop trailing zeros - Purpose: 0.30 equals 0.3
    let digits = trimmed.trim_end_matches('0').to_string();
    // Return zero in one shape - Purpose: Minus zero equals zero
    if digits.is_empty() { return Some(Decimal { negative: false, digits, point: 0 }); }
    // Return the number when its size is bounded - Purpose: Printing stays cheap
    (point.abs() <= DECIMAL_NUMBER_POWER_LIMIT).then_some(Decimal { negative, digits, point })
}

// Define a function called decimal_number_power with a text - Purpose: Read the exponent part
fn decimal_number_power(text: &str) -> Option<i64> {
    // Take off the sign - Purpose: Only digits remain
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    // Require a few digits - Purpose: Bound hostile input
    if digits.is_empty() || digits.len() > 6 || !digits.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    // Convert with the sign - Purpose: The parser accepts both signs
    text.parse().ok()
}

// Implement ordering - Purpose: The check and status rules compare numbers
impl Ord for Decimal {
    // Define comparing - Purpose: Sign first, then size
    fn cmp(&self, other: &Self) -> Ordering {
        // Rank the sign - Purpose: Negative, zero, positive
        let rank = |number: &Decimal| if number.digits.is_empty() { 0 } else if number.negative { -1 } else { 1 };
        // Compare the size without sign - Purpose: Point first, then digits
        let size = (self.point, &self.digits).cmp(&(other.point, &other.digits));
        // Combine sign and size - Purpose: Sizes reverse for negative numbers
        rank(self).cmp(&rank(other)).then(if self.negative { size.reverse() } else { size })
    }
}

// Implement partial ordering - Purpose: Required by the comparison operators
impl PartialOrd for Decimal {
    // Define comparing - Purpose: Every pair is ordered
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

// Implement printing - Purpose: One canonical text for each number
impl std::fmt::Display for Decimal {
    // Define formatting - Purpose: Plain form for ordinary sizes, scientific form for extreme ones
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Print zero - Purpose: It has no digits
        if self.digits.is_empty() { return out.write_str("0"); }
        // Choose the sign - Purpose: Only negatives carry one
        let sign = if self.negative { "-" } else { "" };
        // Use scientific form for extreme sizes - Purpose: Never print thousands of zeros
        if self.point > 40 || self.point < -30 { return write!(out, "{sign}0.{}e{}", self.digits, self.point); }
        // Print a pure fraction - Purpose: Zeros follow the point
        if self.point <= 0 { return write!(out, "{sign}0.{}{}", "0".repeat((-self.point) as usize), self.digits); }
        // Find the split - Purpose: Where the point falls
        let split = self.point as usize;
        // Print a whole number - Purpose: Pad with zeros
        if split >= self.digits.len() { return write!(out, "{sign}{}{}", self.digits, "0".repeat(split - self.digits.len())); }
        // Print both parts - Purpose: The ordinary case
        write!(out, "{sign}{}.{}", &self.digits[..split], &self.digits[split..])
    }
}
