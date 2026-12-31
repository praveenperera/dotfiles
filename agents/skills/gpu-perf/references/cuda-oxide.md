# cuda-oxide watch-outs

Checked [upstream source](https://github.com/NVIDIA/cuda-rust/tree/8a1eb30c5709788223b739b84f68194a0924ca37/cuda-oxide) at `8a1eb30c5` on 2026-12-31. The API and compiler changes below come from source and upstream tests. Recheck PTX, SASS, parity and timings when moving a project to this pin.

**Earlier measurements** cover elementwise, norm, 2D and 3D conv, flash-attention, small-M `mma`, DTW, relaxed block and device `u32` atomics (histograms) and side kernels on an RTX 5090 (sm_120) at `8d8254869`. Moving to `f35d6ccc2` gave identical inkrs SASS on sm_80 and sm_120. That comparison excluded sam3rs and tla. The sm_80 tier has run on A100, A10, L4 and 4090, and inkrs's sm_75 tier on T4. We haven't exercised grid-wide reductions, cooperative launches, TMA, `wgmma`, FP8 or clusters locally.

## Setup

The pin and crate layout are in [Kernels](kernels.md).

- **Moving the pin is a codegen change, even with no source change.** Rebuild at both pins, run `sass_mix.sh` over every kernel, and time any kernel whose registers moved. Explain any speed move over a few percent before accepting it, and diff outputs per layer when they drift: the fork-to-upstream move changed inkrs maps by up to 1/255 with every gate passing, and moved tla kernels by −41% to +35%, all unexplained. Tag every results file with the pin it ran at, and keep the old pin reachable (a tag) until every consumer has moved. Budget about half a day per project plus queue time.
- The backend cache in `$CARGO_HOME/cuda-oxide/` has one slot, rebuilt whenever a project's `cuda-device` resolves to another commit, hence the project-owned `CARGO_HOME`.
- `cargo oxide build` rebuilds a missing or stale backend, so build scripts needn't call `setup`. `setup` always rebuilds, and refuses when `CUDA_OXIDE_BACKEND` or `.cargo/cuda-oxide.toml` pins the backend. `build` rewrites the PTX every run only when the crate root is `src/lib.rs` or `src/main.rs`; otherwise check the PTX timestamp.
- **Pin the toolchain's own llc.** Set `CUDA_OXIDE_LLC=$(rustc +T --print sysroot)/lib/rustlib/<host>/bin/llc` and check it is executable. An explicit override wins even if broken. With it unset, the compiler probes the sysroot, then `llc-23`, `llc-22`, `llc-21` on PATH. Another llc can change codegen and speed. Keep the pinned toolchain out of rustup cleanup and restore components with `rustup component add rust-src rustc-dev llvm-tools --toolchain T`.
- Include effective compiler flags and environment overrides in the PTX hash. A `[target.<triple>]` section in `.cargo/cuda-oxide.toml` can add `extra-rustflags` to the common flags. Keep short pointers for normal kernels. `short-pointers = false` (`CUDA_OXIDE_NO_SHORT_PTR=1`) selects 64-bit pointers in all address spaces on the LLVM PTX route only.
- Host `cargo check` of the kernel crate needs `RUSTC_BOOTSTRAP=1`, the project's `CARGO_HOME` and `+<toolchain>`.
- Check the emitted PTX `.version` and `.target` against each tier's driver budget. The architecture floor (7.0 for sm_80, 8.7 for sm_120) can rise with the intrinsics used.

## Speed traps

- **Use plain `#[inline(always)]` for hot generic helpers.** Generic `#[device]` inserts a compiler boundary whose inline hint gets dropped. LLVM can leave a large body as a `.func` with generic pointer loads (`LD` instead of `LDS`/`LDG`). See [loop controls](#loop-controls) for plain helpers.
- **For an unexplained `.func` or frame, look for `alloca` outside LLVM's entry block.** LLVM treats it as dynamic, which can block inlining and register promotion. The backend hoists eligible fixed-size slots, including those from borrowing a local inside a loop. Check the lowered IR before rewriting the borrow.
- **Use a counted loop over views, not `Zip` over a slice and a view iterator**, which has two exits and stays rolled. `zip_exact` is fine.
- **Don't return `Option<(struct, views...)>` from an inline helper**; the payload goes to the stack. Return a plain tuple and `unreachable_unchecked()` past one up-front check.
- **Check register arrays for `.local` after every pin change.** The [automatic unroller](https://github.com/NVIDIA/cuda-rust/blob/8a1eb30c5709788223b739b84f68194a0924ca37/cuda-oxide/crates/mir-transforms/src/auto_unroll.rs) targets unannotated constant-trip loops indexing a local numeric array of at most 512 B. It must resolve every index to a constant without pointer escapes or volatile accesses. Limits are 64 copies (including nested trip products) and 4,096 cloned operations. It silently skips ineligible loops. Check `ptxas -v` for a frame, then try explicit `#[unroll]` or array constructors. To isolate a register or spill regression, compare with `#[nounroll]` on one loop or `CUDA_OXIDE_NO_AUTO_UNROLL=1` for the build.
- **LLVM can hoist loop-invariant loads, or merge a later pass's reloads into an earlier pass, until a kernel hits 255 registers and spills** (inkrs `stem1_stats`: 1088 B of spill; `depth_pool`: 440 B frame). Load with `read_volatile` where the value is cheap to reload, or hold it packed (fp16 pairs); in ptxas `-v`, 255 registers is the tell. Prefetching `mma` fragments can do the same: it roughly doubled registers in inkrs's convs and halved occupancy.
- **Avoid 64-bit `/` and `%`** (`i64` and every runtime `usize`); they compile to a SASS `CALL`. Use 32-bit coordinates (`thread::index_1d_u32`, `element_thread32`, `#[launch_contract(coordinates = u32)]`), shifts or constant divisors. In block-per-row kernels pass the row length as a param, not `x.len() / gridDim.x`.
- **Panic checks compile to traps.** `clamp` asserts min ≤ max and `/` checks for zero, even with bounds known safe. Use `max` then `min`, and divide by `x.max(1)`. A thread-dependent trap marks the warp divergent, so ptxas wraps every later shuffle and `mma` in WARPSYNC; in warp-cooperative kernels check once with a block-uniform condition and index unchecked after.
- **Bounds-checked `slice[i]` in a loop can stop unrolling** and costs registers. Read through `MatrixView32`/`RowView32`, whose `get(i)` checks once.
- **Fold block-uniform checks before the first load into one non-short-circuit condition** (`a & b & c`, one `return`) and read through a row pointer it covers. `ld.global.nc` and `get(c).unwrap_or(0.0)` cost nothing.
- **`f64::max`/`min`, `libm::fmax`/`fmin`, and `f32` on the libNVVM route compile to compare + select.** On the default route `f32::max`/`min` and `warp::reduce_max_f32` are one instruction.
- **`DisjointSlice` turns a scatter into a gather that can read strided.** For a transpose, keep the scatter through `as_mut_ptr()` with a SAFETY comment, or use a shared-memory tiled transpose.
- **With llc-21 only:** a pointer merged with null through `if`/`select` turns loads generic (keep optional inputs as empty slices and test `is_empty()`), and `for x in arr` by value keeps the array on the stack.
- **Normalize generated names before comparing PTX.** By default, shared statics and device globals take a symbol hash and `const` globals a content hash. Labels, `// @<name>` comments and keyless `__shared_mem_<n>` can move. Compare with `PW/ops/sam3rs/hill-climb/ptx_same.py`. If a kernel must stay byte-identical, isolate its helpers and diff its raw PTX. Give each `SharedArray` or `Barrier` its own top-level static. Nesting them in a static tuple, struct or array is refused.
- **A shared address built from a power-of-two-strided loop counter plus a constant can reach ptxas as `k | C`**, which costs a `LOP3` and a register instead of an immediate offset (sam3 `flash_attn_f32_d64`: 2 V-tile loads per unrolled step). A fixed aligned base plus a constant folds fine. Change it only when a measurement says so: an opaque `mov` on the counter removed both `LOP3`s but added 40 SASS instructions to that kernel. To find it, look for `or.b32 %r, <imm>` feeding a `ld.shared`/`st.shared` address in the PTX, then `LOP3.LUT Rx, Ry, <imm>` before `LDS [...Rx...]` in the SASS.
- **`cvt.rna.tf32.f32` costs 3 instructions per value on sm_120**, the same as nvcc.
- **For `ldmatrix`, use `ldmatrix_*_shared_u32` with a per-lane u32 address computed once**; the runtime-stride usize form costs extra setup instructions and registers.
- **Special-register reads must stay `convergent`.** Without it LLVM merges `tid.x` reads and hoists dependent addresses, costing registers and speed in flash kernels. If a pin drops blanket `convergent`, time the flash kernels against the previous build.
- **Under one wave, ptxas can save registers for occupancy the grid never uses** and serialize loads to fit. When a latency-bound grid is under a wave at every deployed shape, try `#[launch_bounds(128, 1)]` (`.minnctapersm 1`) or `.maxnreg`; above a wave, time it. Diagnose from SASS scoreboard waits, not load counts.

## Correctness traps

- **Choose BF16 rounding explicitly.** `Bf16::from_f32`, `Bf16x2::from_f32_pair` and `convert::f32_pair_to_packed_bf16` truncate. A NaN can become infinity. For nearest-even use `Bf16::from_f32_rne` on host or device, or `Bf16x2::from_f32_pair_rne(lo, hi)` (`cvt_bf16x2_f32`) on sm_80+ devices. The first lane occupies the low bits.
- **Keep each unchecked read inside the branch that proves it.** `x.unwrap_or(unsafe { *w.get_unchecked(c) })`, or a `let` above `if w.is_empty()`, is UB on a short slice.
- **Take the index before the output witness, and the read after it**: `let i = t.get() as usize`, then the witness, then the read. Reading first runs on tail threads and traps.
- **Reproduce the launch contract on a cudarc or driver API host.** Check block and cluster shapes, domain, grid coverage for `writes_all_elems` and every `requires` relation with checked `u64` arithmetic. With `coordinates = u32`, check `grid_axis * block_axis <= 2^32` independently for each axis. Pass the element count after every slice pointer.
- A `const` reference or promoted borrow is a read-only global: a device fn may return it, but only read through a `*mut` cast from it.
- A const, table or static holding a pointer to shared memory (`SharedArray`, `Barrier`) is refused; pass shared pointers as arguments or build the value at run time. A shared pointer stored through a generic place is widened to generic.
- **Use `DeviceAtomicU64` (Relaxed, Acquire at `.gpu` scope), not hand-written `ld`/`st.relaxed`.** A hand-rolled 128-bit load observing 64-bit stores is a data race under the PTX memory model: a load must cover exactly the bytes of the store it observes.
- **A kernel that appends to a cache it reads in the same launch** must read the new keys from the source rows, never from the cache.
- **Drain TMA stores before reusing shared memory.** `cp_async_bulk_wait_group_read(1)` can leave the newest committed group reading its source. At a short tail with no newer group, use `cp_async_bulk_wait_group_read(0)` before reuse. Test partial tiles and short K (see [upstream #1927](https://github.com/NVIDIA/cuda-rust/pull/1927)).

## Loop controls

- In `#[kernel]` and `#[device]` bodies use `#[unroll]` for full unrolling and `#[unroll(N)]` for a factor of 2–1,024. Generic policies work on stable, including `#[unroll(P::UNROLL)]` and `#[launch_bounds(P::MAX_THREADS, P::MIN_BLOCKS)]`.
- **Migrate direct markers when moving from `f35d6ccc2`.** In a plain helper or `macro_rules!` expansion, start the loop body with `cuda_device::thread::__unroll_config(0)` for full unrolling or pass a constant `u32` factor. Replace the old `__unroll_config::<N>()` and `__launch_bounds_config::<MAX, MIN>()` forms with `__unroll_config(N)` and `__launch_bounds_config(MAX, MIN)`. In shared host code without `cuda_device`, use a per-crate marker macro that expands to nothing on the host.
- Full unrolling needs a known trip count. If the start depends on an outer loop, count over `0..N` and compute `kk = c0 + i`. Partial unrolling accepts a runtime start, a fixed bound, a `<` or `<=` test and a positive constant or loop-invariant step such as `blockDim_x()`. A `break` prevents partial unrolling.
- Each explicit request is limited to 1,024 copies, 8,192 cloned basic blocks and 65,536 cloned operations. Inner loops expand first. If the outer loop stays rolled with a warning, split it or reduce the factor and check for `.local`.

## API gaps and limits

- **Use `float` scalar arithmetic directly on sm_75.** [#1907](https://github.com/NVIDIA/cuda-rust/pull/1907) admits `add_rn_f32`, `mul_rn_f32`, `fma_rn_f32` and explicit-rounding divides. Drop their `ptx_asm!` shim when upgrading. Keep the sm_75 alternatives for `cvt_f16x2_f32` and `mma_m16n8k16_f32_f16` (both sm_80+). Use two `cvt.rn.f16.f32` conversions and two `mma_m16n8k8_f32_f16` instructions respectively. Check `cuda-oxide/intrinsics/generated-reference.md` for each operation's PTX and SM floors.
- `cp_async_wait_group` needs a literal count; `match` over the const param.
- Generic kernels export `_TID_` hash names. Wrap const-generic kernels in non-generic `#[kernel]`s for a stable driver lookup. `#[device(export)]` and `#[device(export_name = "...")]` retain a concrete `.visible .func` for external device callers. Host launches require a PTX `.entry`.
- For stable host-visible symbols use `#[constant(export_name = "...")]` inside `#[cuda_module]` or `#[unsafe(export_name = "...")]` on a device global. Keep explicit names unique when comparing or linking modules.
- A `&mut dyn FnMut` helper compiles to an indirect call. Use a macro.
- `ThreadIndex32` is consumed by the output access. Take a fresh witness from `thread::index_1d_u32(lc)` for each `DisjointSlice`, or write one combined buffer.
- For block-owned rows, try a [verified](#lean-verification-preview) `&mut [T]` with disjoint writes. If you need `DisjointSlice::get_unchecked_mut`, document the invariant at the access and [prove row ownership before shipping](#formal-verification). Taking one buffer as both `&[T]` and `DisjointSlice<T>` is UB. For in-place kernels pass just the `DisjointSlice` and read through its raw pointer.
- Wide loads and stores come from alignment, not asm: `vector::F32x4` (or a `repr(C, align(16))` type) in a slice, `DisjointSlice` or `SharedArray`, or `vector::as_vectors`. Reading only some lanes narrows the load.
- Use `cuda_device::bf16::Bf16` and `cuda_device::bf16x2::Bf16x2` for typed BF16 slices. They wrap `u16` and `u32`. Packed `.fma()` needs sm_80+, while `.add()`, `.sub()` and `.mul()` need sm_90+. The `f16` and `f16x2` intrinsics still carry `u16` and `u32` bits.
- No `static mut SharedArray` in generic fns (E0401): declare tiles per kernel and pass pointers, or use `DynamicSharedArray`. No `[T; D / 16]` in generics: pass the derived length as another const param.
- Math: use `float::fma_rn_f32` or `a * b + c` (contracts to `fma.rn`), not `f32::mul_add`. `libm::erff`, `sqrtf` and 120 other libm exports lower to libdevice. libm has no rsqrt: use `float::rsqrt_approx_f32`, or declare `extern "C" fn __nv_rsqrtf` to match nvcc's `rsqrtf`. `__CUDA_FTZ` reflects to non-FTZ, nvcc's default.
- Optional output: a `#[device]` helper takes `Option<DisjointSlice<T>>` (or `Option<&mut DisjointSlice<T>>`) and gets `None`. There is no safe empty `DisjointSlice`; `unsafe { DisjointSlice::from_mut_slice(&mut []) }` with a SAFETY note is sound. An associated `const` struct holding `&[T]` fails codegen; build it in an `#[inline(always)] fn` with inline `&[]`.
- `launch_contract(block = ...)` emits `.reqntid` only, since ptxas forbids it with `.maxntid`.
- **Use warp `mma.sync` on SM 12x.** `cuda_device::wmma` has `mma_m16n8k16_f32_bf16`, `_f32_f16`, `_f16_f16`, `mma_m16n8k8_f32_tf32`, `mma_m16n8k4_f32_tf32`, `ldmatrix_*` and the `mma_frag` layout helpers. Search `generated/` before writing `ptx_asm!` (up to 256 inputs). The datacenter Blackwell `tcgen05`/TMEM examples don't apply to the RTX 5090. For TF32, `ldmatrix_x4_shared_u32` over FP32 rows (stride D + 4 words) gives the m16n8k8 A/B fragment, and the S accumulator serves as the P @ V A fragment as `{s0, s2, s1, s3}`.
- A host launching slice-ABI kernels should check its arguments against each `.entry` param list parsed from the loaded PTX, once per kernel. Don't probe `cuFuncGetParamInfo` past the last param (compute-sanitizer flags it); `cuFuncGetParamCount` needs CUDA 13.2.
- `#[kernel] pub unsafe fn` with raw pointers and scalars exports a C-like entry, so hosts written for CUDA C++ kernels need no launch changes.

## Formal verification

**Always try cuda-oxide's built-in [`#[verify(...)]`](#lean-verification-preview) on new and modified kernels.** Keep supported checks. Investigate failed proofs to distinguish a kernel bug or missing launch check from a verifier limitation.

- **During exploration**, record uncovered risks. You can defer external proofs until benchmarks show the design is worth keeping. Fix known bugs before relying on results.
- **Before shipping**, use external formal verification for significant correctness risks the built-in checks leave open. Prioritize unchecked indexing and pointer arithmetic, shared-memory reuse, barriers, atomic ordering and complex tile ownership. A simple elementwise kernel with proven bounds and disjoint writes usually needs no separate model.
- **For floating-point accuracy**, compare against the audited reference across representative and extreme inputs. Always run parity tests and Compute Sanitizer through the GPU queue, even when all proofs pass.

Choose the tool that matches the remaining risk.

| What to establish | How to check it |
| --- | --- |
| Threads agree on barriers, producers finish before consumers read, or a tile is safe to reuse | Model the protocol in TLA+ and use **WarpSpec** to explore interleavings. State the thread count, buffer sizes and memory-ordering assumptions. |
| Index and stride arithmetic stays in bounds without overflow for a bounded input range | Run **Kani** on the Rust helper used by the kernel or launcher. Include tail tiles and maximum legal sizes. |
| Rust loops preserve bounds, ownership and memory safety across iterations | Use **Verus** to prove the helper's preconditions, loop invariants and postconditions. |
| An algorithm satisfies its mathematical specification for arbitrary sizes | Use **Lean** to prove the general result, such as a tiling covering each output exactly once. |

Record each proof's property, assumptions, bounds and result in the [decision log](recording.md). For a separate model, explain how its steps map to the implementation. Report any remaining gaps, why they remain and what evidence covers them. Flag unresolved significant risks as release blockers.

### Lean verification (preview)

Within the [supported subset](https://github.com/NVIDIA/cuda-rust/blob/8a1eb30c5709788223b739b84f68194a0924ca37/cuda-oxide/cuda-oxide-book/gpu-safety/verified-kernels.md), Lean proves the requested safety properties before loop unrolling. The compiler can erase proven bounds checks. Floating-point results, the host launch, translation to Lean and subsequent code generation remain outside the proof. Include racecheck and synccheck in the sanitizer runs.

- Give `#[launch_contract]` an exact block and domain 1 or 2, with unused dimensions set to 1. All six comparisons over slice lengths, unsigned scalars, literals and `+`, `-`, `*` reach Lean. The host must enforce those assumptions on every launch.
- **Prove the index you use.** Upstream's `examples/safe_vecadd` proves `x[4 * i + 3]` under `i < out.len()` and `requires = (x.len() >= 4 * out.len())`. For 1D launches, add `writes_all_elems(out)` to prove complete output coverage.
- For a 2D `out: &mut [T]`, require `rows * cols <= out.len()`, guard `row < rows && col < cols`, and use `#[verify(no_oob_idx(out), disjoint_writes(out))]` for `out[row * cols + col]`. See [both layouts](https://github.com/NVIDIA/cuda-rust/blob/8a1eb30c5709788223b739b84f68194a0924ca37/cuda-oxide/crates/cuda-macros/tests/pass/verified_2d_runtime_stride.rs). Check grid coverage and tail writes separately. [`writes_all_elems` requires domain 1](https://github.com/NVIDIA/cuda-rust/blob/8a1eb30c5709788223b739b84f68194a0924ca37/cuda-oxide/crates/lean-exporter/src/spec.rs#L712-L719).
- **Pair shared `no_data_race(TILE)` with `uniform_barriers`.** Early returns before barriers must be provably block-uniform. The verifier now checks divergent loop bounds, explores both arms of unknown branches and tracks verified slice pointers. Manual `unsafe` blocks are rejected. See `examples/safe_warp_reduce` for strided reads and `examples/safe_atomics` for warp votes and scoped atomics.
- Pure NVVM scalar and packed math can flow through a proof as opaque values. Unsupported operations and pointer escapes fail the build. `crates/lean-exporter/src/translate/program.rs` has no apparent lowering for `blockIdx.z`, `ldmatrix` or inline PTX. Keep complex global reads behind `MatrixView32` when only proving shared tiles.
- **Build on the CPU with elan and Lake available.** The runner calls `lake build` automatically when the compiled `oxide-proofs-preview` modules are missing or stale. Include the proof sources and `lean-toolchain` (Lean 4.33.1) in the PTX hash. Use `--lineinfo` for profiling. `--device-debug` skips the SSA promotion required for verification.
- To inspect the model, run `cargo oxide lean-export --function <kernel>` in a standalone crate or `cargo oxide lean-export safe_vecadd --function gather_quad_last` in the upstream workspace. Export alone skips proof checking. Run a fresh `cargo oxide build` with `CUDA_OXIDE_NO_LEAN_CACHE=1` to bypass proof reuse. Read the failing clause, parameter and `omega` variable legend.

**Measure retrofits.** At `f35d6ccc2`, verified `vecadd` had 0 traps and 48 PTX lines versus 2 and 62 on sm_80 and sm_120. Only one of four inkrs kernels verified (`in_partial`), after four rewrites. It gained two traps and 20–30% more SASS with no speed change on the RTX 5090. Those results predate the expanded prover.

## Checks on every build

- `~/.agents/skills/gpu-perf/scripts/sass_mix.sh REF.ptx NEW.ptx [ARCH] [KERNEL...]` (CPU only): calls left in each PTX, then per kernel the registers, stack, spills, SASS instruction count and trap opcodes (generic `LD`, `FSETP`+`FSEL`, `LDL`/`STL`). With no kernels, every kernel whose registers or spills changed.
- `~/.agents/skills/gpu-perf/scripts/nsys_kernel_diff.py CTL.sqlite[,...] EXP.sqlite[,...] [N]`: per-kernel GPU time of two builds from nsys SQLite exports, both profiled through the queue with the same command, interleaved.
- No `call` in the PTX; fail the build on one. Check PTX, not SASS: ptxas adds SASS `CALL`s for the IEEE f32 division slow path (`1/x`, `x/n`) even when everything is inlined. Other SASS `CALL`s are real: integer divides or divergent-shuffle fallbacks.
- ptxas `-v`: fail the build on any frame or spill not on a committed allowlist that gives its reason (a 32-byte frame with `sinf`/`cosf` is libdevice's slow path, as with nvcc). Reading the log isn't enough: inkrs shipped a 192 B frame and an 8 B spill nobody explained.
- Build every tier on every branch, not only after merge, and fail on tier-gated intrinsics (above) used outside the tier shim; inkrs's sm_75 tier broke three times this way.
- Generate the compute-sanitizer coverage list from each tier's `.entry` list, so a new kernel can't skip it.
- A refactor with byte-identical PTX is safe; diff it. When porting or changing codegen, compare SASS opcode counts per kernel, and run an nsys per-kernel diff plus an A/B in every precision mode: parity and sanitizers miss speed regressions.
