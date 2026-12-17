# <img src="brand/logo.svg" width="36" alt=""> Archive of Global Communications

[Try the reader](https://agc.korayoner.dev/) · [1912 cable rates and wages](https://agc.korayoner.dev/tariffs)

[![Reader checks](https://github.com/onerkoray/agc/actions/workflows/checks.yml/badge.svg)](https://github.com/onerkoray/agc/actions/workflows/checks.yml)
[![Cite AGC](https://img.shields.io/badge/cite-CITATION.cff-28766a)](CITATION.cff)

**Read historical telegraph statistics without losing the printed units or missing-value markers.** AGC is a Rust command-line reader for local SQLite archives. It can trace a figure to a printed heading, compare editions and query cable networks and tariffs.

This repository contains the **0.12.1 reader**, its tests and a fictional example. The research database, geographic layers, ingestion tools and compiled distributions are excluded.

## Try it without an archive

With Rust 1.100.1 and a C compiler available, run these commands from the repository root. Cargo builds SQLite locally.

~~~sh
cargo test --locked
cargo run --locked -- decode "*42"
cargo run --locked -- decode "..."
~~~

| Printed token | Messages | Interpretation |
| --- | ---: | --- |
| `42` | 42,000 | Reported in thousands |
| `*42` | 42,000 | Provisional or estimated |
| `42M` | 42,000,000 | Reported in millions |
| `...` | | Unavailable |
| `0` | 0 | Reported zero |

These conventions apply to the AGC telegram ledger. Check the unit of any other table separately.

## Explore two fictional editions

Use the SQLite shell to create a fresh example file. The example implements only the places and series tables.

~~~sh
sqlite3 demo.sqlite ".read examples/demo.sql"
cargo run --locked -- --db demo.sqlite --edition 1959 places
cargo run --locked -- --db demo.sqlite --edition 1960 places
cargo run --locked -- --db demo.sqlite series demo
~~~

The same identifier appears as Signal Point and Signal Bay. The series query keeps the printed token next to the converted message count. All example names and numbers are synthetic.

## Query a local archive

For an existing AGC schema 12 database, start with the following commands.

~~~sh
cargo run --locked -- --help
cargo run --locked -- --db agc.sqlite check
cargo run --locked -- --db agc.sqlite summary
cargo run --locked -- --db agc.sqlite places
~~~

The reader uses read-only SQLite connections and tab-separated output. The `check` command tests the application ID, schema version, database integrity and foreign keys. It cannot establish the authenticity, completeness or transcription accuracy of the underlying sources. See [reader notes](docs/reader.md).

## Citation and reuse

Cite the reader using [CITATION.cff](CITATION.cff). Cite the original sources separately for any historical findings. The original reader code is available under [Apache-2.0](LICENSE). See [data and other rights](DATA-LICENSE.md). Dependencies retain their own terms.

Source code · Software Heritage [`swh:1:rev:ad20af8ca857f61a436c40143f5a19d37a68d167`](https://archive.softwareheritage.org/swh:1:rev:ad20af8ca857f61a436c40143f5a19d37a68d167/)
