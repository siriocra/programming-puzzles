# Puzzle solutions

Rust framework for [Advent of Code](https://adventofcode.com) and
[Everybody Codes](https://everybody.codes).

## Layout

    framework/            the `puzzle` CLI
      src/aoc.rs          Advent of Code requests
      src/ec.rs           Everybody Codes requests and decryption
      src/html.rs         example extraction
      templates/          header of a new solution file
    solutions/
      src/puzzles/        your code, one file per puzzle
        aoc/2026/day01.rs
        ec/story3/quest01.rs
    tests/                example and custom cases (committed)
    inputs/               your personal inputs (gitignored)
    python/aoc/2024/      older Python solutions, outside the framework

## Setup

Needs Rust 1.85+, `curl` and `openssl` (1.1.1+ or 3).

    cp .env.example .env     # then paste your two cookies

## Daily use

    cargo puzzle new    aoc 2026 1     # template + input + examples
    cargo puzzle test   aoc 2026 1
    cargo puzzle run    aoc 2026 1
    cargo puzzle submit aoc 2026 1 1   # asks before sending

    cargo puzzle new    ec 2025 3      # yearly event
    cargo puzzle new    ec s3 1        # story 3

`submit` runs the tests first, refuses an answer already rejected, and fetches the
next part after a correct one. `cargo test` runs all cases.

## A note on publishing

Inputs are never committed. Files in `tests/*/part*_site.*` are copied from puzzle
pages, and Advent of Code asks people not to republish puzzle text. To keep them
local, add `*_site.in` and `*_site.out` to `.gitignore`.

## Python solutions (2024)

These don't use `cargo puzzle`. Put `d1_in.txt` in `python/aoc/2024/`, then run
`python3 1.py` from that folder; the answer goes to `d1_out.txt`.
