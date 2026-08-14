# mdforge

A token-bounded Markdown merging engine written in Rust.

mdforge recursively discovers Markdown documents, processes them semantically, packs complete Markdown units according to an exact token limit, and generates deterministic merged Markdown output files with a detailed manifest.

The main goal is preserving document structure while creating large Markdown bundles suitable for AI context windows, documentation systems, and archival workflows.

## Overview

```
Markdown Files
      |
      v
Discovery
      |
      v
Semantic Processing
      |
      v
Token Counting
      |
      v
Packing
      |
      v
Markdown Rendering
      |
      v
Manifest Generation
```

## Features

* Recursive Markdown file discovery
* Semantic Markdown parsing
* Exact tokenizer-based token calculation
* Token bounded Markdown merging
* Document-level packing without unnecessary splitting
* Deterministic output ordering
* SHA256 output manifest generation
* Separate input and output directories
* Atomic file writing
* Rust performance and reliability

## Design Philosophy

mdforge follows a simple rule:

A Markdown document is treated as an atomic merge unit.

The pipeline is:

```
Source Markdown File

        |

Parsed Document

        |

Packing Unit

        |

Token Budget Packing

        |

Rendered Output Part
```

The system does not randomly cut Markdown files into pieces.

Instead, it combines complete Markdown documents until the configured token limit is reached.

Example:

Token limit:

```
80000 tokens
```

mdforge searches for the closest possible merge point:

```
File 1   12000 tokens
File 2   18000 tokens
File 3   25000 tokens
File 4   22000 tokens

Total:
77000 tokens
```

The next file would exceed the limit, so a new output part starts.

No document is partially copied into another part.

## Architecture

```
src/

├── cleaner.rs
├── cli.rs
├── config.rs
├── discovery.rs
├── error.rs
├── manifest.rs
├── markdown_parser.rs
├── models.rs
├── packer.rs
├── pipeline.rs
├── progress.rs
├── reader.rs
├── renderer.rs
├── tokenizer.rs
└── writer.rs
```

## Processing Pipeline

```
Discovery

↓

Reader

↓

Cleaner

↓

Markdown Parser

↓

Tokenizer

↓

Packer

↓

Renderer

↓

Writer
```

## Installation

Clone the repository:

```
git clone https://github.com/orioninsist/mdforge.git
```

Build:

```
cd mdforge
cargo build --release
```

Binary:

```
target/release/mdforge
```

## Usage

Basic merge:

```
mdforge ./docs ./output
```

Custom token limit:

```
mdforge ./docs ./output --token-limit 80000
```

Custom tokenizer:

```
mdforge ./docs ./output --tokenizer o200k_base
```

Example:

```
mdforge /path/to/docs /path/to/output --token-limit 75000
```

## Configuration

| Option          | Description                          | Default    |
| --------------- | ------------------------------------ | ---------- |
| --token-limit   | Maximum tokens per output file       | 100000     |
| --tokenizer     | Tokenizer encoding                   | o200k_base |
| --toc-reserve   | Reserved tokens for metadata and TOC | 2000       |
| --output-prefix | Output filename prefix               | merged     |

## Output Structure

Example:

```
output/

├── merged_part_001_merged-markdown.md
├── merged_part_002_merged-markdown.md
├── merged_part_003_merged-markdown.md
└── merge_manifest.json
```

Each generated Markdown file respects the configured token limit.

## Manifest

mdforge creates a JSON manifest containing:

* Output file path
* Token count
* Character count
* SHA256 checksum

Example:

```
{
  "path": "merged_part_001_merged-markdown.md",
  "token_count": 75000,
  "character_count": 250000,
  "sha256": "..."
}
```

## Example Result

Input:

```
docs/

├── guide.md
├── api.md
├── examples.md
└── reference.md
```

Command:

```
mdforge docs output --token-limit 80000
```

Result:

```
output/

├── merged_part_001_merged-markdown.md
├── merged_part_002_merged-markdown.md
└── merge_manifest.json
```

## Development

Run tests:

```
cargo test
```

Build release:

```
cargo build --release
```

## Release Status

Current version:

```
v0.1.0
```

Initial stable release.

## License

See repository license information.

---

