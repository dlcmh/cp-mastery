# cp-mastery

Practice workspace for the [Competitive Programming Mastery course](https://github.com/dlcmh/competitive-programming).
It contains runnable C++23 and Rust (edition 2024) exercises, per-chapter sample
inputs/outputs, and the contest helpers documented in the course.

## Quick start

```sh
# Rust: run chapter 1 with its sample input
cargo run -q -p phase01_basics --bin ch001_io \
  < phase01_basics/samples/ch001_io.in

# C++: configure once, build, and run chapter 1
cmake --preset debug
cmake --build --preset debug --target ch001_io_cpp
./build/ch001_io_cpp < phase01_basics/samples/ch001_io.in
```

More commands are in [references/workflow.md](references/workflow.md), and the
chapter-to-exercise map is in [references/course-map.md](references/course-map.md).

## Current practice set

Phase 1 (`phase01_basics`) covers course chapters 1–8:

| Chapter | Exercise | Topic |
|---|---|---|
| 1 | `ch001_io` | A+B with multiple test cases |
| 2 | `ch002_loops` | sum and even count |
| 3 | `ch003_conditionals` | grade classifier |
| 4 | `ch004_arrays` | sum of an array |
| 5 | `ch005_strings` | count vowels and reverse |
| 6 | `ch006_functions` | factorial |
| 7 | `ch007_clean_functions` | range via small helpers |
| 8 | `ch008_debugging` | correct loop bounds |

Each chapter has both a C++ and a Rust solution and matching files in
`phase01_basics/samples/`.

## Templates

Phase 1 exercises are deliberately self-contained and follow the course's simple
I/O style. The course's
[Phase 1 checkpoint](https://github.com/dlcmh/competitive-programming/blob/main/pages/08a-contest-template.html)
introduces the minimal contest harness, and
[Chapter 143](https://github.com/dlcmh/competitive-programming/blob/main/pages/143-code-templates.html)
documents the full helpers in `common/cpp/cp.hpp` and `common/rust`.
Exercises use the minimal inline template from Phase 2 onward; the shared
`common/` helpers are not used until the course reaches Chapter 143.

Agents and contributors should read [AGENTS.md](AGENTS.md) before changing the
repository.
