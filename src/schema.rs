use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SchemaType {
    String,
    Number,
    Integer,
    Boolean,
    Object,
    Array,
    Null,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringConstraints {
    #[serde(rename = "minLength")]
    pub min_length: Option<usize>,
    #[serde(rename = "maxLength")]
    pub max_length: Option<usize>,
    pub pattern: Option<String>,
    pub format: Option<String>,
    #[serde(rename = "enum")]
    pub enum_values: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberConstraints {
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    #[serde(rename = "exclusiveMinimum")]
    pub exclusive_minimum: Option<f64>,
    #[serde(rename = "exclusiveMaximum")]
    pub exclusive_maximum: Option<f64>,
    #[serde(rename = "multipleOf")]
    pub multiple_of: Option<f64>,
    #[serde(rename = "enum")]
    pub enum_values: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrayConstraints {
    #[serde(rename = "minItems")]
    pub min_items: Option<usize>,
    #[serde(rename = "maxItems")]
    pub max_items: Option<usize>,
    #[serde(rename = "uniqueItems")]
    pub unique_items: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectConstraints {
    #[serde(rename = "minProperties")]
    pub min_properties: Option<usize>,
    #[serde(rename = "maxProperties")]
    pub max_properties: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Field {
    #[serde(rename = "type")]
    pub field_type: Option<SchemaType>,
    pub description: Option<String>,

    // String constraints
    #[serde(rename = "minLength")]
    pub min_length: Option<usize>,
    #[serde(rename = "maxLength")]
    pub max_length: Option<usize>,
    pub pattern: Option<String>,
    pub format: Option<String>,

    // Number constraints
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    #[serde(rename = "exclusiveMinimum")]
    pub exclusive_minimum: Option<f64>,
    #[serde(rename = "exclusiveMaximum")]
    pub exclusive_maximum: Option<f64>,
    #[serde(rename = "multipleOf")]
    pub multiple_of: Option<f64>,

    // Array constraints
    pub items: Option<Box<Field>>,
    #[serde(rename = "minItems")]
    pub min_items: Option<usize>,
    #[serde(rename = "maxItems")]
    pub max_items: Option<usize>,
    #[serde(rename = "uniqueItems")]
    pub unique_items: Option<bool>,

    // Object constraints
    pub properties: Option<HashMap<String, Field>>,
    pub required: Option<Vec<String>>,
    #[serde(rename = "minProperties")]
    pub min_properties: Option<usize>,
    #[serde(rename = "maxProperties")]
    pub max_properties: Option<usize>,

    // Enum values
    #[serde(rename = "enum")]
    pub enum_values: Option<Vec<serde_json::Value>>,

    // Default value
    pub default: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Schema {
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub schema_type: Option<SchemaType>,
    pub properties: Option<HashMap<String, Field>>,
    pub required: Option<Vec<String>>,
    pub items: Option<Box<Field>>,
}

impl Schema {
    pub fn from_file(path: &str) -> io::Result<Self> {
        let contents = fs::read_to_string(path)?;
        let schema: Schema = serde_json::from_str(&contents)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        schema.validate()?;
        Ok(schema)
    }

    pub fn from_stdin() -> io::Result<Self> {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        let schema: Schema = serde_json::from_str(&buffer)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        schema.validate()?;
        Ok(schema)
    }

    pub fn from_str(json: &str) -> Result<Self, serde_json::Error> {
        let schema: Schema = serde_json::from_str(json)?;
        schema.validate()
            .map_err(|e| serde_json::Error::io(e))?;
        Ok(schema)
    }

    pub fn validate(&self) -> io::Result<()> {
        // Validate that the schema has a type
        if self.schema_type.is_none() && self.properties.is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Schema must have either a 'type' or 'properties' field"
            ));
        }

        // If it's an object type, validate properties
        if let Some(SchemaType::Object) = &self.schema_type {
            if self.properties.is_none() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Object type schema must have 'properties' field"
                ));
            }
        }

        // If it's an array type, validate items
        if let Some(SchemaType::Array) = &self.schema_type {
            if self.items.is_none() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Array type schema must have 'items' field"
                ));
            }
        }

        // Validate properties if present
        if let Some(properties) = &self.properties {
            for (name, field) in properties {
                field.validate_field(name)?;
            }
        }

        // Validate required fields exist in properties
        if let Some(required) = &self.required {
            if let Some(properties) = &self.properties {
                for req_field in required {
                    if !properties.contains_key(req_field) {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Required field '{}' not found in properties", req_field)
                        ));
                    }
                }
            }
        }

        Ok(())
    }

    pub fn get_field_names(&self) -> Vec<String> {
        self.properties
            .as_ref()
            .map(|props| props.keys().cloned().collect())
            .unwrap_or_default()
    }

    pub fn get_required_fields(&self) -> Vec<String> {
        self.required.clone().unwrap_or_default()
    }

    pub fn get_field(&self, name: &str) -> Option<&Field> {
        self.properties.as_ref()?.get(name)
    }
}

impl Field {
    fn validate_field(&self, field_name: &str) -> io::Result<()> {
        // Validate that field has a type
        if self.field_type.is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Field '{}' must have a 'type' specified", field_name)
            ));
        }

        let field_type = self.field_type.as_ref().unwrap();

        // Validate type-specific constraints
        match field_type {
            SchemaType::String => {
                if let (Some(min), Some(max)) = (self.min_length, self.max_length) {
                    if min > max {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Field '{}': minLength cannot be greater than maxLength", field_name)
                        ));
                    }
                }
            }
            SchemaType::Number | SchemaType::Integer => {
                if let (Some(min), Some(max)) = (self.minimum, self.maximum) {
                    if min > max {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Field '{}': minimum cannot be greater than maximum", field_name)
                        ));
                    }
                }
            }
            SchemaType::Array => {
                if self.items.is_none() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Array field '{}' must have 'items' defined", field_name)
                    ));
                }
                if let (Some(min), Some(max)) = (self.min_items, self.max_items) {
                    if min > max {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Field '{}': minItems cannot be greater than maxItems", field_name)
                        ));
                    }
                }
                // Recursively validate items schema
                if let Some(items) = &self.items {
                    items.validate_field(&format!("{}[items]", field_name))?;
                }
            }
            SchemaType::Object => {
                if let Some(properties) = &self.properties {
                    for (name, field) in properties {
                        field.validate_field(&format!("{}.{}", field_name, name))?;
                    }
                }
                if let (Some(min), Some(max)) = (self.min_properties, self.max_properties) {
                    if min > max {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Field '{}': minProperties cannot be greater than maxProperties", field_name)
                        ));
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }

    pub fn get_string_constraints(&self) -> Option<StringConstraints> {
        if self.field_type.as_ref() != Some(&SchemaType::String) {
            return None;
        }

        Some(StringConstraints {
            min_length: self.min_length,
            max_length: self.max_length,
            pattern: self.pattern.clone(),
            format: self.format.clone(),
            enum_values: self.enum_values.as_ref().and_then(|vals| {
                vals.iter()
                    .map(|v| v.as_str().map(String::from))
                    .collect::<Option<Vec<String>>>()
            }),
        })
    }

    pub fn get_number_constraints(&self) -> Option<NumberConstraints> {
        match self.field_type.as_ref() {
            Some(SchemaType::Number) | Some(SchemaType::Integer) => {
                Some(NumberConstraints {
                    minimum: self.minimum,
                    maximum: self.maximum,
                    exclusive_minimum: self.exclusive_minimum,
                    exclusive_maximum: self.exclusive_maximum,
                    multiple_of: self.multiple_of,
                    enum_values: self.enum_values.as_ref().and_then(|vals| {
                        vals.iter()
                            .map(|v| v.as_f64())
                            .collect::<Option<Vec<f64>>>()
                    }),
                })
            }
            _ => None,
        }
    }

    pub fn get_array_constraints(&self) -> Option<ArrayConstraints> {
        if self.field_type.as_ref() != Some(&SchemaType::Array) {
            return None;
        }

        Some(ArrayConstraints {
            min_items: self.min_items,
            max_items: self.max_items,
            unique_items: self.unique_items,
        })
    }

    pub fn get_object_constraints(&self) -> Option<ObjectConstraints> {
        if self.field_type.as_ref() != Some(&SchemaType::Object) {
            return None;
        }

        Some(ObjectConstraints {
            min_properties: self.min_properties,
            max_properties: self.max_properties,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_schema() {
        let json = r#"{
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 100
                },
                "age": {
                    "type": "integer",
                    "minimum": 0,
                    "maximum": 150
                }
            },
            "required": ["name"]
        }"#;

        let schema = Schema::from_str(json).unwrap();
        assert_eq!(schema.schema_type, Some(SchemaType::Object));
        assert_eq!(schema.get_field_names().len(), 2);
        assert_eq!(schema.get_required_fields(), vec!["name"]);
    }

    #[test]
    fn test_parse_nested_object() {
        let json = r#"{
            "type": "object",
            "properties": {
                "user": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "email": {"type": "string", "format": "email"}
                    }
                }
            }
        }"#;

        let schema = Schema::from_str(json).unwrap();
        let user_field = schema.get_field("user").unwrap();
        assert_eq!(user_field.field_type, Some(SchemaType::Object));
        assert!(user_field.properties.is_some());
    }

    #[test]
    fn test_parse_array_schema() {
        let json = r#"{
            "type": "object",
            "properties": {
                "tags": {
                    "type": "array",
                    "items": {"type": "string"},
                    "minItems": 1,
                    "maxItems": 10
                }
            }
        }"#;

        let schema = Schema::from_str(json).unwrap();
        let tags_field = schema.get_field("tags").unwrap();
        assert_eq!(tags_field.field_type, Some(SchemaType::Array));
        assert!(tags_field.items.is_some());
        assert_eq!(tags_field.min_items, Some(1));
        assert_eq!(tags_field.max_items, Some(10));
    }

    #[test]
    fn test_validation_fails_missing_type() {
        let json = r#"{
            "properties": {
                "name": {}
            }
        }"#;

        let result = Schema::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_validation_fails_invalid_constraints() {
        let json = r#"{
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "minLength": 100,
                    "maxLength": 10
                }
            }
        }"#;

        let result = Schema::from_str(json);
        assert!(result.is_err());
    }
}
