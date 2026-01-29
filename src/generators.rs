use chrono::{DateTime, Utc, NaiveDate, Duration};
use fake::Fake;
use fake::faker::name::en::{FirstName, LastName, Name};
use fake::faker::address::en::{StreetName, CityName, StateName, StateAbbr, ZipCode, CountryName};
use fake::faker::phone_number::en::PhoneNumber;
use fake::faker::internet::en::SafeEmail;
use rand::Rng;
use uuid::Uuid;

pub struct NameGenerator;

impl NameGenerator {
    /// Generate a random first name
    pub fn first_name() -> String {
        FirstName().fake()
    }

    /// Generate a random last name
    pub fn last_name() -> String {
        LastName().fake()
    }

    /// Generate a random full name
    pub fn full_name() -> String {
        Name().fake()
    }
}

pub struct DateGenerator;

impl DateGenerator {
    /// Generate a random date between two dates (inclusive)
    ///
    /// # Arguments
    /// * `start` - Start date in YYYY-MM-DD format
    /// * `end` - End date in YYYY-MM-DD format
    ///
    /// # Returns
    /// A date string in YYYY-MM-DD format
    pub fn date_range(start: &str, end: &str) -> Result<String, String> {
        let start_date = NaiveDate::parse_from_str(start, "%Y-%m-%d")
            .map_err(|e| format!("Invalid start date: {}", e))?;
        let end_date = NaiveDate::parse_from_str(end, "%Y-%m-%d")
            .map_err(|e| format!("Invalid end date: {}", e))?;

        let days_diff = (end_date - start_date).num_days();
        if days_diff < 0 {
            return Err("End date must be after start date".to_string());
        }

        let mut rng = rand::thread_rng();
        let random_days = rng.gen_range(0..=days_diff);
        let random_date = start_date + Duration::days(random_days);

        Ok(random_date.format("%Y-%m-%d").to_string())
    }

    /// Generate a random date within the past N days
    pub fn past_days(days: i64) -> String {
        let now = Utc::now();
        let past = now - Duration::days(days);
        let mut rng = rand::thread_rng();
        let random_seconds = rng.gen_range(0..=(days * 86400));
        let random_date = past + Duration::seconds(random_seconds);
        random_date.format("%Y-%m-%d").to_string()
    }

    /// Generate a random date within the next N days
    pub fn future_days(days: i64) -> String {
        let now = Utc::now();
        let mut rng = rand::thread_rng();
        let random_seconds = rng.gen_range(0..=(days * 86400));
        let random_date = now + Duration::seconds(random_seconds);
        random_date.format("%Y-%m-%d").to_string()
    }

    /// Generate a random datetime between two datetimes (inclusive)
    ///
    /// # Arguments
    /// * `start` - Start datetime as Unix timestamp (seconds)
    /// * `end` - End datetime as Unix timestamp (seconds)
    ///
    /// # Returns
    /// An ISO 8601 formatted datetime string
    pub fn datetime_range(start: i64, end: i64) -> Result<String, String> {
        if end < start {
            return Err("End datetime must be after start datetime".to_string());
        }

        let mut rng = rand::thread_rng();
        let random_timestamp = rng.gen_range(start..=end);

        let datetime = DateTime::from_timestamp(random_timestamp, 0)
            .ok_or("Invalid timestamp")?;

        Ok(datetime.to_rfc3339())
    }

    /// Generate a current datetime
    pub fn now() -> String {
        Utc::now().to_rfc3339()
    }
}

pub struct AddressGenerator;

impl AddressGenerator {
    /// Generate a random street name
    pub fn street() -> String {
        StreetName().fake()
    }

    /// Generate a random city name
    pub fn city() -> String {
        CityName().fake()
    }

    /// Generate a random state name (full)
    pub fn state_name() -> String {
        StateName().fake()
    }

    /// Generate a random state abbreviation
    pub fn state_abbr() -> String {
        StateAbbr().fake()
    }

    /// Generate a random ZIP code
    pub fn zip_code() -> String {
        ZipCode().fake()
    }

    /// Generate a random country name
    pub fn country() -> String {
        CountryName().fake()
    }

    /// Generate a complete random address
    pub fn full_address() -> serde_json::Value {
        serde_json::json!({
            "street": Self::street(),
            "city": Self::city(),
            "state": Self::state_abbr(),
            "zip": Self::zip_code(),
            "country": Self::country()
        })
    }
}

pub struct EmailGenerator;

impl EmailGenerator {
    /// Generate a random safe email address
    pub fn email() -> String {
        SafeEmail().fake()
    }

    /// Generate an email with a specific domain
    pub fn email_with_domain(domain: &str) -> String {
        let username: String = (5..15).fake::<String>();
        format!("{}@{}", username.to_lowercase().replace(' ', ""), domain)
    }
}

pub struct PhoneGenerator;

impl PhoneGenerator {
    /// Generate a random phone number
    pub fn phone() -> String {
        PhoneNumber().fake()
    }

    /// Generate a phone number in a specific format
    /// Format uses '#' for digits, e.g., "(###) ###-####"
    pub fn phone_with_format(format: &str) -> String {
        let mut rng = rand::thread_rng();
        let mut result = String::new();

        for ch in format.chars() {
            if ch == '#' {
                result.push_str(&rng.gen_range(0..10).to_string());
            } else {
                result.push(ch);
            }
        }

        result
    }
}

pub struct NumericGenerator;

impl NumericGenerator {
    /// Generate a random integer in range [min, max]
    pub fn integer(min: i64, max: i64) -> i64 {
        let mut rng = rand::thread_rng();
        rng.gen_range(min..=max)
    }

    /// Generate a random float in range [min, max)
    pub fn float(min: f64, max: f64) -> f64 {
        let mut rng = rand::thread_rng();
        rng.gen_range(min..max)
    }

    /// Generate a random float with specified decimal places
    pub fn float_with_precision(min: f64, max: f64, decimals: u32) -> f64 {
        let mut rng = rand::thread_rng();
        let value = rng.gen_range(min..max);
        let multiplier = 10_f64.powi(decimals as i32);
        (value * multiplier).round() / multiplier
    }

    /// Generate a random unsigned integer in range [min, max]
    pub fn unsigned_integer(min: u64, max: u64) -> u64 {
        let mut rng = rand::thread_rng();
        rng.gen_range(min..=max)
    }
}

pub struct BooleanGenerator;

impl BooleanGenerator {
    /// Generate a random boolean with 50/50 probability
    pub fn boolean() -> bool {
        let mut rng = rand::thread_rng();
        rng.gen_bool(0.5)
    }

    /// Generate a random boolean with custom probability
    ///
    /// # Arguments
    /// * `probability` - Probability of returning true (0.0 to 1.0)
    pub fn boolean_with_probability(probability: f64) -> bool {
        let mut rng = rand::thread_rng();
        rng.gen_bool(probability)
    }
}

pub struct UuidGenerator;

impl UuidGenerator {
    /// Generate a random UUID v4
    pub fn uuid() -> String {
        Uuid::new_v4().to_string()
    }

    /// Generate a random UUID v4 in uppercase
    pub fn uuid_uppercase() -> String {
        Uuid::new_v4().to_string().to_uppercase()
    }

    /// Generate a random UUID v4 without hyphens
    pub fn uuid_simple() -> String {
        Uuid::new_v4().simple().to_string()
    }
}

pub struct StringGenerator;

impl StringGenerator {
    /// Generate a random string with specified length
    pub fn random_string(length: usize) -> String {
        use rand::distributions::{Alphanumeric, DistString};
        Alphanumeric.sample_string(&mut rand::thread_rng(), length)
    }

    /// Generate a random string with specified length and character set
    ///
    /// # Arguments
    /// * `length` - Length of the string to generate
    /// * `charset` - String containing allowed characters
    pub fn random_string_with_charset(length: usize, charset: &str) -> String {
        let mut rng = rand::thread_rng();
        let chars: Vec<char> = charset.chars().collect();

        (0..length)
            .map(|_| {
                let idx = rng.gen_range(0..chars.len());
                chars[idx]
            })
            .collect()
    }

    /// Generate a string based on a pattern
    ///
    /// Pattern syntax:
    /// - '#' = random digit (0-9)
    /// - 'A' = random uppercase letter
    /// - 'a' = random lowercase letter
    /// - '?' = random alphanumeric character
    /// - '\\' = escape next character (literal)
    /// - Any other character = literal
    ///
    /// # Examples
    /// - "###-###" => "123-456"
    /// - "AAA-###" => "XYZ-789"
    /// - "User-???" => "User-a3X"
    pub fn pattern(pattern: &str) -> String {
        let mut rng = rand::thread_rng();
        let mut result = String::new();
        let mut chars = pattern.chars().peekable();

        while let Some(ch) = chars.next() {
            match ch {
                '\\' => {
                    if let Some(&next) = chars.peek() {
                        result.push(next);
                        chars.next();
                    }
                }
                '#' => {
                    result.push_str(&rng.gen_range(0..10).to_string());
                }
                'A' => {
                    let letter = rng.gen_range(b'A'..=b'Z') as char;
                    result.push(letter);
                }
                'a' => {
                    let letter = rng.gen_range(b'a'..=b'z') as char;
                    result.push(letter);
                }
                '?' => {
                    let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
                    let idx = rng.gen_range(0..chars.len());
                    result.push(chars.chars().nth(idx).unwrap());
                }
                _ => {
                    result.push(ch);
                }
            }
        }

        result
    }

    /// Generate a random string matching a regex pattern (simplified)
    /// This is a basic implementation for simple patterns
    pub fn regex_pattern(pattern: &str, length: usize) -> Result<String, String> {
        match pattern {
            "[0-9]+" => Ok((0..length).map(|_| {
                let mut rng = rand::thread_rng();
                char::from_digit(rng.gen_range(0..10), 10).unwrap()
            }).collect()),
            "[a-z]+" => Ok((0..length).map(|_| {
                let mut rng = rand::thread_rng();
                rng.gen_range(b'a'..=b'z') as char
            }).collect()),
            "[A-Z]+" => Ok((0..length).map(|_| {
                let mut rng = rand::thread_rng();
                rng.gen_range(b'A'..=b'Z') as char
            }).collect()),
            "[a-zA-Z]+" => Ok((0..length).map(|_| {
                let mut rng = rand::thread_rng();
                if rng.gen_bool(0.5) {
                    rng.gen_range(b'a'..=b'z') as char
                } else {
                    rng.gen_range(b'A'..=b'Z') as char
                }
            }).collect()),
            _ => Err("Unsupported regex pattern. Use pattern() method for complex patterns.".to_string())
        }
    }

    /// Generate a random hexadecimal string
    pub fn hex(length: usize) -> String {
        let mut rng = rand::thread_rng();
        (0..length)
            .map(|_| format!("{:x}", rng.gen_range(0..16)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name_generation() {
        let first = NameGenerator::first_name();
        let last = NameGenerator::last_name();
        let full = NameGenerator::full_name();

        assert!(!first.is_empty());
        assert!(!last.is_empty());
        assert!(!full.is_empty());
    }

    #[test]
    fn test_date_generation() {
        let date = DateGenerator::date_range("2020-01-01", "2025-12-31").unwrap();
        assert!(date.len() == 10);

        let past = DateGenerator::past_days(30);
        assert!(!past.is_empty());

        let future = DateGenerator::future_days(30);
        assert!(!future.is_empty());
    }

    #[test]
    fn test_address_generation() {
        let street = AddressGenerator::street();
        let city = AddressGenerator::city();
        let state = AddressGenerator::state_abbr();
        let zip = AddressGenerator::zip_code();
        let country = AddressGenerator::country();

        assert!(!street.is_empty());
        assert!(!city.is_empty());
        assert!(!state.is_empty());
        assert!(!zip.is_empty());
        assert!(!country.is_empty());
    }

    #[test]
    fn test_email_generation() {
        let email = EmailGenerator::email();
        assert!(email.contains('@'));

        let custom = EmailGenerator::email_with_domain("example.com");
        assert!(custom.ends_with("@example.com"));
    }

    #[test]
    fn test_phone_generation() {
        let phone = PhoneGenerator::phone();
        assert!(!phone.is_empty());

        let formatted = PhoneGenerator::phone_with_format("(###) ###-####");
        assert_eq!(formatted.len(), 14);
    }

    #[test]
    fn test_numeric_generation() {
        let int = NumericGenerator::integer(1, 100);
        assert!(int >= 1 && int <= 100);

        let float = NumericGenerator::float(0.0, 1.0);
        assert!(float >= 0.0 && float < 1.0);

        let precise = NumericGenerator::float_with_precision(0.0, 10.0, 2);
        let decimal_places = precise.to_string().split('.').nth(1).map(|s| s.len()).unwrap_or(0);
        assert!(decimal_places <= 2);
    }

    #[test]
    fn test_boolean_generation() {
        let bool_val = BooleanGenerator::boolean();
        assert!(bool_val == true || bool_val == false);

        let always_true = BooleanGenerator::boolean_with_probability(1.0);
        assert!(always_true);

        let always_false = BooleanGenerator::boolean_with_probability(0.0);
        assert!(!always_false);
    }

    #[test]
    fn test_uuid_generation() {
        let uuid = UuidGenerator::uuid();
        assert_eq!(uuid.len(), 36);
        assert!(uuid.contains('-'));

        let simple = UuidGenerator::uuid_simple();
        assert_eq!(simple.len(), 32);
        assert!(!simple.contains('-'));
    }

    #[test]
    fn test_string_generation() {
        let random = StringGenerator::random_string(10);
        assert_eq!(random.len(), 10);

        let pattern = StringGenerator::pattern("###-AAA-aaa");
        assert_eq!(pattern.len(), 11);
        assert_eq!(pattern.chars().nth(3).unwrap(), '-');

        let hex = StringGenerator::hex(8);
        assert_eq!(hex.len(), 8);
        assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
