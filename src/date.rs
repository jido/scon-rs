use alloc::string::String;
use alloc::string::ToString;
//use alloc::fmt::Display;
use serde::ser::{Serialize, Serializer};

/// Represents a Scon date.
#[derive(Clone,/* Display,*/ PartialEq, Hash)]
pub struct Date(String);
/// Represents a Scon date with a time component and timezone.
#[derive(Clone,/* Display,*/ PartialEq, Hash)]
pub struct DateTime(String);

/*
#[cfg(not(feature = "std"))]
#[derive(Copy, Clone)]
enum D {
    Date(time::Date),
}

#[cfg(feature = "std")]
#[derive(Copy, Clone)]
enum D {
    Date(NaiveDate),
}

#[cfg(not(feature = "std"))]
#[derive(Copy, Clone)]
enum DT {
    DateTime(time::OffsetDateTime),
}

#[cfg(feature = "std")]
#[derive(Copy, Clone)]
enum DT {
    DateTime(DateTime),
}
*/

impl Eq for Date {}
impl Eq for DateTime {}

/// For a date string, gives the length of the prefix which makes up a date
fn scan_date_part(chars: &[u8]) -> Option<usize> {
    let mut saved_sep = 0;
    let mut i = 0;
    const MIN_YEARNUM_LEN: usize = 4;
    const MONTHNUM_LEN: usize = 2;
    const DAYNUM_LEN: usize = 2;

    while i < chars.len() {
        match chars[i] {
            b'-' => {
                if saved_sep <= 1 {
                    if i != 0 && i < saved_sep + MIN_YEARNUM_LEN {
                        return None;
                    }
                    saved_sep = i + 1;
                } else if i != saved_sep + MONTHNUM_LEN {
                    return None;
                }
            }
            a if a.is_ascii_digit() => {
                if saved_sep > 1 && i == saved_sep + MONTHNUM_LEN {
                    return None;
                }
            }
            _ => {
                return None;
            }
        }
        i += 1;
        if saved_sep > 1 && i == saved_sep + MONTHNUM_LEN + 1 + DAYNUM_LEN {
            return Some(i);
        }
    }
    None
}

impl Date {
    /// The Scon date as a str
    pub fn as_str(&self) -> &str {
        &self.0
    }
    
    /// New Scon date from a str which must be in the format 'year-MM-DD'
    /// where the year has at least 4 digits and can be < 0
    ///
    /// # Example
    ///
    /// ```
    /// use serde_scon::Date;
    ///
    /// let date1 = Date::from_str("2026-12-01");
    /// let date2 = Date::from_str("0000-12-31");
    /// let date3 = Date::from_str("-1020304-01-13");
    /// let date4 = Date::from_str("26-09-09");
    /// let date5 = Date::from_str("today");
    /// let date6 = Date::from_str("20261201");
    /// let date7 = Date::from_str("2026-12-01-123");
    /// let result: Vec<_> = vec![date1, date2, date3, date4, date5, date6, date7].iter().map(Option::is_some).collect();
    /// println!("{:?}", result);
    /// assert!(result == vec![true, true, true, false, false, false, false]);
    /// ```
    pub fn from_str(s: &str) -> Option<Date> {
        match scan_date_part(s.as_bytes()) {
            Some(len) if len == s.len() => Some(Date(s.to_string())),
            _ => None,
        }
    }
}

impl DateTime {
    /// The Scon date-time as a str
    pub fn as_str(&self) -> &str {
        &self.0
    }
    
    /// New Scon date-time from a str which must be in the format 'year-MM-DDThh:mm:ss.millis±zh:zm[timezone]'
    /// where millis and timezone are optional, the year has at least 4 digits and can be < 0
    ///
    /// # Example
    ///
    /// ```
    /// use serde_scon::DateTime;
    ///
    /// let date1 = DateTime::from_str("2026-12-01T13:13:13Z");
    /// let date2 = DateTime::from_str("0000-12-31T23:59:59+04:00");
    /// let date3 = DateTime::from_str("-1020304-01-13T00:00:00.000001-03:45[Europe/London]");
    /// let date4 = DateTime::from_str("2026-09-09T01:02:4");
    /// let date5 = DateTime::from_str("now");
    /// let date6 = DateTime::from_str("20261201 131313");
    /// let date7 = DateTime::from_str("2026-12-01T13:13:13[+04:00]x");
    /// let result: Vec<_> = vec![date1, date2, date3, date4, date5, date6, date7].iter().map(Option::is_some).collect();
    /// println!("{:?}", result);
    /// assert!(result == vec![true, true, true, false, false, false, false]);
    /// ```
    pub fn from_str(s: &str) -> Option<DateTime> {
        let chars: &[u8] = s.as_bytes();    // expecting ASCII
        const TIMEPART_LEN: usize = 8;
        const OFFSETPART_LEN: usize = 6;
        const HOURNUM_LEN: usize = 2;
        const MINUTENUM_LEN: usize = 2;

        let time = match scan_date_part(chars) {
            Some(date_l) if (date_l + TIMEPART_LEN < chars.len() && chars[date_l] == b'T') => {
                date_l + 1
            }
            _ => {
                return None;
            }
        };
        
        for j in 0..TIMEPART_LEN {
            let char = chars[time + j];
            if j == HOURNUM_LEN || j == HOURNUM_LEN + 1 + MINUTENUM_LEN {
                if char != b':' {
                    return None;
                }
            } else if !char.is_ascii_digit() {
                return None;
            }
        }
        let mut next = time + TIMEPART_LEN;
        if next < chars.len() && chars[next] == b'.' {  // fraction of seconds
            let mut i = next + 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i == next + 1 {   // no digit after '.'
                return None;
            }
            next = i;
        }
        if next + OFFSETPART_LEN <= chars.len() && (chars[next] == b'+' || chars[next] == b'-') { // time offset ±hh:mm
            for j in 1..OFFSETPART_LEN {
                let char = chars[next + j];
                if j == 1 + HOURNUM_LEN {
                    if char != b':' {
                        return None;
                    }
                } else if !char.is_ascii_digit() {
                    return None;
                }
            }
            next += OFFSETPART_LEN;
        } else if next < chars.len() && chars[next] == b'Z' {
            next += 1;
        }
        if next < chars.len() {
            if chars[next] == b'[' {      // named timezone
                let mut i = next + 1;
                while i < chars.len() && chars[i] != b']' {
                    i += 1;
                }
                if i == next + 1 || i + 1 != chars.len() {  // nothing after '[' or ']' isn't last
                    return None;
                }
            } else {    // unexpected chars
                return None;
            }
        }
        Some(DateTime(s.to_string()))
    }
}

pub(crate) const DATE_TOKEN: &str = "$serde_scon::private::Date";
pub(crate) const DATETIME_TOKEN: &str = "$serde_scon::private::DateTime";

impl Serialize for Date {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_newtype_struct(DATE_TOKEN, self.as_str())
    }
}

/*
impl Display for Date {
    fn fmt(&self) -> &str {
        &self.0
    }
}*/
