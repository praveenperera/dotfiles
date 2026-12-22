# Blood 0.0.19 recipes

## JSON command

Run `blood new tally`, enter `tally` and replace `main.blood` with this example. It parses input once and rejects arrays that contain non-strings.

```blood
namespace tally

/// Counts entries in a JSON array of strings
pub fn count(text: str) -> u64 fails { std.json.Bad } {
    let items: Vec<str> = std.json.decode<Vec<str>>(text)?
    items.len()
}

pub fn main() -> u8 needs { std.sys.Env, std.sys.Stdio } fails { std.sys.IoError, std.json.Bad } {
    let args = std.os.args()
    if args.len() != 1 {
        std.sys.Stdio.eprintln("expected one JSON array")
        return 2
    }
    let total = count(args[0])?
    std.sys.Stdio.write_out("$total\n")?
    0
}

test "counts repeated values" {
    assert count("[\"a\",\"a\"]")? == 2
}
```

```sh
time blood build --dev -o tally
./tally '["one","two","three"]'
./tally '[0]'
```

Expect 3 and exit 0 for the first invocation. The second must reject the number and exit 1. Missing arguments must exit 2. For object records, use `@derive(std.Json)` with typed fields. See `blood guide std` and the graph auditor's `src/input.blood`.

## Other common tasks

| Task | Start here |
| --- | --- |
| Filter stdin, count logs or compare byte streams | See `share/skill/examples/filter.blood` and `blood guide bytes`. The example buffers input. For large files use a bounded reader and preserve incomplete records across chunks. |
| Read a file | `std.sys.Fs.read_text(path)?` checks UTF-8. Use `std.sys.Fs.read(path)?` for binary data. Propagate errors so an unreadable file cannot look empty. |
| Parse CSV or XML | Look up `csv.` or `xml.` in `share/skill/pkg.sig`. Follow `blood guide packages` and `blood pkg add PACKAGE` for dependencies. Review the requested capabilities and run `blood pkg lock`. Test quoted separators and malformed input. |
| Probe public endpoints or download several public files | Use `blood guide packages` for HTTP and `blood guide concurrency` for scoped tasks. Bound concurrency, response size and time. Check status codes. For a simple fetch, an existing client such as curl can handle TLS and Blood can process the saved response. |
| Build a CLI | `share/skill/examples/cli/main.blood` covers argument handling. Reserve stdout for results and stderr for errors. Check the exit status when a write fails. |

Blood 0.0.19 has unaudited TLS and cryptography. Keep credentials, sensitive inputs and security decisions out of Blood during the trial. Do not pass a private response to Blood just because another tool did the fetch.
