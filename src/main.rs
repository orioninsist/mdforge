use clap::Parser;

use mdforge::cli::Cli;
use mdforge::pipeline::Pipeline;

fn main() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .compact()
        .init();

    let cli = Cli::parse();
    let config = cli.config();

    let pipeline = match Pipeline::new(config) {
        Ok(pipeline) => pipeline,
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(2);
        }
    };

    match pipeline.process_input(&cli.input) {
        Ok(documents) => match pipeline.write_outputs(&cli.output, &documents) {
            Ok((_paths, statistics)) => {
                println!("mdforge completed successfully.");
                println!();
                println!("Input:");
                println!("  {}", cli.input.display());
                println!("Output:");
                println!("  {}", cli.output.display());
                println!();
                println!("Sources:    {}", statistics.source_count);
                println!("Outputs:    {}", statistics.output_count);
                println!();
                println!("Characters:");
                println!("  Source:   {}", statistics.source_characters);
                println!("  Output:   {}", statistics.output_characters);
                println!();
                println!("Tokens:");
                println!("  Output:   {}", statistics.output_tokens);
                println!("  Limit:    {}", pipeline.config().token_limit);
                println!();
                println!("Warnings:   {}", statistics.warning_count);
                println!();
                println!("Tokenizer:  {}", pipeline.config().tokenizer_encoding);
                println!("TOC reserve: {}", pipeline.config().toc_reserve);
            }
            Err(error) => {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
        },
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}
