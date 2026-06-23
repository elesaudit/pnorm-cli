# pnorm-cli

Lexical path normaliser. Collapses `.` and `..` segments and repeated
separators without touching the filesystem.

```
cargo run --quiet -- ./a/../b//c
```
