# pnorm-cli

A lexical path normaliser. It collapses `.` and `..` segments, squeezes
repeated separators, and reports any input whose `..` segments climb above
the starting point. No filesystem access happens: the result is a pure string
rewrite, which makes it usable as a pre-flight check before a path reaches an
open call.

```
cargo run --quiet -- ./a/../b//c
# b/c
```

Paths come from argv, or one per line from standard input when no argument is
given. `--json` emits one object per path instead. Exit status is 0 for clean
input, 1 when a traversal attempt was reported, and 2 for a usage error.

Tests: `cargo test`

`normalize::is_within(root, candidate)` applies the same rewrite to both
sides and answers whether the candidate stays under the root.
