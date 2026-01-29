use clap::Parser;
use std::fs::File;
use std::io::{BufWriter, Write};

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

    // Write output to file or stdout using buffered IO
    let mut writer: Box<dyn Write> = if let Some(output_path) = &args.output {
        Box::new(BufWriter::new(File::create(output_path)?))
    } else {
        Box::new(BufWriter::new(std::io::stdout().lock()))
    };

    // Format output based on format option
    match args.format {
        cli::OutputFormat::Json => {
            if args.pretty {
                let mut records = Vec::with_capacity(args.count as usize);
                for _ in 0..args.count {
                    records.push(generator.generate());
                }
                serde_json::to_writer_pretty(&mut writer, &records)?;
                writer.write_all(b"\n")?;
            } else {
                let mut buffer = Vec::with_capacity(4096);
                writer.write_all(b"[")?;
                for i in 0..args.count {
                    if i > 0 {
                        writer.write_all(b",")?;
                    }
                    buffer.clear();
                    serde_json::to_writer(&mut buffer, &generator.generate())?;
                    writer.write_all(&buffer)?;
                }
                writer.write_all(b"]\n")?;
            }
        }
        cli::OutputFormat::Jsonl => {
            let mut buffer = Vec::with_capacity(4096);
            for _ in 0..args.count {
                buffer.clear();
                serde_json::to_writer(&mut buffer, &generator.generate())?;
                writer.write_all(&buffer)?;
                writer.write_all(b"\n")?;
            }
            if args.count == 0 {
                writer.write_all(b"\n")?;
            }
        }
    };

    writer.flush()?;

    Ok(())
}
