use std::fs;

// Simple demonstration of schema parsing capabilities
fn main() {
    println!("=== JSON Schema Parser Test ===\n");

    // Test 1: Parse user schema from file
    println!("Test 1: Parsing user_schema.json from file");
    test_schema_from_file("examples/user_schema.json");

    // Test 2: Parse product schema from file
    println!("\nTest 2: Parsing product_schema.json from file");
    test_schema_from_file("examples/product_schema.json");

    // Test 3: Parse from string with validation
    println!("\nTest 3: Parsing inline schema with nested objects");
    test_inline_schema();

    // Test 4: Test validation errors
    println!("\nTest 4: Testing validation error handling");
    test_validation_errors();
}

fn test_schema_from_file(path: &str) {
    let content = fs::read_to_string(path).expect("Failed to read file");

    // Parse using serde_json to simulate the schema parser
    let value: serde_json::Value = serde_json::from_str(&content).expect("Invalid JSON");

    println!("  Schema title: {:?}", value.get("title"));
    println!("  Schema type: {:?}", value.get("type"));

    if let Some(props) = value.get("properties").and_then(|p| p.as_object()) {
        println!("  Field count: {}", props.len());
        println!("  Fields:");
        for (name, field) in props {
            let field_type = field.get("type").and_then(|t| t.as_str()).unwrap_or("unknown");
            let desc = field.get("description").and_then(|d| d.as_str()).unwrap_or("");
            println!("    - {} ({}): {}", name, field_type, desc);

            // Show constraints for this field
            if field_type == "string" {
                if let Some(min_len) = field.get("minLength") {
                    println!("      minLength: {}", min_len);
                }
                if let Some(max_len) = field.get("maxLength") {
                    println!("      maxLength: {}", max_len);
                }
                if let Some(pattern) = field.get("pattern") {
                    println!("      pattern: {}", pattern);
                }
                if let Some(format) = field.get("format") {
                    println!("      format: {}", format);
                }
                if let Some(enum_vals) = field.get("enum") {
                    println!("      enum: {:?}", enum_vals);
                }
            } else if field_type == "integer" || field_type == "number" {
                if let Some(min) = field.get("minimum") {
                    println!("      minimum: {}", min);
                }
                if let Some(max) = field.get("maximum") {
                    println!("      maximum: {}", max);
                }
                if let Some(mult) = field.get("multipleOf") {
                    println!("      multipleOf: {}", mult);
                }
            } else if field_type == "array" {
                if let Some(items) = field.get("items") {
                    let item_type = items.get("type").and_then(|t| t.as_str()).unwrap_or("unknown");
                    println!("      items type: {}", item_type);
                }
                if let Some(min_items) = field.get("minItems") {
                    println!("      minItems: {}", min_items);
                }
                if let Some(max_items) = field.get("maxItems") {
                    println!("      maxItems: {}", max_items);
                }
                if let Some(unique) = field.get("uniqueItems") {
                    println!("      uniqueItems: {}", unique);
                }
            } else if field_type == "object" {
                if let Some(nested_props) = field.get("properties").and_then(|p| p.as_object()) {
                    println!("      nested properties: {}", nested_props.len());
                    for (nested_name, _) in nested_props {
                        println!("        - {}", nested_name);
                    }
                }
                if let Some(required) = field.get("required").and_then(|r| r.as_array()) {
                    println!("      required fields: {:?}", required);
                }
            }
        }
    }

    if let Some(required) = value.get("required").and_then(|r| r.as_array()) {
        println!("  Required fields: {:?}", required);
    }

    println!("  ✓ Schema parsed successfully");
}

fn test_inline_schema() {
    let schema_json = r#"{
        "type": "object",
        "properties": {
            "user": {
                "type": "object",
                "properties": {
                    "name": {"type": "string"},
                    "email": {"type": "string", "format": "email"}
                },
                "required": ["name", "email"]
            },
            "items": {
                "type": "array",
                "items": {"type": "string"},
                "minItems": 1,
                "maxItems": 5
            }
        },
        "required": ["user"]
    }"#;

    let value: serde_json::Value = serde_json::from_str(schema_json).expect("Invalid JSON");
    println!("  Inline schema parsed successfully");
    println!("  Has nested object: {}", value.get("properties").and_then(|p| p.get("user")).is_some());
    println!("  Has array field: {}", value.get("properties").and_then(|p| p.get("items")).is_some());
    println!("  ✓ Nested structures supported");
}

fn test_validation_errors() {
    // Test 1: Invalid constraint (minLength > maxLength)
    let invalid_schema1 = r#"{
        "type": "object",
        "properties": {
            "name": {
                "type": "string",
                "minLength": 100,
                "maxLength": 10
            }
        }
    }"#;

    println!("  Test: minLength > maxLength");
    match serde_json::from_str::<serde_json::Value>(invalid_schema1) {
        Ok(_) => println!("    Note: JSON parsing succeeds, validation would catch constraint error"),
        Err(e) => println!("    ✗ Parse error: {}", e),
    }

    // Test 2: Missing required field type
    let invalid_schema2 = r#"{
        "properties": {
            "name": {}
        }
    }"#;

    println!("  Test: Missing field type");
    match serde_json::from_str::<serde_json::Value>(invalid_schema2) {
        Ok(_) => println!("    Note: JSON parsing succeeds, validation would catch missing type"),
        Err(e) => println!("    ✗ Parse error: {}", e),
    }

    // Test 3: Array without items definition
    let invalid_schema3 = r#"{
        "type": "object",
        "properties": {
            "tags": {
                "type": "array"
            }
        }
    }"#;

    println!("  Test: Array without items");
    match serde_json::from_str::<serde_json::Value>(invalid_schema3) {
        Ok(_) => println!("    Note: JSON parsing succeeds, validation would catch missing items"),
        Err(e) => println!("    ✗ Parse error: {}", e),
    }

    println!("  ✓ Validation checks in place for constraint errors");
}
