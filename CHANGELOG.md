# Changelog

All notable changes to `polyglot-stream-heal` are documented in this file.

## [1.1.0] - 2026-12-03

### Added
- **Frontier LLM SSE Wire Extractor (`extract_sse_delta` / `push_sse_line`):**
  Zero-dependency Server-Sent Event frame extraction across OpenAI Chat Completions (and OpenAI-compatible `vLLM`, `SGLang`, `LiteLLM`, `Ollama`), OpenAI Responses API, Anthropic Messages API (`text_delta` and `input_json_delta`, skipping `thinking_delta`), and Google Gemini `alt=sse` (skipping `thought: true` parts). Exposed across Rust, Python (`PyO3`), and JS/WASM (`pushSseLine` / `extractSseDelta`).
- **Rust CLI Stream Utility (`polyglot-heal`):**
  Pipe raw or `--sse` LLM streams over `stdin`/`stdout` with optional `--json` snapshot output.
- **Python Static Typing (`polyglot_stream_heal.pyi` & `py.typed`):**
  Full PEP 561 type stubs for VS Code, Pyright, and mypy autocomplete.

### Notes
- Core pushdown automaton semantics and `PolyglotStreamBench-1800` benchmark metrics remain 100% identical to `v1.0.1` (`DOI: 10.5281/zenodo.24096219`).

## [1.0.1] - 2026-11-07

### Added
- Initial tri-registry release (`crates.io`, `PyPI`, `npmjs.com`) and CERN/Zenodo archival snapshot (`10.5281/zenodo.24096219`).
- Linear-time $O(n)$ incremental pushdown transducer for JSON (including nested escaped tool-call arguments), 14 Mermaid diagram dialects, HTML5/CSS/JS sandboxes, and cardinality-bounded visual layout partitioning.
