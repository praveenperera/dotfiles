# Functions, modules and imports

## Functions

### System Info
- `os()` - "linux", "macos", "windows"
- `arch()` - "x86_64", "aarch64"
- `num_cpus()` - CPU count

### Paths
- `justfile()` - path to current justfile
- `justfile_directory()` - dir containing justfile
- `invocation_directory()` - where just was called from
- `home_directory()` - user's home dir

### Strings
- `quote(s)` - shell-escape string
- `replace(s, from, to)` - replace substring
- `trim(s)` - remove whitespace
- `uppercase(s)` / `lowercase(s)`

### External
- `shell(cmd, args...)` - run shell command
- `env('VAR')` - get env var (errors if missing)
- `env('VAR', 'default')` - get env var with default

## Modules and Imports

```just
# Import another justfile (recipes merged)
import 'common.just'
import? 'optional.just'  # optional import

# Module (namespaced recipes)
mod deploy              # looks for deploy.just or deploy/mod.just
mod? tools 'ci.just'    # optional, custom path

# Call module recipe
# just deploy::production
# just deploy production  (subcommand style)
```
