# Data layout and collections

- If records refer to an input that stays alive, try borrowed slices or offsets. Check whether retaining a large input for a few slices costs more than copying survivors.
- Reserve from a reliable bound. Cap estimates derived from untrusted input. Reuse capacity with clear and resize. Watch for a single large request that leaves every worker holding excess memory.
- For many owned short strings, measure the byte-length distribution and compare String with CompactString. Check inline capacity on the actual target. Test both short and long inputs, including the cost of moving the collection.
- When counting repeated keys, compare borrowed lookup followed by allocation on misses with an owned entry per row. Measure key cardinality and hit rate. Keep the standard randomized hasher for untrusted keys. For trusted keys, compare aHash (`AHashMap` or `AHashSet`) with the current hasher on the same input.
- Inspect element size and padding with size_of. Separate hot fields when a loop reads only a few fields per item. Use contiguous storage and indices where identity stays stable. Recheck order, deletion and stale-index behavior.
- After a profile names a hot Rust function, `cargo bloodlust facts -p <package> --lib --function <path>` lists the allocations and buffer copies it can reach, with file and line. Use `--bin <name>` for an executable. It needs the [Bloodlust checker](https://github.com/praveenperera/bloodlust/blob/master/docs/cli.md#facts) 0.5 or later and no source changes. Counts are upper bounds and can be unknown. It does not measure time, so confirm that a listed site matters in the profile before changing it.

See [memory measurements](memory.md) when allocation counts, RSS and runtime disagree.
