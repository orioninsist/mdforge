# mdforge

A Rust-based token-bounded Markdown merging engine designed for creating reliable large-document bundles while preserving Markdown structure.

mdforge recursively discovers Markdown files, processes them semantically, calculates exact token usage, packs complete documents according to a configured token budget, and generates deterministic Markdown output parts with a detailed manifest.

Designed for AI workflows, documentation systems, and large context preparation.

---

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
Exact Token Counting
      |
      v
Token Budget Packing
      |
      v
Markdown Rendering
      |
      v
Manifest Generation
```

---

# Core Philosophy

mdforge follows a simple rule:

**Never break a Markdown document unless absolutely necessary.**

Markdown files are treated as atomic merge units.

The system combines complete documents until the configured token limit is reached.

Example:

| File            |    Tokens |
| --------------- | --------: |
| document_001.md |     12000 |
| document_002.md |     18000 |
| document_003.md |     25000 |
| document_004.md |     22000 |
| **Total**       | **77000** |

With:

```
--token-limit 80000
```

The files above stay together.

The next document starts a new output part if it exceeds the remaining budget.

This keeps generated Markdown files predictable and structurally safe.

---

# Features

* Recursive Markdown discovery
* Semantic Markdown parsing
* Exact tokenizer-based token calculation
* Token bounded output generation
* Document-level packing
* Deterministic output ordering
* SHA256 manifest generation
* Separate input and output directories
* Atomic file writing
* Rust performance and reliability

---

# Architecture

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

---

# Processing Pipeline

```
Discovery

    |

Reader

    |

Cleaner

    |

Markdown Parser

    |

Tokenizer

    |

Packer

    |

Renderer

    |

Writer
```

---

# Installation

## Build From Source

```bash
git clone https://github.com/orioninsist/mdforge.git

cd mdforge

cargo build --release
```

Binary:

```
target/release/mdforge
```

---

# Quick Start

Merge Markdown documents:

```bash
mdforge ./docs ./output
```

Set token limit:

```bash
mdforge ./docs ./output --token-limit 80000
```

Example:

```bash
mdforge /path/to/docs /path/to/output --token-limit 75000
```

---

# One Command Installation

mdforge is designed to support simple machine setup.

Future installation flow:

```bash
curl -fsSL https://raw.githubusercontent.com/orioninsist/mdforge/master/install.sh | bash
```

This will:

| Step | Action                          |
| ---- | ------------------------------- |
| 1    | Check system requirements       |
| 2    | Download mdforge                |
| 3    | Build release binary            |
| 4    | Install executable              |
| 5    | Make mdforge available globally |

After installation:

```bash
mdforge ./docs ./output --token-limit 80000
```

---

# Configuration

| Option            | Description                          | Default      |
| ----------------- | ------------------------------------ | ------------ |
| `--token-limit`   | Maximum tokens per output part       | `100000`     |
| `--tokenizer`     | Tokenizer encoding                   | `o200k_base` |
| `--toc-reserve`   | Reserved tokens for metadata and TOC | `2000`       |
| `--output-prefix` | Output filename prefix               | `merged`     |

---

# Output Structure

Example:

```
output/

├── merged_part_001_merged-markdown.md
├── merged_part_002_merged-markdown.md
├── merged_part_003_merged-markdown.md
└── merge_manifest.json
```

---

# Manifest

Each execution creates:

```
merge_manifest.json
```

containing:

| Field           | Description             |
| --------------- | ----------------------- |
| path            | Generated output file   |
| token_count     | Exact token usage       |
| character_count | Character count         |
| sha256          | File integrity checksum |

Example:

```json
{
  "path": "merged_part_001_merged-markdown.md",
  "token_count": 75000,
  "character_count": 250000,
  "sha256": "..."
}
```

---

# Example Workflow

Input:

```
docs/

├── guide.md
├── api.md
├── examples.md
└── reference.md
```

Command:

```bash
mdforge docs output --token-limit 80000
```

Result:

```
output/

├── merged_part_001_merged-markdown.md
├── merged_part_002_merged-markdown.md
└── merge_manifest.json
```

---

# Development

Run tests:

```bash
cargo test
```

Build release:

```bash
cargo build --release
```

---

# Validation

Current release validation:

| Check                    | Status   |
| ------------------------ | -------- |
| Rust test suite          | ✅ Passed |
| Release build            | ✅ Passed |
| CLI verification         | ✅ Passed |
| Real documentation merge | ✅ Passed |
| Token limit validation   | ✅ Passed |

---

# Release

Current version:

```
v0.1.0
```

Initial stable release.

---

# Future Roadmap

| Feature               | Status    |
| --------------------- | --------- |
| GitHub Release        | Completed |
| README documentation  | Completed |
| One-command installer | Planned   |
| Prebuilt binaries     | Planned   |
| crates.io package     | Planned   |
| Automated releases    | Planned   |

---

# License

See repository license information.

---

 
