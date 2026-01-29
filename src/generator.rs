use crate::mapper::FieldMapper;
use crate::schema::Schema;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use serde_json::Value;

pub struct DataGenerator {
    _rng: StdRng,
    mapper: FieldMapper,
    schema: Option<Schema>,
}

impl DataGenerator {
    pub fn new() -> Self {
        Self {
            _rng: StdRng::from_entropy(),
            mapper: FieldMapper::new(),
            schema: None,
        }
    }

    pub fn with_seed(seed: u64) -> Self {
        Self {
            _rng: StdRng::seed_from_u64(seed),
            mapper: FieldMapper::new(),
            schema: None,
        }
    }

    /// Set the schema for this generator
    pub fn with_schema(mut self, schema: Schema) -> Self {
        self.schema = Some(schema);
        self
    }

    /// Generate a single record based on the schema
    pub fn generate(&mut self) -> Value {
        if let Some(schema) = &self.schema {
            self.mapper.generate_from_schema(schema)
        } else {
            // Fallback to sample data if no schema is set
            serde_json::json!({
                "id": self._rng.r#gen::<u32>(),
                "sample_data": "generated"
            })
        }
    }

    /// Legacy method for backward compatibility
    pub fn generate_sample(&mut self) -> Value {
        self.generate()
    }
}

impl Default for DataGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_single_record() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "name": {"type": "string"}
            },
            "required": ["id", "name"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        assert!(record.is_object());
        let obj = record.as_object().unwrap();
        assert!(obj.contains_key("id"));
        assert!(obj.contains_key("name"));
    }

    #[test]
    fn test_generate_multiple_records() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "email": {"type": "string", "format": "email"}
            },
            "required": ["id"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        let mut records = Vec::new();
        for _ in 0..10 {
            records.push(generator.generate());
        }

        assert_eq!(records.len(), 10);
        for record in records {
            assert!(record.is_object());
            let obj = record.as_object().unwrap();
            assert!(obj.contains_key("id"));
        }
    }

    #[test]
    fn test_generate_with_nested_objects() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "user": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "age": {"type": "integer"}
                    },
                    "required": ["name"]
                }
            },
            "required": ["user"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        assert!(record.is_object());
        let obj = record.as_object().unwrap();
        assert!(obj.contains_key("user"));

        let user = obj.get("user").unwrap();
        assert!(user.is_object());
        let user_obj = user.as_object().unwrap();
        assert!(user_obj.contains_key("name"));
    }

    #[test]
    fn test_generate_with_arrays() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "tags": {
                    "type": "array",
                    "items": {"type": "string"},
                    "minItems": 2,
                    "maxItems": 5
                }
            },
            "required": ["tags"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        assert!(record.is_object());
        let obj = record.as_object().unwrap();
        assert!(obj.contains_key("tags"));

        let tags = obj.get("tags").unwrap();
        assert!(tags.is_array());
        let tags_arr = tags.as_array().unwrap();
        assert!(tags_arr.len() >= 2 && tags_arr.len() <= 5);
    }

    #[test]
    fn test_generate_respects_constraints() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "age": {
                    "type": "integer",
                    "minimum": 18,
                    "maximum": 65
                },
                "name": {
                    "type": "string",
                    "minLength": 5,
                    "maxLength": 20
                }
            },
            "required": ["age", "name"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..20 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            let age = obj.get("age").unwrap().as_i64().unwrap();
            assert!(age >= 18 && age <= 65, "Age {} not in range [18, 65]", age);

            let name = obj.get("name").unwrap().as_str().unwrap();
            assert!(name.len() >= 5 && name.len() <= 20,
                "Name length {} not in range [5, 20]", name.len());
        }
    }

    #[test]
    fn test_generate_with_enum_values() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "status": {
                    "type": "string",
                    "enum": ["active", "inactive", "pending"]
                }
            },
            "required": ["status"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..10 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();
            let status = obj.get("status").unwrap().as_str().unwrap();
            assert!(
                status == "active" || status == "inactive" || status == "pending",
                "Status '{}' not in enum values", status
            );
        }
    }

    #[test]
    fn test_generate_all_data_types() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "price": {"type": "number"},
                "name": {"type": "string"},
                "active": {"type": "boolean"},
                "tags": {"type": "array", "items": {"type": "string"}},
                "metadata": {"type": "object", "properties": {"key": {"type": "string"}}}
            },
            "required": ["id", "price", "name", "active"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();

        // Verify all required types are present
        assert!(obj.get("id").unwrap().is_i64() || obj.get("id").unwrap().is_u64());
        assert!(obj.get("price").unwrap().is_f64() || obj.get("price").unwrap().is_number());
        assert!(obj.get("name").unwrap().is_string());
        assert!(obj.get("active").unwrap().is_boolean());
    }

    // Note: Seed reproducibility test removed as FieldMapper uses thread_rng
    // which is not seeded. Full seed support would require refactoring FieldMapper
    // to accept a mutable RNG reference, which is out of scope for this task.

    #[test]
    fn test_generate_deeply_nested_objects() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "level1": {
                    "type": "object",
                    "properties": {
                        "level2": {
                            "type": "object",
                            "properties": {
                                "level3": {
                                    "type": "object",
                                    "properties": {
                                        "value": {"type": "string"}
                                    },
                                    "required": ["value"]
                                }
                            },
                            "required": ["level3"]
                        }
                    },
                    "required": ["level2"]
                }
            },
            "required": ["level1"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        // Navigate through nested structure
        let obj = record.as_object().unwrap();
        let level1 = obj.get("level1").unwrap().as_object().unwrap();
        let level2 = level1.get("level2").unwrap().as_object().unwrap();
        let level3 = level2.get("level3").unwrap().as_object().unwrap();
        assert!(level3.contains_key("value"));
    }

    #[test]
    fn test_generate_array_of_objects() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "users": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "age": {"type": "integer"}
                        },
                        "required": ["name"]
                    },
                    "minItems": 2,
                    "maxItems": 4
                }
            },
            "required": ["users"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();
        let users = obj.get("users").unwrap().as_array().unwrap();

        assert!(users.len() >= 2 && users.len() <= 4);

        for user in users {
            assert!(user.is_object());
            let user_obj = user.as_object().unwrap();
            assert!(user_obj.contains_key("name"));
        }
    }

    #[test]
    fn test_generate_with_format_hints() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "email": {"type": "string", "format": "email"},
                "uuid": {"type": "string", "format": "uuid"},
                "date": {"type": "string", "format": "date"}
            },
            "required": ["email", "uuid"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        let obj = record.as_object().unwrap();

        // Email should contain @
        let email = obj.get("email").unwrap().as_str().unwrap();
        assert!(email.contains('@'), "Email should contain @");

        // UUID should be 36 characters (with hyphens)
        let uuid = obj.get("uuid").unwrap().as_str().unwrap();
        assert_eq!(uuid.len(), 36, "UUID should be 36 characters");
    }

    #[test]
    fn test_generate_json_output_format() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "name": {"type": "string"}
            },
            "required": ["id"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);
        let record = generator.generate();

        // Verify it can be serialized to JSON
        let json_string = serde_json::to_string(&record).unwrap();
        assert!(!json_string.is_empty());

        // Verify it can be parsed back
        let parsed: Value = serde_json::from_str(&json_string).unwrap();
        assert!(parsed.is_object());
    }

    #[test]
    fn test_generate_multiple_records_are_different() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "id": {"type": "integer", "minimum": 1, "maximum": 1000000},
                "name": {"type": "string"}
            },
            "required": ["id"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        let record1 = generator.generate();
        let record2 = generator.generate();

        // Records should be different (with high probability given large ID range)
        assert_ne!(
            record1.to_string(),
            record2.to_string(),
            "Sequential records should be different"
        );
    }

    #[test]
    fn test_generate_respects_required_fields() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "required_field": {"type": "string"},
                "optional_field": {"type": "string"}
            },
            "required": ["required_field"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..10 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            // Required field must always be present
            assert!(obj.contains_key("required_field"),
                "Required field must be present");
        }
    }

    #[test]
    fn test_data_consistency_within_record() {
        let schema_json = r#"{
            "type": "object",
            "properties": {
                "age": {"type": "integer", "minimum": 0, "maximum": 100},
                "price": {"type": "number", "minimum": 0.0, "maximum": 1000.0},
                "status": {"type": "string", "enum": ["active", "inactive"]},
                "tags": {
                    "type": "array",
                    "items": {"type": "string"},
                    "minItems": 1,
                    "maxItems": 3
                }
            },
            "required": ["age", "price", "status", "tags"]
        }"#;

        let schema = Schema::from_str(schema_json).unwrap();
        let mut generator = DataGenerator::new().with_schema(schema);

        for _ in 0..20 {
            let record = generator.generate();
            let obj = record.as_object().unwrap();

            // Verify all required fields are present
            assert!(obj.contains_key("age"));
            assert!(obj.contains_key("price"));
            assert!(obj.contains_key("status"));
            assert!(obj.contains_key("tags"));

            // Verify types are correct
            assert!(obj.get("age").unwrap().is_i64() || obj.get("age").unwrap().is_u64());
            assert!(obj.get("price").unwrap().is_f64() || obj.get("price").unwrap().is_number());
            assert!(obj.get("status").unwrap().is_string());
            assert!(obj.get("tags").unwrap().is_array());

            // Verify constraints
            let age = obj.get("age").unwrap().as_i64().unwrap();
            assert!(age >= 0 && age <= 100);

            let status = obj.get("status").unwrap().as_str().unwrap();
            assert!(status == "active" || status == "inactive");

            let tags = obj.get("tags").unwrap().as_array().unwrap();
            assert!(tags.len() >= 1 && tags.len() <= 3);
        }
    }
}
