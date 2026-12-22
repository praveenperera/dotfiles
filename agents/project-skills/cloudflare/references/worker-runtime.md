# Choosing a Worker runtime

### Choose the Worker Runtime

Inspect the existing language, explicit user request, required dependencies, and current binding
support before selecting a runtime.

| Project requirement | Runtime choice |
|---------------------|----------------|
| Existing Rust Worker or explicitly requested Rust | Use the official `cloudflare/workers-rs` SDK and keep the Worker runtime in Rust |
| Cloudflare Agents SDK or JavaScript ecosystem dependencies dominate | Use TypeScript |
| Required API has a current workers-rs binding | Prefer Rust when Rust is already selected; do not add TypeScript only because the binding crosses Wasm FFI |
| Required API is absent or materially incomplete in workers-rs | Choose TypeScript or isolate the unsupported boundary in a narrow JavaScript/TypeScript adapter |
| No language constraint | Compare the actual dependency and binding requirements in current source and docs, then choose the smallest supported architecture |

Read [workers-rs](workers-rs/README.md) for Rust setup and examples. A Rust Worker
uses generated JavaScript bootstrap code and `wasm-bindgen`/`worker-sys` FFI to call runtime APIs.
That implementation detail does not require application TypeScript. Treat a JavaScript or
TypeScript adapter as an application boundary only when a required API or dependency justifies it.

Keep domain and unit tests in Rust where practical. Runtime integration tests for Rust Workers
usually build the Wasm Worker and use a JavaScript or TypeScript Miniflare harness; the harness
language does not change the application runtime choice.
