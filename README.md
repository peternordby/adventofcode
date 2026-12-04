# Advent of Code

I have created a repository containing my solutions for Advent of Code. I started participating in Advent of Code during my first year of university to practice problem-solving and to learn Python. This is mainly for fun, and most of the solutions have not been optimized for efficiency or refactored for readability. I have also created some helper functions for reading input via network requests and reading files.

From 2023 and onwards, you can run the solution for day x with:
```
python d[x].py
```
or
```
python d[x].py [file]
```
to test inputs where [file] represents the filename for the .txt containing the example.

In 2026 I'm learning Rust, so those solutions live in a Cargo project under `2026/`, with one binary per day in `src/bin/`. From inside `2026/`, run day x with:
```
cargo run --release --bin d[x]
```
and test it against the example in `inputs/d[x]test.txt` with:
```
cargo test --bin d[x]
```

Happy holidays! ❄

## Stats
Day   | 2019  | 2020  | 2021  | 2022  | 2023 | 2024 | 2025 | 2026
---   | ---   | ---   |  ---  |  ---  | --- |  ---  | --- | --- |
1     | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
2     | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
3     | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
4     | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
5     |       | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
6     |       | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
7     |       | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
8     | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
9     |       | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐
10    |       | ⭐   | ⭐⭐ | ⭐⭐ | ⭐ | ⭐⭐ 
11    |       |       | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ 
12    |       | ⭐   | ⭐⭐ |       | ⭐⭐ |
13    |       | ⭐   | ⭐⭐ |       | ⭐ | ⭐⭐ 
14    |       | ⭐   | ⭐⭐ |       | ⭐⭐ |
15    |       | ⭐⭐ | ⭐⭐ |       | ⭐⭐ |
16    |       |       | ⭐⭐ |       | ⭐⭐ |
17    |       |       | ⭐⭐ |       | ⭐⭐ |
18    |       | ⭐⭐ | ⭐⭐ |       | ⭐⭐ |
19    |       |       |       |       | ⭐⭐ |
20    |       |       | ⭐⭐ |       | ⭐⭐ |
21    |       |       | ⭐⭐ |       | ⭐ |
22    |       |       | ⭐    |       | 
23    |       |       | ⭐    |       | ⭐ |
24    |       |       |       |       | ⭐  |
25    |       |       | ⭐    |       | ⭐  |
Total | 10    | 26    | 43    | 22    | 42 | 16 | 18 | 8
