# Jargon dictionary

This dictionary accumulates the terms of art and acronyms that agents use in
conversation. The standing rule: agents use jargon freely, define each term at
every use, and stop glossing a term only when its **Status** below reads
*confirmed*, which happens only when the user states they know it. Agents append
new terms as they first use them, one entry per term, alphabetized.

## Entries

### LSP

The Language Server Protocol: the JSON-RPC wire protocol by which an editor
(the client) asks a language server (such as rust-analyzer) for
goto-definition, completions, and diagnostics. One server can thus serve every
editor that speaks the protocol.

- First used: 2026-08-07, Helix/rust-analyzer diagnosis session.
- Status: learning.

### ratoml

rust-analyzer's nickname for a `rust-analyzer.toml` file: on-disk,
editor-independent configuration that the server reads itself, rather than
receiving settings from the LSP client. Named by contracting the filename.

- First used: 2026-08-07, Helix/rust-analyzer diagnosis session.
- Status: learning.
