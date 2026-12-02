# Rebounding Toads and Frogs

Computes values of starting rows `T^a .^k F^c` for standard and Rebounding Toads and Frogs,
using the [cgt](https://github.com/t4ccer/cgt-tools) library.

## Run

```
cargo run --release -- <toads> <frogs> <max k>
```

Examples:

```
cargo run --release -- 1 1 24    # T.F, T..F, ... up to 24 empty squares
cargo run --release -- 2 2 15    # TT.FF, TT..FF, ...
cargo run --release -- 2 1 14    # TT.F, TT..F, ...
```
