# Data Type Generators

This module provides comprehensive data generation capabilities for various data types. All generators use the `fake` crate for realistic data and support optional parameters for customization.

## Module Location

`src/generators.rs`

## Available Generators

### 1. NameGenerator

Generate realistic names using faker data.

```rust
use crate::generators::NameGenerator;

// Generate a random first name
let first = NameGenerator::first_name();
// Example: "John"

// Generate a random last name
let last = NameGenerator::last_name();
// Example: "Smith"

// Generate a random full name
let full = NameGenerator::full_name();
// Example: "Jane Doe"
```

### 2. DateGenerator

Generate dates and datetimes with configurable ranges.

```rust
use crate::generators::DateGenerator;

// Generate a random date between two dates
let date = DateGenerator::date_range("2020-01-01", "2025-12-31").unwrap();
// Example: "2023-07-15"

// Generate a date within the past N days
let past = DateGenerator::past_days(30);
// Example: "2026-01-10" (30 days before now)

// Generate a date within the next N days
let future = DateGenerator::future_days(90);
// Example: "2026-04-15" (within 90 days from now)

// Generate a random datetime between two Unix timestamps
let datetime = DateGenerator::datetime_range(1609459200, 1735689599).unwrap();
// Example: "2023-06-15T14:30:00+00:00" (ISO 8601 format)

// Get current datetime
let now = DateGenerator::now();
// Example: "2026-01-28T12:00:00+00:00"
```

### 3. AddressGenerator

Generate realistic address components and complete addresses.

```rust
use crate::generators::AddressGenerator;

// Generate individual components
let street = AddressGenerator::street();
// Example: "Main Street"

let city = AddressGenerator::city();
// Example: "Springfield"

let state = AddressGenerator::state_abbr();
// Example: "CA"

let state_name = AddressGenerator::state_name();
// Example: "California"

let zip = AddressGenerator::zip_code();
// Example: "90210"

let country = AddressGenerator::country();
// Example: "United States"

// Generate a complete address as JSON
let address = AddressGenerator::full_address();
// Returns:
// {
//   "street": "Main Street",
//   "city": "Springfield",
//   "state": "CA",
//   "zip": "90210",
//   "country": "United States"
// }
```

### 4. EmailGenerator

Generate realistic email addresses.

```rust
use crate::generators::EmailGenerator;

// Generate a safe email address
let email = EmailGenerator::email();
// Example: "john.doe@example.com"

// Generate an email with a specific domain
let custom_email = EmailGenerator::email_with_domain("mycompany.com");
// Example: "jsmith123@mycompany.com"
```

### 5. PhoneGenerator

Generate phone numbers in various formats.

```rust
use crate::generators::PhoneGenerator;

// Generate a random phone number
let phone = PhoneGenerator::phone();
// Example: "+1-555-123-4567"

// Generate a phone number with a specific format
// Use '#' for digits
let formatted = PhoneGenerator::phone_with_format("(###) ###-####");
// Example: "(555) 123-4567"

let international = PhoneGenerator::phone_with_format("+1-###-###-####");
// Example: "+1-555-123-4567"
```

### 6. NumericGenerator

Generate integers and floats with configurable ranges.

```rust
use crate::generators::NumericGenerator;

// Generate a random integer in range [min, max]
let age = NumericGenerator::integer(18, 65);
// Example: 42

// Generate a random float in range [min, max)
let price = NumericGenerator::float(0.0, 1000.0);
// Example: 549.2847

// Generate a float with specific decimal precision
let precise_price = NumericGenerator::float_with_precision(0.0, 1000.0, 2);
// Example: 549.28

// Generate an unsigned integer
let id = NumericGenerator::unsigned_integer(1, 1000000);
// Example: 742891
```

### 7. BooleanGenerator

Generate boolean values with configurable probabilities.

```rust
use crate::generators::BooleanGenerator;

// Generate a random boolean (50/50 chance)
let active = BooleanGenerator::boolean();
// Example: true

// Generate a boolean with custom probability
let likely_true = BooleanGenerator::boolean_with_probability(0.8);
// Example: true (80% chance)

let likely_false = BooleanGenerator::boolean_with_probability(0.2);
// Example: false (80% chance)
```

### 8. UuidGenerator

Generate UUID v4 identifiers.

```rust
use crate::generators::UuidGenerator;

// Generate a standard UUID
let id = UuidGenerator::uuid();
// Example: "550e8400-e29b-41d4-a716-446655440000"

// Generate an uppercase UUID
let upper_id = UuidGenerator::uuid_uppercase();
// Example: "550E8400-E29B-41D4-A716-446655440000"

// Generate a simple UUID (no hyphens)
let simple_id = UuidGenerator::uuid_simple();
// Example: "550e8400e29b41d4a716446655440000"
```

### 9. StringGenerator

Generate custom strings with patterns and character sets.

```rust
use crate::generators::StringGenerator;

// Generate a random alphanumeric string
let token = StringGenerator::random_string(16);
// Example: "a8Hj3kL9mN2pQ7wX"

// Generate a string with a specific character set
let pin = StringGenerator::random_string_with_charset(4, "0123456789");
// Example: "7392"

// Generate a string from a pattern
// '#' = digit, 'A' = uppercase, 'a' = lowercase, '?' = alphanumeric
// '\\' = escape next character
let license = StringGenerator::pattern("AAA-###");
// Example: "XYZ-789"

let code = StringGenerator::pattern("???-###-???");
// Example: "a3X-456-9Bc"

let escaped = StringGenerator::pattern("User\\##");
// Example: "User#7" (the first '#' is literal)

// Generate a string matching a simple regex pattern
let digits = StringGenerator::regex_pattern("[0-9]+", 6).unwrap();
// Example: "742891"

let lower = StringGenerator::regex_pattern("[a-z]+", 8).unwrap();
// Example: "abcdefgh"

let upper = StringGenerator::regex_pattern("[A-Z]+", 5).unwrap();
// Example: "XYZAB"

let letters = StringGenerator::regex_pattern("[a-zA-Z]+", 10).unwrap();
// Example: "XyZaBcDeF"

// Generate a hexadecimal string
let hex = StringGenerator::hex(16);
// Example: "a3f8c9d2e1b4f7c0"
```

## Pattern Syntax Reference

The `StringGenerator::pattern()` method supports the following pattern characters:

| Character | Description | Example Input | Example Output |
|-----------|-------------|---------------|----------------|
| `#` | Random digit (0-9) | `"###"` | `"742"` |
| `A` | Random uppercase letter | `"AAA"` | `"XYZ"` |
| `a` | Random lowercase letter | `"aaa"` | `"abc"` |
| `?` | Random alphanumeric | `"???"` | `"a3X"` |
| `\` | Escape next character | `"\\#\\A"` | `"#A"` |
| Any other | Literal character | `"-"`, `"_"` | `"-"`, `"_"` |

### Pattern Examples

```rust
// Product codes
StringGenerator::pattern("PRD-#####");      // "PRD-74829"

// License plates
StringGenerator::pattern("AAA-####");       // "XYZ-1234"

// Serial numbers
StringGenerator::pattern("SN-???-???-###"); // "SN-a3X-9Bc-742"

// Escaped literals
StringGenerator::pattern("Code\\#####");    // "Code#7489"
```

## Testing

All generators include comprehensive unit tests. Run tests with:

```bash
cargo test
```

## Dependencies

The generators module requires the following dependencies (already included in `Cargo.toml`):

- `fake` - Realistic fake data generation
- `chrono` - Date and time handling
- `uuid` - UUID generation
- `rand` - Random number generation
- `regex` - Regular expression support

## Usage in Your Application

To use these generators in your code, simply import the generator you need:

```rust
use crate::generators::{
    NameGenerator,
    DateGenerator,
    AddressGenerator,
    EmailGenerator,
    PhoneGenerator,
    NumericGenerator,
    BooleanGenerator,
    UuidGenerator,
    StringGenerator,
};

fn generate_user_data() -> serde_json::Value {
    serde_json::json!({
        "id": UuidGenerator::uuid(),
        "name": NameGenerator::full_name(),
        "email": EmailGenerator::email(),
        "phone": PhoneGenerator::phone_with_format("(###) ###-####"),
        "age": NumericGenerator::integer(18, 80),
        "address": AddressGenerator::full_address(),
        "created_at": DateGenerator::now(),
        "active": BooleanGenerator::boolean_with_probability(0.9),
    })
}
```

## Error Handling

Some generator methods return `Result` types for operations that can fail:

```rust
// Date range validation
match DateGenerator::date_range("2025-01-01", "2024-01-01") {
    Ok(date) => println!("Generated date: {}", date),
    Err(e) => eprintln!("Error: {}", e),
}

// Datetime range validation
match DateGenerator::datetime_range(1609459200, 1577836800) {
    Ok(datetime) => println!("Generated datetime: {}", datetime),
    Err(e) => eprintln!("Error: {}", e),
}

// Regex pattern validation
match StringGenerator::regex_pattern("[0-9]+", 10) {
    Ok(string) => println!("Generated string: {}", string),
    Err(e) => eprintln!("Error: {}", e),
}
```
