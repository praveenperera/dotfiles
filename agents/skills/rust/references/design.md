# Rust design

## Make the decision explicit

Parse external data into domain types once. Put the invariant in the constructor or transition that owns it. Keep fields private when a write could bypass the check. Use an enum when only some states have data. For example, `Pending` and `Complete(Receipt)` remove the need to coordinate a flag and an optional receipt.

Choose the return type by looking at the next caller.

- Give ordinary alternatives a name. A missing object and a forbidden read can require different responses. Preserve the distinction through the adapter. Never recover it by searching a message.
- Return `Result<T, E>` for expected failures. Reuse a specific error type or use a small enum. Derive `thiserror::Error` when it saves boilerplate. Preserve the source. Use `#[from]` only when all failures of that type mean the same thing here. Map at the call site when opening the input and writing the output need different handling.
- Add context once the caller has decided whether to retry, refuse or recover. Follow the [shared reporting defaults](../../../instructions/common.md#rust). Keep an existing `anyhow` reporting path. Keep typed errors available to library callers.

## Keep I/O at the boundary

Pass a timestamp to an expiry check and a slice to a parser. For streaming output, accept a writer and test a failed write. Introduce a narrow trait when behavior varies across calls or implementations. Construct the real service at the application boundary. Give tests control over time, ordering and failures.

For restricted actions, require a permit with a private constructor and check its scope at the owner. A trait alone cannot prevent a callee from opening a socket. Use [project checks](projects.md#recurring-checks) for known bypasses.

## Own the lifetime

Borrow for the operation. Copy a small result if keeping a view would retain a large buffer. Reserve capacity from a trusted bound. Use shared ownership when multiple owners actually need the same lifetime. Keep a lock guard inside the smallest practical scope. Before holding one across an await, check which other task must make progress. For contention, see [locks and actors](../../cpu-perf/references/parallelism.md).

On Rust 1.101 or later, consider [`SyncView<T>`](https://doc.rust-lang.org/std/sync/struct.SyncView.html) when a shared struct has a field that is not `Sync` and only the owner needs to use it. For example, threads can read an inbox name through `&Inbox`, while receiving a message requires `&mut Inbox`. If shared readers also need the field, use a different design.

Give spawned work an owner. Use scoped threads for borrowed work. For async tasks, state who cancels them and who waits for completion after an error. Dropping a Tokio join handle detaches the task. If flushing or committing can fail, expose a fallible finish operation. Keep cleanup on early returns.
