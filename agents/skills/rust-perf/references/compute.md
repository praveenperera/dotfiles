# Loops and workers

Start with a single-worker release profile. Remove repeated work across adjacent items. Try slices, zip and chunks_exact before manual indexing. Handle remainders and test empty, odd and boundary lengths. Prove overflow bounds before changing arithmetic. Preserve required floating-point precision and reproducibility.

Inspect the hot function in the actual release binary. Check for vector instructions, bounds checks and calls per item. Compare portable and host-specific builds separately. Keep a portable path when distributing binaries. Use runtime feature detection before calling a specialized target-feature function. See [CPU code generation](../../cpu-perf/references/compute.md).

For Rayon, compare one worker, the deployment count and a smaller pool. Batch work so useful time exceeds scheduling cost. Prefer private accumulators and a final reduction. In packed arrays, two workers can own different bits in the same word. Partition by whole words or synchronize boundary writes. Check false sharing and memory bandwidth before adding workers. Keep a direct serial path only when it pays for itself. See [parallel measurements](../../cpu-perf/references/parallelism.md).
