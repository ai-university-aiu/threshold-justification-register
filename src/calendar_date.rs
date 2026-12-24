// Derive ordering - Purpose: Year, then month, then day gives calendar order
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// Define the structure CalendarDate - Purpose: A date passed in by a person, never read from a clock
pub struct CalendarDate {
    // The year - Purpose: Four digits
    pub year: u16,
    // The month - Purpose: One to twelve
    pub month: u8,
    // The day - Purpose: Valid for the month
    pub day: u8,
}

// Define a function called calendar_date_parse with a text - Purpose: Accept only a real year-month-day date
pub fn calendar_date_parse(text: &str) -> Option<CalendarDate> {
    // Require the exact shape - Purpose: Ten characters with two hyphens
    let shaped = text.len() == 10 && text.bytes().enumerate().all(|(place, byte)| if place == 4 || place == 7 { byte == b'-' } else { byte.is_ascii_digit() });
    // Stop on a wrong shape - Purpose: No guessing
    if !shaped { return None; }
    // Read the three parts - Purpose: The shape guarantees digits
    let (year, month, day): (u16, u8, u8) = (text[0..4].parse().ok()?, text[5..7].parse().ok()?, text[8..10].parse().ok()?);
    // Decide leap years - Purpose: February changes length
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    // Find the month length - Purpose: Refuse impossible dates
    let length = match month { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 if leap => 29, 2 => 28, _ => 0 };
    // Return a valid date - Purpose: Hand it over
    (day >= 1 && day <= length).then_some(CalendarDate { year, month, day })
}

// Implement printing - Purpose: Reports repeat the date
impl std::fmt::Display for CalendarDate {
    // Define formatting - Purpose: Same shape as the input
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(out, "{:04}-{:02}-{:02}", self.year, self.month, self.day) }
}
