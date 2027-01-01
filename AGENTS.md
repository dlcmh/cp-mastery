# AGENTS.md

Operating guide for AI agents (and humans) working in this repository. Read this
file and the docs in `references/` before changing anything. A direct instruction
from the repository owner overrides this file.

## Permissions

- The repository owner has granted agents **full authorization to commit and
  push at will**, without asking for confirmation (recorded 2027-01-01).
- Remote: `origin` → `github.com:dlcmh/cp-mastery.git`, branch `main`. Use
  focused commits with clear imperative subjects, and do not force-push or
  rewrite published history unless asked.
- Stage only files related to the task; leave unrelated local changes alone.

## Read first

- `references/course-map.md` — maps every practice exercise to its course
  chapter and records the template policy.
- `references/workflow.md` — build, run, sample, and chapter-addition rules.

The course at <https://github.com/dlcmh/competitive-programming> is the source of
truth for the curriculum and teaching style. This repository is the practice
companion: exercises apply what the course has already taught and do not
introduce new concepts on their own.

## Project

`cp-mastery` is a C++23 and Rust (edition 2024) workspace for practising the
course. The site's lesson pages and snippets remain canonical; this repo provides
runnable exercises, sample inputs/outputs, and the contest helper files that the
course introduces at the Phase 1 checkpoint and documents fully in Chapter 143.

## Layout

- `phase01_basics/` — chapters 1–8. Each has `cpp/chNNN_topic.cpp`,
  `src/bin/chNNN_topic.rs`, and matching files in `samples/`.
- `common/cpp/cp.hpp` — full C++ contest helper header (explicit standard
  headers, aliases, `dbg`).
- `common/rust/` — the `cp_template` crate with `Scanner` and `read_stdin`.
- `sandbox/` — tracked skeleton for local experiments; scratch bins and cpp
  files are ignored.

## Commands

Run from the repository root:

```sh
# check the whole Rust workspace
cargo check --workspace

# run a Rust exercise with its sample input
cargo run -q -p phase01_basics --bin ch001_io < phase01_basics/samples/ch001_io.in

# configure and build the C++ exercises (Debug preset uses Clang + ASan/UBSan)
cmake --preset debug
cmake --build --preset debug

# run a C++ exercise with its sample input
./build/ch001_io_cpp < phase01_basics/samples/ch001_io.in
```

The Release preset uses `cmake --preset release` and `cmake --build --preset
release`, with binaries under `build-release/`.

## Conventions

- **Phase 1 is self-contained.** Chapters 1–8 mirror the course's direct
  read-to-string/`cin` style. They must not depend on `cp_template`, `cp.hpp`,
  C++23 ranges/spans, debug macros, or other helpers that the course introduces
  later.
- **Mirror the lesson's scope.** Each exercise uses only concepts from its
  chapter and earlier. Match the course examples where possible (A+B, sum/count,
  grade classifier, array sum, vowels/reverse, factorial, range, off-by-one).
- **Explicit C++ headers.** Never use `<bits/stdc++.h>`; include the standard
  headers actually used. This keeps the code buildable with macOS Clang.
- **Pair both languages.** Every chapter has a C++ and a Rust solution with the
  same input/output contract. The Rust and C++ programs must agree byte-for-byte
  on output.
- **Samples are tracked.** Put per-chapter samples at
  `<phase>/samples/<stem>.in` and `.out`. `input.txt`, `output.txt`, and
  `expected.txt` are local scratch files and are ignored.
- **Naming.** Files and binaries use `chNNN_topic`; the CMake target adds
  `_cpp` to the stem. Keep C++ and Rust stems identical.
- **Respect the template timeline.** Chapters 1–8 are self-contained. From the
  Phase 1 checkpoint through Chapter 142, start exercises from the minimal
  harness inline in each solution. Only once the course reaches Chapter 143 (the
  canonical explanation of the full helpers) may phase crates depend on
  `cp_template` or include `cp.hpp`. Do not use the `common/` helpers earlier.
- **Formatting.** C++ follows `.clang-format`; Rust follows `cargo fmt`. Keep
  `Cargo.lock` tracked.

## Watch out for

- CMake discovers `phase*/cpp/*.cpp` with a glob. Adding a source file requires
  no manual CMake edit, but configure once so the compile database exists.
- The VS Code tasks and launch configurations pick
  `<phase>/samples/<active-stem>.in` automatically. Add a sample when adding an
  exercise, or the debug launch will have no input file.
- `sandbox/` is part of the Cargo workspace. Keep its skeleton valid; do not
  commit scratch bins or experiments.
- Do not commit `build/`, `build-release/`, `target/`, or local input files.
