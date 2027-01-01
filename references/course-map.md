# Course map

The course lives at <https://github.com/dlcmh/competitive-programming>. Each
practice file below is paired with a course chapter and must stay within the
concepts that chapter has taught.

| Practice | Course chapter | What it practises | Harness |
|---|---|---|---|
| `ch001_io` | [Chapter 1 — Reading Input and Writing Output](https://github.com/dlcmh/competitive-programming/blob/main/pages/01-io-basics.html) | stdin/stdout, multiple test cases | Self-contained |
| `ch002_loops` | [Chapter 2 — Your First Loop](https://github.com/dlcmh/competitive-programming/blob/main/pages/02-first-loop.html) | summing, counting, conditions inside loops | Self-contained |
| `ch003_conditionals` | [Chapter 3 — Conditionals and Decision Making](https://github.com/dlcmh/competitive-programming/blob/main/pages/03-if-else.html) | if/else chains, grade classification | Self-contained |
| `ch004_arrays` | [Chapter 4 — Storing Data with Arrays](https://github.com/dlcmh/competitive-programming/blob/main/pages/04-arrays.html) | vector/array storage and iteration | Self-contained |
| `ch005_strings` | [Chapter 5 — Strings and Characters](https://github.com/dlcmh/competitive-programming/blob/main/pages/05-strings.html) | string iteration, counting characters, reversing | Self-contained |
| `ch006_functions` | [Chapter 6 — Functions to Organize Code](https://github.com/dlcmh/competitive-programming/blob/main/pages/06-functions.html) | defining and calling functions, return values | Self-contained |
| `ch007_clean_functions` | [Chapter 7 — Refactoring: Cleaner Functions](https://github.com/dlcmh/competitive-programming/blob/main/pages/07-clean-functions.html) | extracting small single-purpose helpers | Self-contained |
| `ch008_debugging` | [Chapter 8 — Debugging Your First Errors](https://github.com/dlcmh/competitive-programming/blob/main/pages/08-debugging.html) | correct loop bounds, reading compiler errors | Self-contained |

## After Phase 1

The course introduces the minimal contest harness in the
[Phase 1 checkpoint](https://github.com/dlcmh/competitive-programming/blob/main/pages/08a-contest-template.html).
From Phase 2 onward, exercises can start from that template. The full helper
files in `common/` are documented in
[Chapter 143 — Code Templates and Snippets](https://github.com/dlcmh/competitive-programming/blob/main/pages/143-code-templates.html).
Do not use those `common/` helpers in exercises until the course reaches
Chapter 143; before then, keep the minimal template inline.

Chapter 143 is the canonical explanation of:

- `common/cpp/cp.hpp` — explicit standard headers, `i64`/`u64`/`f64`, `dbg`.
- `common/rust` (`cp_template`) — `Scanner`, `read_stdin`, and buffered output.

Do not add a new language feature or a new algorithmic technique to this repo
before the corresponding course chapter introduces it. If an exercise needs a
concept the course has not covered, simplify the exercise or add the lesson to
the course first.
