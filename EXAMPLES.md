# Usage Examples

This document provides detailed examples of using the JSON Schema Data Generator with various schema types.

## Quick Start Examples

### Generate User Data
```bash
# Generate 10 user records
cargo run -- -s examples/user_schema.json -n 10 --pretty

# Output to file
cargo run -- -s examples/user_schema.json -n 100 -o users.json

# JSONL format for streaming
cargo run -- -s examples/user_schema.json -n 1000 -f jsonl -o users.jsonl
```

### Generate Products
```bash
# Generate product catalog
cargo run -- -s examples/product_schema.json -n 50 --pretty -o products.json
```

## Schema-Specific Examples

### 1. Event Log Generation

**Use Case**: Generate system event logs for testing log aggregation systems.

```bash
# Generate 1000 event logs in JSONL format
cargo run -- -s examples/event_log_schema.json -n 1000 -f jsonl -o events.jsonl

# Preview 5 events
cargo run -- -s examples/event_log_schema.json -n 5 --pretty
```

**Sample Output**:
```json
{
  "event_id": "f47ac10b-58cc-4372-a567-0e02b2c3d479",
  "timestamp": "2025-01-28T14:32:15Z",
  "event_type": "login",
  "severity": "low",
  "user_id": 12345,
  "ip_address": "192.168.1.100",
  "message": "User successfully authenticated from web interface",
  "metadata": {
    "user_agent": "Mozilla/5.0...",
    "session_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
    "duration_ms": 1250
  },
  "tags": ["authentication", "web", "success"]
}
```

**Use Cases**:
- Testing log parsing pipelines
- Load testing log aggregation systems
- Developing log analytics dashboards
- Training ML models on log data

### 2. API Response Generation

**Use Case**: Generate mock API responses for frontend development.

```bash
# Generate paginated API responses
cargo run -- -s examples/api_response_schema.json -n 10 --pretty -o api_responses.json

# Deterministic responses with seed
cargo run -- -s examples/api_response_schema.json -n 5 --seed 12345 --pretty
```

**Sample Output**:
```json
{
  "status": "success",
  "code": 200,
  "message": "Request processed successfully",
  "data": {
    "items": [
      {
        "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
        "name": "Widget Pro",
        "created_at": "2025-01-15T10:30:00Z",
        "is_active": true
      },
      {
        "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "name": "Gadget Plus",
        "created_at": "2025-01-20T14:45:00Z",
        "is_active": true
      }
    ],
    "total": 1247,
    "page": 1,
    "page_size": 25
  },
  "request_id": "req_8d3f2e1a-9b4c-4d7e-a8f1-3e9d2c1b0a5f"
}
```

**Use Cases**:
- Frontend development without backend
- API contract testing
- Mock server data
- Performance testing API consumers

### 3. Employee Database Seeding

**Use Case**: Generate employee data for HR system testing.

```bash
# Generate 500 employees
cargo run -- -s examples/employee_schema.json -n 500 -o employees.json

# JSONL for database import
cargo run -- -s examples/employee_schema.json -n 10000 -f jsonl -o employees_seed.jsonl
```

**Sample Output**:
```json
{
  "employee_id": "EMP-12345",
  "first_name": "Sarah",
  "last_name": "Johnson",
  "email": "sarah.johnson@company.com",
  "phone": "(555) 123-4567",
  "department": "Engineering",
  "position": "Senior Software Engineer",
  "salary": 125000,
  "hire_date": "2022-03-15",
  "is_active": true,
  "skills": ["Python", "JavaScript", "AWS", "Docker"],
  "address": {
    "street": "123 Main St",
    "city": "San Francisco",
    "state": "CA",
    "zip_code": "94102"
  },
  "emergency_contact": {
    "name": "John Johnson",
    "phone": "(555) 987-6543",
    "relationship": "spouse"
  }
}
```

**Use Cases**:
- HR system testing
- Payroll system validation
- Employee directory development
- Compliance testing

### 4. E-commerce Order Generation

**Use Case**: Generate order data for e-commerce platform testing.

```bash
# Generate 100 orders
cargo run -- -s examples/order_schema.json -n 100 --pretty -o orders.json

# Large dataset for analytics
cargo run -- -s examples/order_schema.json -n 10000 -o orders_large.json
```

**Sample Output**:
```json
{
  "order_id": "ord_9f86d081-735f-4d2b-8b5c-3e2a4f7c8d1e",
  "order_number": "ORD-123456789",
  "customer": {
    "customer_id": 5678,
    "name": "Emily Davis",
    "email": "emily.davis@example.com",
    "phone": "(555) 234-5678"
  },
  "items": [
    {
      "product_id": "prod_1a2b3c4d-5e6f-7890-abcd-ef1234567890",
      "product_name": "Wireless Headphones",
      "quantity": 2,
      "unit_price": 79.99,
      "subtotal": 159.98
    },
    {
      "product_id": "prod_2b3c4d5e-6f78-90ab-cdef-123456789012",
      "product_name": "USB-C Cable",
      "quantity": 3,
      "unit_price": 12.99,
      "subtotal": 38.97
    }
  ],
  "subtotal": 198.95,
  "tax": 17.91,
  "shipping": 9.99,
  "total": 226.85,
  "status": "processing",
  "shipping_address": {
    "street": "456 Oak Avenue",
    "city": "Portland",
    "state": "Oregon",
    "zip_code": "97201",
    "country": "United States"
  },
  "created_at": "2025-01-28T10:15:30Z",
  "updated_at": "2025-01-28T10:15:30Z"
}
```

**Use Cases**:
- E-commerce platform testing
- Order processing pipelines
- Inventory management systems
- Analytics and reporting

## Advanced Usage Patterns

### Pipeline Integration

```bash
# Filter with jq
cargo run -- -s examples/employee_schema.json -n 100 | \
  jq '[.[] | select(.department == "Engineering")]'

# Count by status
cargo run -- -s examples/event_log_schema.json -n 1000 | \
  jq 'group_by(.severity) | map({severity: .[0].severity, count: length})'

# Extract specific fields
cargo run -- -s examples/user_schema.json -n 50 | \
  jq '[.[] | {name: .name, email: .email}]'
```

### Database Import

#### MongoDB
```bash
# Generate and import
cargo run -- -s examples/user_schema.json -n 5000 -f jsonl -o users.jsonl
mongoimport --db testdb --collection users --file users.jsonl

# With transformation
cargo run -- -s examples/product_schema.json -n 1000 | \
  mongoimport --db shopdb --collection products
```

#### PostgreSQL (with JSON column)
```bash
# Generate data
cargo run -- -s examples/order_schema.json -n 100 -f jsonl -o orders.jsonl

# Import script
cat orders.jsonl | while read line; do
  psql -d mydb -c "INSERT INTO orders (data) VALUES ('$line'::jsonb);"
done
```

#### Elasticsearch
```bash
# Bulk import format
cargo run -- -s examples/event_log_schema.json -n 1000 -f jsonl | \
  sed 's/^/{"index":{"_index":"events"}}\n/' | \
  curl -X POST "localhost:9200/_bulk" -H 'Content-Type: application/json' --data-binary @-
```

### Testing Workflows

#### Load Testing
```bash
# Generate large dataset for load testing
time cargo run --release -- -s examples/api_response_schema.json -n 100000 -o load_test.json

# Stream to API
cargo run -- -s examples/user_schema.json -n 1000 -f jsonl | \
  while read line; do
    curl -X POST http://api.example.com/users \
      -H "Content-Type: application/json" \
      -d "$line"
  done
```

#### Deterministic Testing
```bash
# Same seed = same data
cargo run -- -s examples/user_schema.json -n 10 --seed 42 -o test1.json
cargo run -- -s examples/user_schema.json -n 10 --seed 42 -o test2.json
diff test1.json test2.json  # Should be identical (minus random variations in FieldMapper)
```

#### CI/CD Integration
```yaml
# .github/workflows/test.yml
- name: Generate test data
  run: |
    cargo run -- -s examples/user_schema.json -n 100 -o test_users.json
    cargo run -- -s examples/product_schema.json -n 50 -o test_products.json

- name: Run integration tests
  run: |
    npm run test:integration
  env:
    TEST_DATA_USERS: test_users.json
    TEST_DATA_PRODUCTS: test_products.json
```

## Custom Schema Examples

### Minimal Schema
```json
{
  "type": "object",
  "properties": {
    "id": {"type": "integer"},
    "name": {"type": "string"}
  },
  "required": ["id", "name"]
}
```

```bash
echo '{...}' | cargo run -- -n 10 --pretty
```

### Nested Array of Objects
```json
{
  "type": "object",
  "properties": {
    "users": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "id": {"type": "integer"},
          "name": {"type": "string"},
          "email": {"type": "string", "format": "email"}
        },
        "required": ["id", "name"]
      },
      "minItems": 5,
      "maxItems": 10
    }
  }
}
```

### Pattern-Based Fields
```json
{
  "type": "object",
  "properties": {
    "order_id": {
      "type": "string",
      "pattern": "ORD-#########"
    },
    "tracking_number": {
      "type": "string",
      "pattern": "AAA###AAA###"
    }
  }
}
```

Pattern syntax:
- `#` = digit (0-9)
- `A` = uppercase letter (A-Z)
- `a` = lowercase letter (a-z)
- `?` = alphanumeric
- Any other character = literal

## Performance Tips

### Optimize for Speed
```bash
# Use release build for large datasets
cargo build --release
./target/release/generated-data-generation -s schema.json -n 100000 -o data.json

# JSONL is faster than pretty JSON
cargo run --release -- -s schema.json -n 50000 -f jsonl -o data.jsonl
```

### Memory Management
```bash
# Stream to file to avoid memory issues
cargo run -- -s schema.json -n 1000000 -f jsonl -o large.jsonl

# Process in chunks
for i in {1..10}; do
  cargo run -- -s schema.json -n 10000 -o "chunk_$i.json"
done
```

## Troubleshooting

### Schema Validation Errors
```bash
# Validate schema first
cat my_schema.json | cargo run -- -n 1

# Check error messages
cargo run -- -s invalid_schema.json -n 1 2>&1
```

### Field Not Generating Expected Type
```bash
# Check field name inference
# Use explicit format hint:
{
  "email_address": {
    "type": "string",
    "format": "email"  # Force email format
  }
}
```

### Performance Issues
```bash
# Profile with timing
time cargo run --release -- -s schema.json -n 10000 -o data.json

# Check schema complexity
jq '.properties | length' schema.json  # Count fields
```

## Additional Resources

- [Schema Documentation](SCHEMA_PARSER.md)
- [Generator Documentation](GENERATORS.md)
- [Test Summary](TEST_SUMMARY.md)
- [README](README.md)
