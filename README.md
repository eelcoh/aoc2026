# Advent of Code 2026

A  terminal app for Advent of Code 2026 written in the [Punk](https://github.com/eelcoh/punk) language. Puzzles:
* [Day 1, Dusty Shed](https://adventofcode.com/2026/day/1)
* [Day 2, Fulminating Farmland](https://adventofcode.com/2026/day/2)
* [Day 3, Foggy Forest](https://adventofcode.com/2026/day/3)
* [Day 4, Perilous Pier](https://adventofcode.com/2026/day/4)
* [Day 5, Fancy Microwave](https://adventofcode.com/2026/day/5)
* [Day 6, Obscured Airfield](https://adventofcode.com/2026/day/6)
* [Day 7, Lava Flows](https://adventofcode.com/2026/day/7)

Install Punk v0.1.7 and Rust via rustup. Run from the repository root.

```sh
punk run
```

The project manifest is `punk.toml`, the entry point is `src/Main.punk`, and
the Rust host and simulation tests are in `.punk/host/`.

Press **1** through **7** to select a day.

Save your [Day 1 input](https://adventofcode.com/2026/day/1/input) as
`input/day01.txt` and your [Day 2 input](https://adventofcode.com/2026/day/2/input)
as `input/day02.txt`. Save your [Day 3 input](https://adventofcode.com/2026/day/3/input)
as `input/day03.txt` and your [Day 4 input](https://adventofcode.com/2026/day/4/input)
as `input/day04.txt`. Save your [Day 5 input](https://adventofcode.com/2026/day/5/input)
as `input/day05.txt` and your [Day 6 input](https://adventofcode.com/2026/day/6/input)
as `input/day06.txt` and your [Day 7 input](https://adventofcode.com/2026/day/7/input)
as `input/day07.txt`. The app opens the bundled example when the selected
day’s personal input is missing.
Press **r** to reload your input, **e** to
load the bundled example, or **q** to quit. The Day 1 example yields **186276** for
Part 1 and **193050** for Part 2.

The solver counts distinct IDs and multiplies the three most frequent IDs for
Part 1 and the three least frequent for Part 2. It ranks smaller IDs first
when counts tie. Day 2 shows the distance of the original program and the
maximum distance after rearranging its instructions. Its example yields
**16** and **25**. Day 3 counts grid-aligned squares and all squares,
including rotated ones. Its example yields **30** and **50**. Day 4
finds the shortest repeating instructions for the barcodes printed separately
and as a single barcode. Its example yields **16** and **29**. Day 5 sums the distinct display values reachable in up to
three presses and with unlimited presses on a four-digit display.

```sh
punk check --json src/Main.punk
punk test src/Main.punk
punk test
punk build
```

This project was created by Codex. While the Advent of Code states it is not meant to be solved by AI, it helped solve a bigger puzzle, to see how far i got with my [Punk programming language](https://eelcoh.github.io/punk/).