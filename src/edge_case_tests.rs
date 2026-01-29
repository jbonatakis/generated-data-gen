#[cfg(test)]
mod edge_case_tests {
    use crate::generator::DataGenerator;
    use crate::schema::Schema;

    #[test]
    fn test_empty_schema() {
        let schema_json = r#"{"type": "object", "properties": {}}"#;
        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        assert!(record.is_object());
        let obj = record.as_object().unwrap();
        // Empty schema should produce empty or nearly empty object
        assert!(obj.len() <= 1);
    }

    #[test]
    fn test_schema_with_only_optional_fields() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "optional1": {"type": "string"},
                "optional2": {"type": "integer"},
                "optional3": {"type": "boolean"}
            },
            "required": []
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        // Generate multiple records to ensure variability
        for _ in 0..10 {
            let record = generator.generate();
            assert!(record.is_object());
            // At least some fields should be present due to 70% probability
        }
    }

    #[test]
    fn test_minimum_equals_maximum() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "fixed_int": {
                    "type": "integer",
                    "minimum": 42,
                    "maximum": 42
                },
                "fixed_str": {
                    "type": "string",
                    "minLength": 5,
                    "maxLength": 5
                }
            },
            "required": ["fixed_int", "fixed_str"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..5 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            let fixed_int = obj.get("fixed_int").unwrap().as_i64().unwrap();
            assert_eq!(fixed_int, 42, "Fixed integer should always be 42");

            let fixed_str = obj.get("fixed_str").unwrap().as_str().unwrap();
            assert_eq!(fixed_str.len(), 5, "Fixed string should always be length 5");
        }
    }

    #[test]
    fn test_exclusive_minimum_and_maximum() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "exclusive_number": {
                    "type": "number",
                    "exclusiveMinimum": 0.0,
                    "exclusiveMaximum": 10.0
                },
                "exclusive_int": {
                    "type": "integer",
                    "exclusiveMinimum": 0,
                    "exclusiveMaximum": 5
                }
            },
            "required": ["exclusive_number", "exclusive_int"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..20 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            let num = obj.get("exclusive_number").unwrap().as_f64().unwrap();
            assert!(num > 0.0 && num < 10.0, "Number {} not in exclusive range (0, 10)", num);

            let int = obj.get("exclusive_int").unwrap().as_i64().unwrap();
            assert!(int > 0 && int < 5, "Integer {} not in exclusive range (0, 5)", int);
        }
    }

    #[test]
    fn test_multiple_of_constraint() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "multiple_5": {
                    "type": "integer",
                    "minimum": 0,
                    "maximum": 100,
                    "multipleOf": 5
                },
                "multiple_0_25": {
                    "type": "number",
                    "minimum": 0,
                    "maximum": 10,
                    "multipleOf": 0.25
                }
            },
            "required": ["multiple_5", "multiple_0_25"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..20 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            let mult5 = obj.get("multiple_5").unwrap().as_i64().unwrap();
            assert_eq!(mult5 % 5, 0, "Value {} is not a multiple of 5", mult5);

            let mult025 = obj.get("multiple_0_25").unwrap().as_f64().unwrap();
            let remainder = (mult025 / 0.25).round();
            assert!((mult025 - remainder * 0.25).abs() < 0.001,
                "Value {} is not a multiple of 0.25", mult025);
        }
    }

    #[test]
    fn test_empty_array_allowed() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "empty_array": {
                    "type": "array",
                    "items": {"type": "string"},
                    "minItems": 0,
                    "maxItems": 0
                }
            },
            "required": ["empty_array"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();
        let arr = obj.get("empty_array").unwrap().as_array().unwrap();
        assert_eq!(arr.len(), 0, "Array should be empty");
    }

    #[test]
    fn test_unique_items_constraint() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "unique_numbers": {
                    "type": "array",
                    "items": {"type": "integer", "minimum": 1, "maximum": 100},
                    "minItems": 5,
                    "maxItems": 5,
                    "uniqueItems": true
                }
            },
            "required": ["unique_numbers"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..10 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();
            let arr = obj.get("unique_numbers").unwrap().as_array().unwrap();

            // Check for uniqueness
            let mut seen = std::collections::HashSet::new();
            for item in arr {
                let num = item.as_i64().unwrap();
                assert!(!seen.contains(&num), "Duplicate value {} found", num);
                seen.insert(num);
            }
        }
    }

    #[test]
    fn test_enum_with_different_types() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "status_enum": {
                    "type": "string",
                    "enum": ["active", "inactive", "pending"]
                },
                "number_enum": {
                    "type": "integer",
                    "enum": [1, 2, 3, 5, 8, 13]
                }
            },
            "required": ["status_enum", "number_enum"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        let mut seen_status = std::collections::HashSet::new();
        let mut seen_numbers = std::collections::HashSet::new();

        for _ in 0..20 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            let status = obj.get("status_enum").unwrap().as_str().unwrap();
            assert!(
                status == "active" || status == "inactive" || status == "pending",
                "Status should be one of the enum values"
            );
            seen_status.insert(status.to_string());

            let number = obj.get("number_enum").unwrap().as_i64().unwrap();
            assert!(
                vec![1, 2, 3, 5, 8, 13].contains(&number),
                "Number should be one of the enum values"
            );
            seen_numbers.insert(number);
        }

        // With enough iterations, we should see variety
        assert!(seen_status.len() >= 2, "Should see multiple status values");
        assert!(seen_numbers.len() >= 2, "Should see multiple number values");
    }

    #[test]
    fn test_deeply_nested_arrays() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "matrix": {
                    "type": "array",
                    "items": {
                        "type": "array",
                        "items": {
                            "type": "integer",
                            "minimum": 0,
                            "maximum": 10
                        },
                        "minItems": 2,
                        "maxItems": 3
                    },
                    "minItems": 2,
                    "maxItems": 3
                }
            },
            "required": ["matrix"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();
        let matrix = obj.get("matrix").unwrap().as_array().unwrap();

        assert!(matrix.len() >= 2 && matrix.len() <= 3);

        for row in matrix {
            let row_arr = row.as_array().unwrap();
            assert!(row_arr.len() >= 2 && row_arr.len() <= 3);

            for cell in row_arr {
                let val = cell.as_i64().unwrap();
                assert!(val >= 0 && val <= 10);
            }
        }
    }

    #[test]
    fn test_pattern_with_special_characters() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "phone": {
                    "type": "string",
                    "pattern": "(###) ###-####"
                },
                "product_code": {
                    "type": "string",
                    "pattern": "PROD-###-AAA"
                }
            },
            "required": ["phone", "product_code"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..10 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            let phone = obj.get("phone").unwrap().as_str().unwrap();
            assert_eq!(phone.len(), 14, "Phone should be 14 characters");
            assert!(phone.starts_with('('));
            assert!(phone.contains(") "));
            assert!(phone.contains('-'));

            let product_code = obj.get("product_code").unwrap().as_str().unwrap();
            assert!(product_code.starts_with("PROD-"));
            assert_eq!(product_code.len(), 12);
        }
    }

    #[test]
    fn test_all_format_hints() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "email": {"type": "string", "format": "email"},
                "uuid": {"type": "string", "format": "uuid"},
                "date": {"type": "string", "format": "date"},
                "datetime": {"type": "string", "format": "date-time"},
                "uri": {"type": "string", "format": "uri"},
                "ipv4": {"type": "string", "format": "ipv4"},
                "ipv6": {"type": "string", "format": "ipv6"}
            },
            "required": ["email", "uuid", "date", "datetime", "uri", "ipv4", "ipv6"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();

        // Validate email
        let email = obj.get("email").unwrap().as_str().unwrap();
        assert!(email.contains('@'));

        // Validate UUID
        let uuid = obj.get("uuid").unwrap().as_str().unwrap();
        assert_eq!(uuid.len(), 36);

        // Validate date
        let date = obj.get("date").unwrap().as_str().unwrap();
        assert!(date.contains('-'));

        // Validate datetime
        let datetime = obj.get("datetime").unwrap().as_str().unwrap();
        assert!(datetime.contains('T') || datetime.contains(' '));

        // Validate URI
        let uri = obj.get("uri").unwrap().as_str().unwrap();
        assert!(uri.starts_with("http://") || uri.starts_with("https://") || uri.starts_with("ftp://"));

        // Validate IPv4
        let ipv4 = obj.get("ipv4").unwrap().as_str().unwrap();
        assert_eq!(ipv4.split('.').count(), 4);

        // Validate IPv6
        let ipv6 = obj.get("ipv6").unwrap().as_str().unwrap();
        assert!(ipv6.contains(':'));
    }

    #[test]
    fn test_field_name_inference_priority() {
        // Field name should not override explicit format
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "email": {
                    "type": "string",
                    "format": "uuid"
                }
            },
            "required": ["email"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();
        let value = obj.get("email").unwrap().as_str().unwrap();

        // Should be UUID (format takes priority), not email
        assert_eq!(value.len(), 36, "Should generate UUID, not email");
    }

    #[test]
    fn test_null_type() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "nullable_field": {
                    "type": "null"
                }
            },
            "required": ["nullable_field"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();
        let value = obj.get("nullable_field").unwrap();
        assert!(value.is_null(), "Field should be null");
    }

    #[test]
    fn test_very_large_constraints() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "large_int": {
                    "type": "integer",
                    "minimum": 1000000,
                    "maximum": 9999999
                },
                "large_array": {
                    "type": "array",
                    "items": {"type": "integer"},
                    "minItems": 50,
                    "maxItems": 50
                }
            },
            "required": ["large_int", "large_array"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();

        let large_int = obj.get("large_int").unwrap().as_i64().unwrap();
        assert!(large_int >= 1000000 && large_int <= 9999999);

        let large_array = obj.get("large_array").unwrap().as_array().unwrap();
        assert_eq!(large_array.len(), 50);
    }

    #[test]
    fn test_single_enum_value() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "constant": {
                    "type": "string",
                    "enum": ["ONLY_VALUE"]
                }
            },
            "required": ["constant"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..5 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();
            let value = obj.get("constant").unwrap().as_str().unwrap();
            assert_eq!(value, "ONLY_VALUE");
        }
    }

    #[test]
    fn test_camelcase_field_name_inference() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "firstName": {"type": "string"},
                "lastName": {"type": "string"},
                "phoneNumber": {"type": "string"},
                "emailAddress": {"type": "string"},
                "isActive": {"type": "boolean"},
                "createdAt": {"type": "string"}
            },
            "required": ["firstName", "lastName", "phoneNumber", "emailAddress"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();

        // These should all be inferred correctly
        assert!(obj.contains_key("firstName"));
        assert!(obj.contains_key("lastName"));
        assert!(obj.contains_key("phoneNumber"));

        let email = obj.get("emailAddress").unwrap().as_str().unwrap();
        assert!(email.contains('@'));
    }
}
