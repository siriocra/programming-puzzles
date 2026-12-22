# Test cases

One folder per puzzle: `aoc/2026/day01/`, `ec/2025/quest01/`, `ec/story3/quest01/`.

A test is a pair of files:

    part1_<name>.in    input
    part1_<name>.out   expected answer

`fetch` writes `part1_site.*` from the puzzle page. It guesses which block is the
example and which number is the answer, so check them. Add your own cases with any
other name, e.g. `part2_empty_line.in`. Existing files are kept unless you pass
`--refresh`, which rewrites only the `*_site.*` files.
