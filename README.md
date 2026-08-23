# fmode-reporter

Report and normalize Unix permission bits. `fmode` accepts octal modes and
symbolic expressions, prints the canonical octal and `rwx` forms, and flags
bits that usually deserve a second look.

```
cargo run -- 0755
cargo run -- u=rwx,go=rx --base 0644 --check
cargo run -- 4755 --json
```

Exit codes: `0` clean, `1` warnings present with `--check`, `2` bad input.
Tests run with `cargo test`.
