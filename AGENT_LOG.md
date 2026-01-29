# Agent Log

## 2026-01-28
- Streamed JSON/JSONL output to avoid collecting all records in memory.
- Reused a serialization buffer per record for JSONL/compact JSON output.
- Kept pretty JSON behavior intact (still collects for formatting).
