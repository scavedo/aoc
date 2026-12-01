# Advent of Code

My solutions to [Advent of Code](https://adventofcode.com), organized by year, then language.

| Year | Languages |
|------|-----------|
| 2024 | [Rust](2024/rust/src/bin) |
| 2023 | [Go](2023/go) |

## Layout

```
<year>/
├── inputs/
│   ├── day01.txt         # personal puzzle input (gitignored)
│   └── day01.test.txt    # sample from the puzzle text
├── go/                   # go.mod, day01/main.go, ...
└── rust/                 # Cargo.toml, src/bin/day01.rs, ...
templates/                # starting point for a new day, per language
justfile                  # run, new, input, check
Cargo.toml                # workspace of every <year>/rust, so rust-analyzer works from the repo root
```

- One year can hold several languages side by side; they all share `<year>/inputs/`.
- Days are always named `dayNN` (zero-padded).
- Every solution reads its puzzle input from **stdin**.

## Usage

Requires [`just`](https://github.com/casey/just) (`brew install just`).

```bash
just run 2023 go 5          # run day 5 against the real input
just run 2024 rust 1 test   # run day 1 against the sample
just new 2026 rust 1        # scaffold a day (creates the Cargo/Go project if needed)
just input 2026 1           # download input; needs AOC_SESSION set to your session cookie
just check                  # build/vet every project
```

Puzzle inputs are not committed, per the AoC author's request.
