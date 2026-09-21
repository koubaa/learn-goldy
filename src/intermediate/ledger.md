# Many schemes, one ledger

**Crate:** `tutorial14-ledger`

Goal: two schemes, one context, one parcel. Well-formedness is per scheme.
The **ledger** is the aggregate between them.

```rust
{{#include ../../code/tutorial14-ledger/src/main.rs:writer}}
```

```rust
{{#include ../../code/tutorial14-ledger/src/main.rs:reader}}
```

The writer overwrites the buffer with `7`. The reader scales by 10. You do
not insert a barrier. Same-context RAW is a GPU barrier (or equivalent);
cross-context RAW is a host wait. Goldy does not tell you which lever it
picked — clients must not assume.

Rules of thumb (see `goldy/tests/cross_submit_mock.rs`):

| Pair | Typical sync |
|------|----------------|
| Same-context read after write | Barrier, not wait |
| Two readers, no writer | None (RAR) |
| Write after read, same context | WAR prologue on the write |
| Cross-context RAW | Wait |

## Run

```bash
cargo run -p tutorial14-ledger
```

Prints `70`.

## Challenge

Submit the reader *before* the writer (still same context). The ledger still
serializes — submit order of **schemes** is not "whoever called submit
first owns time." The runtime tracks last writers.

## Next

[Leases, the transient pool, and the warehouse](./warehouse.md)
