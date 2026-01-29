# JSON Schema Parser

This document describes the JSON Schema parsing functionality implemented in `src/schema.rs`.

## Features

The schema parser supports the following capabilities:

### 1. Reading Schemas

Schemas can be read from:
- **File**: `Schema::from_file("path/to/schema.json")`
- **Stdin**: `Schema::from_stdin()`
- **String**: `Schema::from_str(json_string)`

### 2. Supported Types

The parser recognizes these JSON Schema types:
- `string` - Text values
- `number` - Floating-point numbers
- `integer` - Whole numbers
- `boolean` - True/false values
- `object` - Nested objects
- `array` - Lists of items
- `null` - Null values

### 3. String Constraints

For `string` type fields:
- `minLength` - Minimum string length
- `maxLength` - Maximum string length
- `pattern` - Regular expression pattern
- `format` - String format (e.g., "email", "uuid", "date")
- `enum` - List of allowed string values

Example:
```json
{
  "name": {
    "type": "string",
    "minLength": 1,
    "maxLength": 100
  },
  "email": {
    "type": "string",
    "format": "email"
  },
  "state": {
    "type": "string",
    "pattern": "^[A-Z]{2}$"
  }
}
```

### 4. Number Constraints

For `number` and `integer` type fields:
- `minimum` - Minimum value (inclusive)
- `maximum` - Maximum value (inclusive)
- `exclusiveMinimum` - Minimum value (exclusive)
- `exclusiveMaximum` - Maximum value (exclusive)
- `multipleOf` - Value must be a multiple of this number
- `enum` - List of allowed numeric values

Example:
```json
{
  "age": {
    "type": "integer",
    "minimum": 0,
    "maximum": 150
  },
  "price": {
    "type": "number",
    "minimum": 0.01,
    "multipleOf": 0.01
  }
}
```

### 5. Array Constraints

For `array` type fields:
- `items` - Schema for array items (required)
- `minItems` - Minimum number of items
- `maxItems` - Maximum number of items
- `uniqueItems` - Whether items must be unique

Example:
```json
{
  "tags": {
    "type": "array",
    "items": {
      "type": "string"
    },
    "minItems": 1,
    "maxItems": 10,
    "uniqueItems": true
  }
}
```

### 6. Object Constraints

For `object` type fields:
- `properties` - Nested field definitions
- `required` - List of required field names
- `minProperties` - Minimum number of properties
- `maxProperties` - Maximum number of properties

Example:
```json
{
  "address": {
    "type": "object",
    "properties": {
      "street": {"type": "string"},
      "city": {"type": "string"},
      "state": {"type": "string"},
      "zip_code": {"type": "string"}
    },
    "required": ["street", "city", "state", "zip_code"]
  }
}
```

### 7. Nested Structures

The parser fully supports nested objects and arrays:

```json
{
  "type": "object",
  "properties": {
    "user": {
      "type": "object",
      "properties": {
        "name": {"type": "string"},
        "addresses": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "street": {"type": "string"},
              "city": {"type": "string"}
            }
          }
        }
      }
    }
  }
}
```

## Validation

The schema parser performs validation on:

1. **Required Fields**: Ensures required fields exist in properties
2. **Type Consistency**: Validates that types are properly specified
3. **Constraint Logic**: Checks that constraints make sense
   - `minLength` ≤ `maxLength`
   - `minimum` ≤ `maximum`
   - `minItems` ≤ `maxItems`
   - `minProperties` ≤ `maxProperties`
4. **Array Items**: Arrays must have an `items` schema defined
5. **Object Properties**: Objects should have `properties` defined

### Validation Examples

Valid schema:
```json
{
  "type": "object",
  "properties": {
    "name": {
      "type": "string",
      "minLength": 1,
      "maxLength": 100
    }
  },
  "required": ["name"]
}
```

Invalid schema (minLength > maxLength):
```json
{
  "type": "object",
  "properties": {
    "name": {
      "type": "string",
      "minLength": 100,
      "maxLength": 10
    }
  }
}
```

## API Methods

### Schema Methods

- `from_file(path: &str) -> io::Result<Self>` - Load and validate from file
- `from_stdin() -> io::Result<Self>` - Load and validate from stdin
- `from_str(json: &str) -> Result<Self, serde_json::Error>` - Parse from string
- `validate(&self) -> io::Result<()>` - Validate schema structure
- `get_field_names(&self) -> Vec<String>` - Get list of field names
- `get_required_fields(&self) -> Vec<String>` - Get list of required fields
- `get_field(&self, name: &str) -> Option<&Field>` - Get specific field

### Field Methods

- `get_string_constraints(&self) -> Option<StringConstraints>` - Extract string constraints
- `get_number_constraints(&self) -> Option<NumberConstraints>` - Extract number constraints
- `get_array_constraints(&self) -> Option<ArrayConstraints>` - Extract array constraints
- `get_object_constraints(&self) -> Option<ObjectConstraints>` - Extract object constraints

## Usage Examples

### From File
```rust
use sample_app::schema::Schema;

let schema = Schema::from_file("examples/user_schema.json")?;
println!("Fields: {:?}", schema.get_field_names());
```

### From Stdin
```bash
cat schema.json | cargo run -- -n 10
```

### Programmatic Access
```rust
let schema = Schema::from_file("schema.json")?;

// Get all field names
for field_name in schema.get_field_names() {
    if let Some(field) = schema.get_field(&field_name) {
        println!("Field: {}", field_name);

        // Extract constraints based on type
        if let Some(constraints) = field.get_string_constraints() {
            println!("  Min length: {:?}", constraints.min_length);
            println!("  Max length: {:?}", constraints.max_length);
            println!("  Format: {:?}", constraints.format);
        }
    }
}

// Check required fields
for req in schema.get_required_fields() {
    println!("Required: {}", req);
}
```

## Example Schemas

See the `examples/` directory for complete schema examples:
- `user_schema.json` - User profile with nested address object
- `product_schema.json` - E-commerce product with deeply nested specifications

## Testing

Run the schema parser tests:
```bash
cargo test schema::
```

All tests validate:
- Simple schema parsing
- Nested object support
- Array schema handling
- Validation error detection
- Constraint validation
