use crate::generators::*;
use crate::inference::{GeneratorType, TypeInference};
use crate::schema::{Field, Schema, SchemaType};
use rand::Rng;
use serde_json::Value;
use std::collections::HashMap;

/// Maps schema fields to generated data values
pub struct FieldMapper {
    rng: rand::rngs::ThreadRng,
}

impl FieldMapper {
    pub fn new() -> Self {
        Self {
            rng: rand::thread_rng(),
        }
    }

    /// Generate a value for a field based on its schema definition
    pub fn generate_field_value(&mut self, field_name: &str, field: &Field) -> Value {
        let generator_type = TypeInference::infer_generator(field_name, field);

        match generator_type {
            GeneratorType::Enum => self.generate_enum(field),
            GeneratorType::String => self.generate_string(field),
            GeneratorType::Pattern => self.generate_pattern(field),
            GeneratorType::Integer => self.generate_integer(field),
            GeneratorType::Number => self.generate_number(field),
            GeneratorType::Boolean => self.generate_boolean(field),
            GeneratorType::Array => self.generate_array(field),
            GeneratorType::Object => self.generate_object(field),
            GeneratorType::Email => Value::String(EmailGenerator::email()),
            GeneratorType::Phone => self.generate_phone(field),
            GeneratorType::FirstName => Value::String(NameGenerator::first_name()),
            GeneratorType::LastName => Value::String(NameGenerator::last_name()),
            GeneratorType::FullName => Value::String(NameGenerator::full_name()),
            GeneratorType::Street => Value::String(AddressGenerator::street()),
            GeneratorType::City => Value::String(AddressGenerator::city()),
            GeneratorType::State => Value::String(AddressGenerator::state_abbr()),
            GeneratorType::ZipCode => Value::String(AddressGenerator::zip_code()),
            GeneratorType::Country => Value::String(AddressGenerator::country()),
            GeneratorType::FullAddress => AddressGenerator::full_address(),
            GeneratorType::Date => self.generate_date(field),
            GeneratorType::DateTime => self.generate_datetime(field),
            GeneratorType::Uuid => Value::String(UuidGenerator::uuid()),
            GeneratorType::Hex => self.generate_hex(field),
            GeneratorType::Null => Value::Null,
            GeneratorType::Uri => self.generate_uri(),
            GeneratorType::Hostname => self.generate_hostname(),
            GeneratorType::Ipv4 => self.generate_ipv4(),
            GeneratorType::Ipv6 => self.generate_ipv6(),
            GeneratorType::Regex => self.generate_regex(field),
            GeneratorType::Time => self.generate_time(),
        }
    }

    /// Generate a value from an enum
    fn generate_enum(&mut self, field: &Field) -> Value {
        if let Some(enum_values) = &field.enum_values {
            if !enum_values.is_empty() {
                let index = self.rng.gen_range(0..enum_values.len());
                return enum_values[index].clone();
            }
        }
        Value::Null
    }

    /// Generate a string with constraints
    fn generate_string(&mut self, field: &Field) -> Value {
        let min_len = field.min_length.unwrap_or(1);
        let max_len = field.max_length.unwrap_or(50);

        let length = if min_len == max_len {
            min_len
        } else {
            self.rng.gen_range(min_len..=max_len)
        };

        Value::String(StringGenerator::random_string(length))
    }

    /// Generate a string from a pattern
    fn generate_pattern(&mut self, field: &Field) -> Value {
        if let Some(pattern) = &field.pattern {
            // Check if it's a phone pattern
            if TypeInference::is_phone_pattern(pattern) {
                return Value::String(PhoneGenerator::phone_with_format(pattern));
            }

            // Try to generate from pattern (supports #, A, a, ? syntax)
            Value::String(StringGenerator::pattern(pattern))
        } else {
            self.generate_string(field)
        }
    }

    /// Generate a string matching a regex pattern
    fn generate_regex(&mut self, field: &Field) -> Value {
        if let Some(pattern) = &field.pattern {
            let length = field.max_length.unwrap_or(10);
            match StringGenerator::regex_pattern(pattern, length) {
                Ok(s) => Value::String(s),
                Err(_) => self.generate_string(field),
            }
        } else {
            self.generate_string(field)
        }
    }

    /// Generate an integer with constraints
    fn generate_integer(&mut self, field: &Field) -> Value {
        let min = field.minimum.map(|m| m as i64).unwrap_or(0);
        let max = field.maximum.map(|m| m as i64).unwrap_or(1000);

        let min = if let Some(exclusive_min) = field.exclusive_minimum {
            (exclusive_min as i64) + 1
        } else {
            min
        };

        let max = if let Some(exclusive_max) = field.exclusive_maximum {
            (exclusive_max as i64) - 1
        } else {
            max
        };

        let value = NumericGenerator::integer(min, max);

        // Handle multipleOf constraint
        if let Some(multiple_of) = field.multiple_of {
            let multiple_of = multiple_of as i64;
            if multiple_of > 0 {
                let adjusted = (value / multiple_of) * multiple_of;
                return Value::Number(adjusted.into());
            }
        }

        Value::Number(value.into())
    }

    /// Generate a number (float) with constraints
    fn generate_number(&mut self, field: &Field) -> Value {
        let min = field.minimum.unwrap_or(0.0);
        let max = field.maximum.unwrap_or(1000.0);

        let min = if let Some(exclusive_min) = field.exclusive_minimum {
            exclusive_min + f64::EPSILON
        } else {
            min
        };

        let max = if let Some(exclusive_max) = field.exclusive_maximum {
            exclusive_max - f64::EPSILON
        } else {
            max
        };

        let mut value = NumericGenerator::float(min, max);

        // Handle multipleOf constraint
        if let Some(multiple_of) = field.multiple_of {
            if multiple_of > 0.0 {
                value = (value / multiple_of).round() * multiple_of;
            }
        }

        Value::Number(
            serde_json::Number::from_f64(value)
                .unwrap_or_else(|| serde_json::Number::from(0)),
        )
    }

    /// Generate a boolean
    fn generate_boolean(&mut self, _field: &Field) -> Value {
        Value::Bool(BooleanGenerator::boolean())
    }

    /// Generate an array with constraints
    fn generate_array(&mut self, field: &Field) -> Value {
        let min_items = field.min_items.unwrap_or(0);
        let max_items = field.max_items.unwrap_or(5);

        let count = if min_items == max_items {
            min_items
        } else {
            self.rng.gen_range(min_items..=max_items)
        };

        let mut items = Vec::new();

        if let Some(item_schema) = &field.items {
            for _ in 0..count {
                let item_value = self.generate_field_value("item", item_schema);
                items.push(item_value);
            }

            // Handle uniqueItems constraint
            if field.unique_items == Some(true) {
                items.sort_by(|a, b| {
                    format!("{:?}", a).cmp(&format!("{:?}", b))
                });
                items.dedup_by(|a, b| {
                    format!("{:?}", a) == format!("{:?}", b)
                });
            }
        }

        Value::Array(items)
    }

    /// Generate an object with constraints
    fn generate_object(&mut self, field: &Field) -> Value {
        let mut obj = serde_json::Map::new();

        if let Some(properties) = &field.properties {
            let required_fields = field.required.as_ref().map(|r| r.as_slice()).unwrap_or(&[]);

            for (prop_name, prop_field) in properties {
                // Generate required fields always, optional fields sometimes
                let should_generate = required_fields.contains(prop_name)
                    || self.rng.gen_bool(0.7); // 70% chance for optional fields

                if should_generate {
                    let value = self.generate_field_value(prop_name, prop_field);
                    obj.insert(prop_name.clone(), value);
                }
            }
        }

        Value::Object(obj)
    }

    /// Generate a phone number with format support
    fn generate_phone(&mut self, field: &Field) -> Value {
        if let Some(pattern) = &field.pattern {
            Value::String(PhoneGenerator::phone_with_format(pattern))
        } else {
            Value::String(PhoneGenerator::phone())
        }
    }

    /// Generate a date
    fn generate_date(&mut self, field: &Field) -> Value {
        // Check for specific date range in constraints
        if let (Some(min), Some(max)) = (&field.minimum, &field.maximum) {
            // Interpret as Unix timestamps
            let start_ts = *min as i64;
            let end_ts = *max as i64;

            if let Ok(datetime) = DateGenerator::datetime_range(start_ts, end_ts) {
                // Extract just the date part
                return Value::String(datetime.split('T').next().unwrap_or(&datetime).to_string());
            }
        }

        // Default: generate a date within the past year
        Value::String(DateGenerator::past_days(365))
    }

    /// Generate a datetime
    fn generate_datetime(&mut self, field: &Field) -> Value {
        // Check for specific datetime range in constraints
        if let (Some(min), Some(max)) = (&field.minimum, &field.maximum) {
            let start_ts = *min as i64;
            let end_ts = *max as i64;

            if let Ok(datetime) = DateGenerator::datetime_range(start_ts, end_ts) {
                return Value::String(datetime);
            }
        }

        // Default: generate current datetime
        Value::String(DateGenerator::now())
    }

    /// Generate a time string
    fn generate_time(&mut self) -> Value {
        let hour = self.rng.gen_range(0..24);
        let minute = self.rng.gen_range(0..60);
        let second = self.rng.gen_range(0..60);
        Value::String(format!("{:02}:{:02}:{:02}", hour, minute, second))
    }

    /// Generate a hexadecimal string
    fn generate_hex(&mut self, field: &Field) -> Value {
        let length = field.max_length.unwrap_or(16);
        Value::String(StringGenerator::hex(length))
    }

    /// Generate a URI
    fn generate_uri(&mut self) -> Value {
        let protocols = ["http", "https", "ftp"];
        let protocol = protocols[self.rng.gen_range(0..protocols.len())];
        let domain = format!("example{}.com", self.rng.gen_range(1..100));
        Value::String(format!("{}://{}/path", protocol, domain))
    }

    /// Generate a hostname
    fn generate_hostname(&mut self) -> Value {
        let subdomain = StringGenerator::random_string(8).to_lowercase();
        let domain = format!("example{}.com", self.rng.gen_range(1..100));
        Value::String(format!("{}.{}", subdomain, domain))
    }

    /// Generate an IPv4 address
    fn generate_ipv4(&mut self) -> Value {
        let octets: Vec<u8> = (0..4).map(|_| self.rng.gen_range(0..256) as u8).collect();
        Value::String(format!(
            "{}.{}.{}.{}",
            octets[0], octets[1], octets[2], octets[3]
        ))
    }

    /// Generate an IPv6 address
    fn generate_ipv6(&mut self) -> Value {
        let segments: Vec<String> = (0..8)
            .map(|_| format!("{:04x}", self.rng.gen_range(0..65536)))
            .collect();
        Value::String(segments.join(":"))
    }

    /// Generate data from a full schema
    pub fn generate_from_schema(&mut self, schema: &Schema) -> Value {
        match schema.schema_type.as_ref() {
            Some(SchemaType::Object) | None => {
                let mut obj = serde_json::Map::new();

                if let Some(properties) = &schema.properties {
                    let required_fields = schema.required.as_ref().map(|r| r.as_slice()).unwrap_or(&[]);

                    for (field_name, field) in properties {
                        let should_generate = required_fields.contains(field_name)
                            || self.rng.gen_bool(0.7);

                        if should_generate {
                            let value = self.generate_field_value(field_name, field);
                            obj.insert(field_name.clone(), value);
                        }
                    }
                }

                Value::Object(obj)
            }
            Some(SchemaType::Array) => {
                if let Some(items) = &schema.items {
                    let count = self.rng.gen_range(1..=5);
                    let items: Vec<Value> = (0..count)
                        .map(|_| self.generate_field_value("item", items))
                        .collect();
                    Value::Array(items)
                } else {
                    Value::Array(vec![])
                }
            }
            Some(schema_type) => {
                // For primitive types at the root level, create a dummy field
                let field = Field {
                    field_type: Some(schema_type.clone()),
                    description: None,
                    min_length: None,
                    max_length: None,
                    pattern: None,
                    format: None,
                    minimum: None,
                    maximum: None,
                    exclusive_minimum: None,
                    exclusive_maximum: None,
                    multiple_of: None,
                    items: None,
                    min_items: None,
                    max_items: None,
                    unique_items: None,
                    properties: None,
                    required: None,
                    min_properties: None,
                    max_properties: None,
                    enum_values: None,
                    default: None,
                };
                self.generate_field_value("value", &field)
            }
        }
    }
}

impl Default for FieldMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_string_field() -> Field {
        Field {
            field_type: Some(SchemaType::String),
            description: None,
            min_length: None,
            max_length: None,
            pattern: None,
            format: None,
            minimum: None,
            maximum: None,
            exclusive_minimum: None,
            exclusive_maximum: None,
            multiple_of: None,
            items: None,
            min_items: None,
            max_items: None,
            unique_items: None,
            properties: None,
            required: None,
            min_properties: None,
            max_properties: None,
            enum_values: None,
            default: None,
        }
    }

    #[test]
    fn test_generate_email() {
        let mut mapper = FieldMapper::new();
        let field = create_string_field();

        let value = mapper.generate_field_value("email", &field);
        if let Value::String(s) = value {
            assert!(s.contains('@'));
        } else {
            panic!("Expected string value");
        }
    }

    #[test]
    fn test_generate_uuid() {
        let mut mapper = FieldMapper::new();
        let mut field = create_string_field();
        field.format = Some("uuid".to_string());

        let value = mapper.generate_field_value("id", &field);
        if let Value::String(s) = value {
            assert_eq!(s.len(), 36); // UUID with hyphens
            assert!(s.contains('-'));
        } else {
            panic!("Expected string value");
        }
    }

    #[test]
    fn test_generate_enum() {
        let mut mapper = FieldMapper::new();
        let mut field = create_string_field();
        field.enum_values = Some(vec![
            Value::String("red".to_string()),
            Value::String("green".to_string()),
            Value::String("blue".to_string()),
        ]);

        let value = mapper.generate_field_value("color", &field);
        assert!(
            value == Value::String("red".to_string())
                || value == Value::String("green".to_string())
                || value == Value::String("blue".to_string())
        );
    }

    #[test]
    fn test_generate_integer_with_constraints() {
        let mut mapper = FieldMapper::new();
        let mut field = Field {
            field_type: Some(SchemaType::Integer),
            minimum: Some(10.0),
            maximum: Some(20.0),
            ..create_string_field()
        };

        for _ in 0..10 {
            let value = mapper.generate_field_value("age", &field);
            if let Value::Number(n) = value {
                let val = n.as_i64().unwrap();
                assert!(val >= 10 && val <= 20);
            } else {
                panic!("Expected number value");
            }
        }
    }

    #[test]
    fn test_generate_string_with_length_constraints() {
        let mut mapper = FieldMapper::new();
        let mut field = create_string_field();
        field.min_length = Some(5);
        field.max_length = Some(10);

        for _ in 0..10 {
            // Use a non-semantic field name to ensure we get a plain string generator
            let value = mapper.generate_field_value("description", &field);
            if let Value::String(s) = value {
                assert!(s.len() >= 5 && s.len() <= 10, "String length {} not in range 5-10", s.len());
            } else {
                panic!("Expected string value");
            }
        }
    }

    #[test]
    fn test_generate_array() {
        let mut mapper = FieldMapper::new();
        let item_field = Box::new(create_string_field());

        let mut field = Field {
            field_type: Some(SchemaType::Array),
            items: Some(item_field),
            min_items: Some(2),
            max_items: Some(5),
            ..create_string_field()
        };

        let value = mapper.generate_field_value("tags", &field);
        if let Value::Array(arr) = value {
            assert!(arr.len() >= 2 && arr.len() <= 5);
        } else {
            panic!("Expected array value");
        }
    }

    #[test]
    fn test_semantic_field_name_recognition() {
        let mut mapper = FieldMapper::new();
        let field = create_string_field();

        // Test phone
        let phone_value = mapper.generate_field_value("phone_number", &field);
        assert!(matches!(phone_value, Value::String(_)));

        // Test city
        let city_value = mapper.generate_field_value("city", &field);
        assert!(matches!(city_value, Value::String(_)));
    }
}
