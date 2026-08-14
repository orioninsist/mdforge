use std::path::PathBuf;

use clap::Parser;

use crate::config::Config;

use crate::config::{
    DEFAULT_OUTPUT_PREFIX, DEFAULT_TOC_RESERVE, DEFAULT_TOKEN_LIMIT, DEFAULT_TOKENIZER_ENCODING,
};

#[derive(Debug, Parser)]
#[command(
    name = "mdforge",
    version,
    about = "Merge Markdown files into token-bounded output parts.",
    long_about = "Recursively discovers Markdown files from an input directory, cleans and parses them semantically, then writes token-bounded merged Markdown parts and a merge_manifest.json file into a separate output directory.",
    after_help = r#"Examples:
  Process an input directory and write results to a separate output directory:
    mdforge ~/Documents/markdown ~/Documents/merged-output

  Process the current directory and write results into ./output:
    mdforge . ./output

  Set the maximum token limit per generated output part:
    mdforge ~/Documents/markdown ~/Documents/merged-output --token-limit 50000

  Select the tokenizer encoding:
    mdforge ~/Documents/markdown ~/Documents/merged-output --tokenizer o200k_base

  Set the generated output filename prefix:
    mdforge ~/Documents/markdown ~/Documents/merged-output --output-prefix documentation

  Reserve tokens for the table of contents and rendered metadata:
    mdforge ~/Documents/markdown ~/Documents/merged-output --toc-reserve 3000

  Use all options together:
    mdforge ~/Documents/markdown ~/Documents/merged-output --token-limit 50000 --tokenizer o200k_base --output-prefix documentation --toc-reserve 3000

  Example using absolute paths:
    mdforge /mnt/data/source-markdown /mnt/data/merged-output --token-limit 75000

Output:
  Generated Markdown parts and merge_manifest.json are written only to OUTPUT.
  The INPUT directory is used only as the source tree and is not used as the output location."#
)]
pub struct Cli {
    #[arg(help = "Root directory to recursively scan for .md and .markdown files")]
    pub input: PathBuf,

    #[arg(help = "Directory where generated Markdown parts and merge_manifest.json are written")]
    pub output: PathBuf,

    #[arg(
        long,
        default_value_t = DEFAULT_TOKEN_LIMIT,
        help = "Maximum exact token count allowed for each generated output part"
    )]
    pub token_limit: usize,

    #[arg(
        long,
        default_value = DEFAULT_TOKENIZER_ENCODING,
        help = "Tokenizer encoding used for exact token counting"
    )]
    pub tokenizer: String,

    #[arg(
        long,
        default_value = DEFAULT_OUTPUT_PREFIX,
        help = "Prefix used for generated Markdown output filenames"
    )]
    pub output_prefix: String,

    #[arg(
        long,
        default_value_t = DEFAULT_TOC_RESERVE,
        help = "Token budget reserved for the table of contents and rendered metadata"
    )]
    pub toc_reserve: usize,
}

impl Cli {
    pub fn config(&self) -> Config {
        Config {
            token_limit: self.token_limit,
            tokenizer_encoding: self.tokenizer.clone(),
            output_prefix: self.output_prefix.clone(),
            toc_reserve: self.toc_reserve,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn converts_cli_options_to_config() {
        let cli = Cli::try_parse_from([
            "mdforge",
            "input",
            "output",
            "--token-limit",
            "7000",
            "--tokenizer",
            "cl100k_base",
            "--output-prefix",
            "docs",
            "--toc-reserve",
            "700",
        ])
        .unwrap();

        let config = cli.config();

        assert_eq!(cli.input, PathBuf::from("input"));
        assert_eq!(cli.output, PathBuf::from("output"));
        assert_eq!(config.token_limit, 7000);
        assert_eq!(config.tokenizer_encoding, "cl100k_base");
        assert_eq!(config.output_prefix, "docs");
        assert_eq!(config.toc_reserve, 700);
    }

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_defaults() {
        let cli = Cli::try_parse_from(["mdforge", "input", "output"]).unwrap();

        assert_eq!(cli.input, PathBuf::from("input"));
        assert_eq!(cli.output, PathBuf::from("output"));
        assert_eq!(cli.token_limit, DEFAULT_TOKEN_LIMIT);
        assert_eq!(cli.tokenizer, DEFAULT_TOKENIZER_ENCODING);
        assert_eq!(cli.output_prefix, DEFAULT_OUTPUT_PREFIX);
        assert_eq!(cli.toc_reserve, DEFAULT_TOC_RESERVE);
    }

    #[test]
    fn parses_custom_options() {
        let cli = Cli::try_parse_from([
            "mdforge",
            "docs",
            "dist",
            "--token-limit",
            "5000",
            "--tokenizer",
            "cl100k_base",
            "--output-prefix",
            "book",
            "--toc-reserve",
            "500",
        ])
        .unwrap();

        assert_eq!(cli.input, PathBuf::from("docs"));
        assert_eq!(cli.output, PathBuf::from("dist"));
        assert_eq!(cli.token_limit, 5000);
        assert_eq!(cli.tokenizer, "cl100k_base");
        assert_eq!(cli.output_prefix, "book");
        assert_eq!(cli.toc_reserve, 500);
    }
}
