# `polyglot-stream-heal` (JavaScript / TypeScript WebAssembly, `npm`)

**Ultra-fast $6.3\,\mu\text{s}$ incremental $O(n)$ streaming JSON repair, 14-dialect Mermaid diagram healer, and HTML5 sandbox balancer for LLM token streams (WebAssembly + TypeScript alternative to `partial-json` and `jsonrepair`).**

[![npm](https://img.shields.io/npm/v/polyglot-stream-heal.svg)](https://www.npmjs.com/package/polyglot-stream-heal)
[![PyPI](https://img.shields.io/pypi/v/polyglot-stream-heal.svg)](https://pypi.org/project/polyglot-stream-heal/)
[![Crates.io](https://img.shields.io/crates/v/polyglot-stream-heal.svg)](https://crates.io/crates/polyglot-stream-heal)

- **Author:** **David Charles Michael** (`davidchar@gmail.com` | [ORCID: `0009-0007-8679-6941`](https://orcid.org/0009-0007-8679-6941))
- **License:** MIT
- **Zero-Dependency WebAssembly (`185 KB` `.wasm`, `87 KB` gzipped):** Compiled from Rust via `wasm-bindgen` with full TypeScript `.d.ts` type declarations and zero `preinstall`/`postinstall` scripts (100% compliant with strict npm v12 install-time security). Designed for Next.js, Vercel AI SDK, LangChain.js, Edge Workers, and browser streaming UIs.

---

## What's New in `v1.1.0`: Frontier LLM SSE Stream Extraction

Feed raw Server-Sent Event lines directly from **OpenAI Chat Completions** (+ `vLLM`/`SGLang`/`Ollama`), **OpenAI Responses API**, **Anthropic Messages API** (auto-skipping `thinking_delta`), and **Google Gemini `alt=sse`** (auto-skipping `thought: true`):

```ts
import { WasmTransducer } from "polyglot-stream-heal";

const tx = new WasmTransducer();
// 1. OpenAI Chat Completions (and vLLM / SGLang / LiteLLM / Ollama)
tx.pushSseLine('data: {"choices":[{"delta":{"content":"```json\\n{\\"openai\\":true,"}}]}');
// 2. OpenAI Responses API
tx.pushSseLine('data: {"type":"response.output_text.delta","delta":"\\"responses\\":true,"}');
// 3. Anthropic Messages API (thinking_delta is skipped automatically)
tx.pushSseLine('data: {"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"hidden"}}');
tx.pushSseLine('data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"\\"anthropic\\":true,"}}');
// 4. Google Gemini alt=sse (thought:true parts are skipped automatically)
tx.pushSseLine('data: {"candidates":[{"content":{"parts":[{"thought":true,"text":"skip"},{"text":"\\"gemini\\":[1,2"}]}}]}');
tx.pushSseLine("data: [DONE]");
console.log(tx.snapshotMarkdown());
tx.free();
```

---

## 1. Installation

```bash
npm install polyglot-stream-heal
```

---

## 2. How to Implement & Verified Output

### Runnable Code Snippet (`node examples/demo_node.mjs`)

```javascript
import { WasmTransducer, healHtml, healJson, healMermaid } from 'polyglot-stream-heal';

console.log('=== 1. Incremental SSE Chunk Healing (WebAssembly / npm) ===');
const transducer = new WasmTransducer(4, 10, true);
const sseChunks = [
  '```dynamic_visual\n{"title":"Wide Latency Matrix",',
  '"columns":["Engine","C1","C2","C3","C4","C5","C6"],',
  '"rows":[["HM-PDT","1.1","1.2","1.3","1.4","1.5","1.6"]]',
];
for (const chunk of sseChunks) {
  transducer.pushChunk(chunk);
}
const active = JSON.parse(transducer.snapshotActiveJson());
console.log('Modality       :', active.modality);
console.log('Was Partitioned:', active.was_partitioned);
console.log('Healed Payload :', active.content);
transducer.free();

console.log('\n=== 2. Truncated HTML5 / Script Boundary Healing ===');
const rawHtml = '<div class="widget"><script>function calc(x) { const s = "live_value';
console.log('Input :', rawHtml);
console.log('Healed:', healHtml(rawHtml));
```

### Exact Verified Output (`examples/VERIFIED_OUTPUT.txt`)

```text
=== 1. Incremental SSE Chunk Healing (WebAssembly / npm) ===
Modality       : dynamic_visual
Was Partitioned: true
Healed Payload : {"layout":"adaptive_vertical_stack","partitioned":true,"sections":[{"columns":["Engine","C1","C2","C3"],"partitionIndex":1,"partitionTotal":2,"rows":[["HM-PDT","1.1","1.2","1.3"]],"title":"Wide Latency Matrix (Part 1/2)"},{"columns":["Engine","C4","C5","C6"],"partitionIndex":2,"partitionTotal":2,"rows":[["HM-PDT","1.4","1.5","1.6"]],"title":"Wide Latency Matrix (Part 2/2)"}]}

=== 2. Truncated HTML5 / Script Boundary Healing ===
Input : <div class="widget"><script>function calc(x) { const s = "live_value
Healed: <div class="widget"><script>function calc(x) { const s = "live_value"}
</script></div>
```
