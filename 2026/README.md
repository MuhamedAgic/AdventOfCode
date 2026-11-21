# Advent of Code 2026

Solutions in Rust, one binary per day.

## Daily workflow

```sh
cargo run -- new 3                # creates src/bin/day03.rs, input/day03.txt, example_input/day03.txt
```

1. Paste your puzzle input into `input/day03.txt`, or let `new` download it (see below).
2. Paste the example from the puzzle text into `example_input/day03.txt` and put its answers in the tests at the bottom of `day03.rs`.
3. Solve:

```sh
cargo test --bin day03            # check against the example
cargo run --release --bin day03   # run on your input, prints answers and timings
```

Run everything:

```sh
cargo run --release               # every day in src/bin
cargo run --release -- 3          # just day 3
```

## Downloading inputs

Set `AOC_SESSION` to the value of the `session` cookie from adventofcode.com (browser dev tools → Storage/Application → Cookies). `new` then downloads the input automatically, or you can run:

```sh
cargo run -- fetch 3
```

This needs `curl`. It never overwrites an input file that already has content.

## Layout

```
src/bin/dayXX.rs        one solution per day
src/lib.rs              helpers, imported with `use aoc::*;`
src/main.rs             runner and the `new` / `fetch` commands
template/day.rs         what `new` copies; edit it to change every future day
input/dayXX.txt         your puzzle inputs
example_input/dayXX.txt examples from the puzzle text (dayXX_2.txt etc. for extra ones)
```

## Helpers in `aoc`

| Helper | What it does |
| --- | --- |
| `read_input(day)` / `read_example(day)` / `read_example_n(day, n)` | Read the files above. They work from any directory, convert `\r\n` to `\n` and strip trailing newlines (trailing spaces are kept). |
| `run("Part one", \|\| part_one(&input))` | Prints the answer and how long it took. |
| `numbers::<i64>(line)` | Every integer in a string: `"p=0,4 v=3,-3"` → `[0, 4, 3, -3]`, `"11-22"` → `[11, 22]`. |

Need a crate? `cargo add itertools` (or regex, rayon, …).
