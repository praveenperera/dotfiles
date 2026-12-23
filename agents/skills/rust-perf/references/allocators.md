# Allocators

## New executables

In the binary crate, use `cargo add mimalloc` and declare the allocator once at crate scope. For workspaces, select the application package. Check that no linked crate already declares a global allocator.

```rust
use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;
```

Check target support and existing features before changing the build. Leave libraries allocator-neutral. Verify the final executable on the deployment target. For a performance comparison, record the resolved wrapper and native versions, compiler flags and huge-page settings. Check `cargo tree -i libmimalloc-sys` and the bundled header or runtime version. The Rust package version can differ from the C version. Keep defaults unless the target workload supports a change.

## Selective allocation

[Allocator](https://doc.rust-lang.org/std/alloc/trait.Allocator.html) is stable since Rust 1.100. Use a collection-specific allocator when temporary and retained objects need different policies. This safe example uses the system allocator for one buffer even when the executable defaults to mimalloc.

```rust
use std::alloc::System;

let mut scratch = Vec::<u8, _>::with_capacity_in(4096, System);
scratch.resize(4096, 0);
let result = Box::new_in(42_u64, System);
```

On 1.100.1, use `Vec::new_in`, `Vec::with_capacity_in` or `Box::new_in`. Check newer releases for other types. The probes for allocator constructors on HashMap, VecDeque, BTreeMap, Arc and Rc failed on 1.100.1. String has no allocator parameter there. Pass slices to readers so they can accept any vector allocator. Use explicit construction and extend when collect cannot infer a custom allocator.

Try clearing reusable buffers before introducing a pool. A region cannot be recycled while any allocation in it lives. Measure live bytes, peak RSS, retained memory per worker and long-lived outliers. Keep escaping results on the ordinary heap or measure copying them out. Test mixed lifetimes, thread exit and cross-thread frees.

Prefer a reviewed implementation. An unsafe allocator must handle alignment, zero-sized layouts, growth, failure and deallocation with the correct owner. GlobalAlloc and Allocator differ on zero-size requests. Never expose uninitialized bytes as an initialized slice. Check for overlap and dirty reuse and run Miri on supported paths. Record what the tests skip.
