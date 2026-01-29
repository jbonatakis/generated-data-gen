use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
pub enum OutputFormat {
    /// JSON array format (default)
    Json,
    /// JSON Lines format (one JSON object per line)
    Jsonl,
}

#[derive(Parser, Debug)]
#[command(name = "generated-data-generation")]
#[command(version)]
#[command(about = "Generate random data from JSON schemas", long_about = r#"
A flexible data generator that creates random data based on JSON schema definitions.

EXAMPLES:
    # Generate 10 records from a schema file
    generated-data-generation --schema user.json --count 10

    # Generate data with pretty-printing
    generated-data-generation -s user.json -c 5 --pretty

    # Generate JSONL format (one record per line)
    generated-data-generation -s user.json -c 100 -f jsonl -o output.jsonl

    # Use stdin for schema input
    cat schema.json | generated-data-generation --count 20

    # Reproducible generation with seed
    generated-data-generation -s user.json -c 50 --seed 12345

    # Output to file
    generated-data-generation -s user.json -c 1000 -o data.json
"#)]
pub struct Args {
    /// Path to the JSON schema file (reads from stdin if not provided)
    #[arg(short, long, value_name = "FILE")]
    pub schema: Option<String>,

    /// Number of records to generate
    #[arg(short = 'n', long, default_value = "10", value_name = "NUM")]
    pub count: usize,

    /// Output format
    #[arg(short = 'f', long, value_enum, default_value = "json", value_name = "FORMAT")]
    pub format: OutputFormat,

    /// Pretty-print JSON output (ignored for JSONL format)
    #[arg(short, long)]
    pub pretty: bool,

    /// Seed for reproducible random generation
    #[arg(long, value_name = "SEED")]
    pub seed: Option<u64>,

    /// Output file path (prints to stdout if not specified)
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<String>,
}
