use crate::schema::{Field, SchemaType};
use regex::Regex;

/// Infers the appropriate generator type based on field properties
pub struct TypeInference;

impl TypeInference {
    /// Infer the generator type for a field
    ///
    /// Priority order:
    /// 1. Enum values (use EnumGenerator)
    /// 2. Format hints (e.g., "email", "uuid", "date")
    /// 3. Pattern constraints
    /// 4. Field name semantics (e.g., "email", "phone", "address")
    /// 5. Default type-based generator
    pub fn infer_generator(field_name: &str, field: &Field) -> GeneratorType {
        // Priority 1: Enum values
        if field.enum_values.is_some() {
            return GeneratorType::Enum;
        }

        // Priority 2: Format hints
        if let Some(format) = &field.format {
            if let Some(gen_type) = Self::format_to_generator(format) {
                return gen_type;
            }
        }

        // Priority 3: Pattern constraints
        if field.pattern.is_some() {
            return GeneratorType::Pattern;
        }

        // Priority 4: Field name semantics
        if let Some(gen_type) = Self::infer_from_field_name(field_name) {
            return gen_type;
        }

        // Priority 5: Default type-based generator
        Self::type_to_generator(field.field_type.as_ref())
    }

    /// Map format specifications to generator types
    fn format_to_generator(format: &str) -> Option<GeneratorType> {
        match format.to_lowercase().as_str() {
            "email" | "idn-email" => Some(GeneratorType::Email),
            "uuid" => Some(GeneratorType::Uuid),
            "date" => Some(GeneratorType::Date),
            "date-time" | "datetime" => Some(GeneratorType::DateTime),
            "time" => Some(GeneratorType::Time),
            "uri" | "uri-reference" | "iri" | "iri-reference" | "url" => Some(GeneratorType::Uri),
            "hostname" | "idn-hostname" => Some(GeneratorType::Hostname),
            "ipv4" => Some(GeneratorType::Ipv4),
            "ipv6" => Some(GeneratorType::Ipv6),
            "phone" | "telephone" => Some(GeneratorType::Phone),
            _ => None,
        }
    }

    /// Infer generator from field name using semantic analysis
    fn infer_from_field_name(field_name: &str) -> Option<GeneratorType> {
        let lower_name = field_name.to_lowercase();

        // Split on non-alphanumeric characters and camelCase boundaries
        let mut name_parts = Vec::new();
        let mut current_part = String::new();

        for ch in lower_name.chars() {
            if ch.is_alphanumeric() {
                current_part.push(ch);
            } else if !current_part.is_empty() {
                name_parts.push(current_part.clone());
                current_part.clear();
            }
        }
        if !current_part.is_empty() {
            name_parts.push(current_part);
        }

        let name_parts: Vec<&str> = name_parts.iter().map(|s| s.as_str()).collect();

        // Check for semantic patterns - check compound patterns first for specificity
        let joined = name_parts.join("");

        // Check exact matches on joined name (handles camelCase/snake_case consistently)
        match joined.as_str() {
            // Email patterns
            s if s.contains("email") || s == "mail" => return Some(GeneratorType::Email),

            // Name patterns - check specific before generic, and check compound before single
            s if s.contains("first") && s.contains("name") => return Some(GeneratorType::FirstName),
            s if s.contains("last") && s.contains("name") => return Some(GeneratorType::LastName),
            s if s.contains("full") && s.contains("name") => return Some(GeneratorType::FullName),
            "firstname" | "fname" | "givenname" => return Some(GeneratorType::FirstName),
            "lastname" | "lname" | "surname" | "familyname" => return Some(GeneratorType::LastName),
            "fullname" => return Some(GeneratorType::FullName),
            "name" => return Some(GeneratorType::FullName),

            // Phone patterns
            s if s.contains("phone") || s.contains("telephone") || s.contains("mobile") || s == "cell" => {
                return Some(GeneratorType::Phone)
            }

            // Address patterns
            s if s.contains("street") || s.contains("address1") => return Some(GeneratorType::Street),
            s if s == "city" => return Some(GeneratorType::City),
            s if s.contains("state") || s.contains("province") => return Some(GeneratorType::State),
            s if s.contains("zip") || s.contains("postal") => return Some(GeneratorType::ZipCode),
            s if s.contains("country") => return Some(GeneratorType::Country),
            s if s.contains("address") => return Some(GeneratorType::FullAddress),

            // Date/time patterns - check datetime before date for specificity
            s if s.contains("createdat") || s.contains("updatedat") || s.contains("timestamp") || s.contains("datetime") => {
                return Some(GeneratorType::DateTime)
            }
            s if s.contains("date") || s.contains("dob") => return Some(GeneratorType::Date),

            // ID patterns
            s if s.contains("uuid") || s.contains("guid") => return Some(GeneratorType::Uuid),
            "id" => return Some(GeneratorType::Integer),

            // Boolean patterns
            s if s.contains("active") || s.contains("enabled") || s.contains("disabled")
                || s.contains("deleted") || s.contains("verified") || s.contains("confirmed") => {
                return Some(GeneratorType::Boolean)
            }

            _ => {}
        }

        None
    }

    /// Map JSON schema types to default generator types
    fn type_to_generator(schema_type: Option<&SchemaType>) -> GeneratorType {
        match schema_type {
            Some(SchemaType::String) => GeneratorType::String,
            Some(SchemaType::Number) => GeneratorType::Number,
            Some(SchemaType::Integer) => GeneratorType::Integer,
            Some(SchemaType::Boolean) => GeneratorType::Boolean,
            Some(SchemaType::Array) => GeneratorType::Array,
            Some(SchemaType::Object) => GeneratorType::Object,
            Some(SchemaType::Null) => GeneratorType::Null,
            None => GeneratorType::String, // Default fallback
        }
    }

    /// Check if a pattern looks like a phone number format
    pub fn is_phone_pattern(pattern: &str) -> bool {
        // Common phone patterns: (###) ###-####, ###-###-####, etc.
        let phone_chars: Vec<char> = pattern.chars()
            .filter(|c| c.is_alphanumeric())
            .collect();

        // If pattern contains mostly # or digits with separators, it's likely a phone pattern
        pattern.contains('#') || (pattern.contains('-') && phone_chars.len() >= 10)
    }

    /// Check if a pattern looks like a date format
    pub fn is_date_pattern(pattern: &str) -> bool {
        let date_indicators = ["yyyy", "yy", "mm", "dd", "y", "m", "d"];
        let lower = pattern.to_lowercase();
        date_indicators.iter().any(|indicator| lower.contains(indicator))
    }
}

/// Types of generators available
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratorType {
    // String generators
    String,
    Pattern,
    Regex,
    Hex,

    // Name generators
    FirstName,
    LastName,
    FullName,

    // Contact generators
    Email,
    Phone,

    // Address generators
    Street,
    City,
    State,
    ZipCode,
    Country,
    FullAddress,

    // Date/time generators
    Date,
    DateTime,
    Time,

    // Numeric generators
    Integer,
    Number,

    // Boolean generator
    Boolean,

    // Special generators
    Uuid,
    Enum,

    // Network generators
    Uri,
    Hostname,
    Ipv4,
    Ipv6,

    // Composite generators
    Array,
    Object,
    Null,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Field, SchemaType};
    use std::collections::HashMap;

    fn create_field(field_type: SchemaType) -> Field {
        Field {
            field_type: Some(field_type),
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
    fn test_format_hint_email() {
        let mut field = create_field(SchemaType::String);
        field.format = Some("email".to_string());

        let gen_type = TypeInference::infer_generator("user_email", &field);
        assert_eq!(gen_type, GeneratorType::Email);
    }

    #[test]
    fn test_format_hint_uuid() {
        let mut field = create_field(SchemaType::String);
        field.format = Some("uuid".to_string());

        let gen_type = TypeInference::infer_generator("user_id", &field);
        assert_eq!(gen_type, GeneratorType::Uuid);
    }

    #[test]
    fn test_format_hint_date() {
        let mut field = create_field(SchemaType::String);
        field.format = Some("date".to_string());

        let gen_type = TypeInference::infer_generator("birth_date", &field);
        assert_eq!(gen_type, GeneratorType::Date);
    }

    #[test]
    fn test_field_name_email() {
        let field = create_field(SchemaType::String);

        assert_eq!(
            TypeInference::infer_generator("email", &field),
            GeneratorType::Email
        );
        assert_eq!(
            TypeInference::infer_generator("user_email", &field),
            GeneratorType::Email
        );
        assert_eq!(
            TypeInference::infer_generator("contactEmail", &field),
            GeneratorType::Email
        );
    }

    #[test]
    fn test_field_name_phone() {
        let field = create_field(SchemaType::String);

        assert_eq!(
            TypeInference::infer_generator("phone", &field),
            GeneratorType::Phone
        );
        assert_eq!(
            TypeInference::infer_generator("phone_number", &field),
            GeneratorType::Phone
        );
        assert_eq!(
            TypeInference::infer_generator("mobile", &field),
            GeneratorType::Phone
        );
    }

    #[test]
    fn test_field_name_address() {
        let field = create_field(SchemaType::String);

        assert_eq!(
            TypeInference::infer_generator("street", &field),
            GeneratorType::Street
        );
        assert_eq!(
            TypeInference::infer_generator("city", &field),
            GeneratorType::City
        );
        assert_eq!(
            TypeInference::infer_generator("state", &field),
            GeneratorType::State
        );
        assert_eq!(
            TypeInference::infer_generator("zip_code", &field),
            GeneratorType::ZipCode
        );
    }

    #[test]
    fn test_field_name_names() {
        let field = create_field(SchemaType::String);

        assert_eq!(
            TypeInference::infer_generator("first_name", &field),
            GeneratorType::FirstName
        );
        assert_eq!(
            TypeInference::infer_generator("lastName", &field),
            GeneratorType::LastName
        );
        assert_eq!(
            TypeInference::infer_generator("full_name", &field),
            GeneratorType::FullName
        );
    }

    #[test]
    fn test_enum_values_priority() {
        let mut field = create_field(SchemaType::String);
        field.format = Some("email".to_string());
        field.enum_values = Some(vec![
            serde_json::Value::String("admin@example.com".to_string()),
            serde_json::Value::String("user@example.com".to_string()),
        ]);

        // Enum should take priority over format
        let gen_type = TypeInference::infer_generator("email", &field);
        assert_eq!(gen_type, GeneratorType::Enum);
    }

    #[test]
    fn test_pattern_priority() {
        let mut field = create_field(SchemaType::String);
        field.pattern = Some("^[A-Z]{3}-\\d{3}$".to_string());

        // Pattern should be used even if field name suggests something else
        let gen_type = TypeInference::infer_generator("email", &field);
        assert_eq!(gen_type, GeneratorType::Pattern);
    }

    #[test]
    fn test_default_type_generators() {
        assert_eq!(
            TypeInference::infer_generator("some_string", &create_field(SchemaType::String)),
            GeneratorType::String
        );
        assert_eq!(
            TypeInference::infer_generator("some_number", &create_field(SchemaType::Number)),
            GeneratorType::Number
        );
        assert_eq!(
            TypeInference::infer_generator("some_int", &create_field(SchemaType::Integer)),
            GeneratorType::Integer
        );
        assert_eq!(
            TypeInference::infer_generator("some_bool", &create_field(SchemaType::Boolean)),
            GeneratorType::Boolean
        );
    }

    #[test]
    fn test_boolean_field_names() {
        let field = create_field(SchemaType::Boolean);

        assert_eq!(
            TypeInference::infer_generator("is_active", &field),
            GeneratorType::Boolean
        );
        assert_eq!(
            TypeInference::infer_generator("enabled", &field),
            GeneratorType::Boolean
        );
        assert_eq!(
            TypeInference::infer_generator("verified", &field),
            GeneratorType::Boolean
        );
    }

    #[test]
    fn test_id_field_names() {
        let field = create_field(SchemaType::String);

        assert_eq!(
            TypeInference::infer_generator("id", &field),
            GeneratorType::Integer
        );
        assert_eq!(
            TypeInference::infer_generator("uuid", &field),
            GeneratorType::Uuid
        );
    }

    #[test]
    fn test_date_field_names() {
        let field = create_field(SchemaType::String);

        assert_eq!(
            TypeInference::infer_generator("created_at", &field),
            GeneratorType::DateTime
        );
        assert_eq!(
            TypeInference::infer_generator("birth_date", &field),
            GeneratorType::Date
        );
    }
}
