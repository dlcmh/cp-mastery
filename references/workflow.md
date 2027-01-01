# Practice workflow

## Running an exercise

From the repository root, with a phase and exercise stem:

```sh
# Rust
cargo run -q -p phase01_basics --bin ch001_io \
  < phase01_basics/samples/ch001_io.in

# C++ (configure once, then build the target)
cmake --preset debug
cmake --build --preset debug --target ch001_io_cpp
./build/ch001_io_cpp < phase01_basics/samples/ch001_io.in
```

The Debug preset compiles with Homebrew LLVM's Clang, ASan/UBSan, warnings, and
`-DLOCAL`. The Release preset builds into `build-release/`.

## Checking a chapter

1. Run the Rust and C++ binaries with the chapter's `.in` file.
2. Compare each output with the matching `.out` file:

   ```sh
   diff -u phase01_basics/samples/ch001_io.out <(./build/ch001_io_cpp < phase01_basics/samples/ch001_io.in)
   diff -u phase01_basics/samples/ch001_io.out <(cargo run -q -p phase01_basics --bin ch001_io < phase01_basics/samples/ch001_io.in)
   ```

3. Confirm stderr is empty for chapter solutions (debug output belongs to local
   experiments, not committed exercise files).
4. Run `cargo check --workspace` and `cargo fmt --all --check`.

## Adding a chapter exercise

1. Read the corresponding course page and note the concepts and examples.
2. Add `cpp/chNNN_topic.cpp` and `src/bin/chNNN_topic.rs` in the matching phase
   crate, keeping the same stem.
3. Write only the concepts taught so far. Avoid `bits/stdc++.h`; include the
   headers you use.
4. Add `samples/chNNN_topic.in` and `.out`, then verify both languages match.
5. Update `references/course-map.md` and the workspace README if needed.

## Sample input conventions

- `.in` and `.out` files next to the phase's sources are committed and shared
  by both languages.
- Prefer one small sample that exercises the main path; add a second sample only
  when an edge case is part of the lesson.
- Local scratch files named `input.txt`, `output.txt`, or `expected.txt` are
  ignored by git.
- The VS Code run task and debug launch configurations use
  `samples/<active-stem>.in` automatically.

## Template boundary

- **Chapters 1–8:** self-contained code only. No `cp_template` dependency in
  `phase01_basics`, no `cp.hpp`, no `dbg`.
- **After the Phase 1 checkpoint, through Chapter 142:** new exercises start
  from the minimal harness introduced by the checkpoint, inline in each
  solution. Do not add the `common/` helpers yet.
- **Chapter 143 onward:** the course introduces the full helper files. At that
  point phase crates may add `cp_template = { path = "../common/rust" }` and use
  `cp.hpp`/`dbg`. Keep `common/` and the chapter in sync when either changes.
