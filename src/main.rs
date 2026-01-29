use clap::Parser;
use std::fs::File;
use std::io::Write;

mod cli;
mod generator;
mod generators;
mod inference;
mod mapper;
mod schema;

#[cfg(test)]
mod edge_case_tests;

fn main() {
    let args = cli::Args::parse();

    if let Err(e) = run(args) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run(args: cli::Args) -> Result<(), Box<dyn std::error::Error>> {
    // Load schema from file or stdin
    let schema = if let Some(schema_path) = &args.schema {
        schema::Schema::from_file(schema_path)?
    } else {
        schema::Schema::from_stdin()?
    };

    // Initialize generator with optional seed and schema
    let mut generator = if let Some(seed) = args.seed {
        generator::DataGenerator::with_seed(seed).with_schema(schema)
    } else {
        generator::DataGenerator::new().with_schema(schema)
    };

    // Generate records
    let mut records = Vec::new();
    for _ in 0..args.count {
        records.push(generator.generate());
    }

    // Format output based on format option
    let output = match args.format {
        cli::OutputFormat::Json => {
            if args.pretty {
                serde_json::to_string_pretty(&records)?
            } else {
                serde_json::to_string(&records)?
            }
        }
        cli::OutputFormat::Jsonl => {
            records
                .iter()
                .map(|record| serde_json::to_string(record))
                .collect::<Result<Vec<_>, _>>()?
                .join("\n")
        }
    };

    // Write output to file or stdout
    if let Some(output_path) = &args.output {
        let mut file = File::create(output_path)?;
        writeln!(file, "{}", output)?;
    } else {
        println!("{}", output);
    }

    Ok(())
}
