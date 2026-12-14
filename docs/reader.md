# Reading historical communications tables

An edition identifies a publication. The printed heading and the reference period may differ. Start with `places` for the chosen edition and use its identifier with `series ID`. For a specific cell use `trace ID YEAR CODE` with the printed heading and original column code. Preserve combined codes as printed.

| Question | Command | Interpretation |
| --- | --- | --- |
| Which entries differ from OCR? | `overrides` | Check the transcription before interpreting the change. |
| What changed between editions? | `changes` | Compare measures only after checking reporting boundaries and time periods. |
| Which network links have alternatives? | `detours YEAR` | A recorded connection alone cannot establish capacity or actual traffic. |
| What would a message cost? | `quote WORDS` | Use 1 to 1,000 charged words. Results cover priced routes and include fixed charges where present. |

An empty numeric field can represent SQL NULL. A query with no matching rows returns an error. Text fields flatten line breaks and tabs for TSV output. Import text as text when using a spreadsheet.

## Development

Run `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`. Tests create temporary databases using invented values. Keep source scans, local databases, research exports and third-party assets outside the repository.
