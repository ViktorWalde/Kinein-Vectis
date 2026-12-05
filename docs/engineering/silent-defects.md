# Silent defects

Owner: the defects the Rust compiler accepts in safe code, how each one hides, and the defense that
rejects it. The lint levels are in the [code standard](code-standard.md); the threats, in the
[threat model](../architecture/threat-model.md).

State on 2026-12-05: no code exists; each defense is enforced by the mechanism of its owner, which
states whether that mechanism exists yet.

## What the compiler does not promise

Safe Rust rules out undefined behavior and data races (ADR-0001). The Rust Reference lists what it
does not rule out: "Deadlocks", "Leaks of memory and other resources", "Exiting without calling
destructors", integer overflow, and logic errors, which "could include panics, incorrect results,
aborts, and non-termination. The behavior may also differ between runs, builds, or kinds of build"
([Behavior not considered unsafe][not-unsafe]). The Nomicon adds that "Rust does not prevent
general race conditions" ([Races][races]).

In this IDE such a defect costs one of two things. A panic ends the core (E5), and the person waits
for a restart with the draft as the only copy of the typed text. A wrong result is applied in
silence: a file written in part, a stale result, a path outside the workspace. So each defect below
has a defense that fails a build, a test or a gate, never only a convention.

```mermaid
flowchart LR
    D["defect the compiler accepts"] --> L["lint<br/>code standard"]
    D --> P["profile<br/>toolchain and build"]
    D --> T["test, fuzz target,<br/>Miri, sanitizer"]
    D --> R["review<br/>when nothing else sees it"]
```

## Arithmetic and conversion

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-01 | Overflow, such as `len - 1` on an empty buffer | Builds without debug assertions "may result in `panics` or silently wrapped values on overflow" ([integer overflow][not-unsafe]); release has `overflow-checks = false` by default ([profiles][profiles]) | `overflow-checks = true` in release (P08); `checked_*` where an overflow is an expected case | The profile ([toolchain and build](toolchain-and-build.md#the-profiles)); a test at each boundary |
| SD-02 | A cast loses a value | `as` "will truncate" from a larger integer to a smaller one, and a float saturates, with `NaN` becoming `0` ([numeric cast][cast]) | `TryFrom`; units in types ([code standard](code-standard.md#rules-only-review-catches)) | The pedantic cast lints |

## Panics that end the core

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-03 | An index or an `unwrap` on a value that came from outside | Indexing and `unwrap` panic at run time; the type does not say where the value came from | Values from the frontend, a file or a tool are checked at the boundary, never in part ([failures](../architecture/failures.md#rules-of-every-failure)) | `unwrap_used`; a fuzz target per input (P09) |
| SD-04 | Text sliced off a character boundary | Slicing a `str` "Panics if begin or end does not point to the starting byte offset of a character" ([str][str]); a position from the frontend is a byte column | `str::get`, which returns `None`; positions checked at the boundary ([text and positions](../architecture/text-and-positions.md#between-the-ui-and-the-core)) | `string_slice`; the fuzz target of the contract |
| SD-05 | A `RefCell` borrowed twice | `borrow_mut` "Panics if the value is currently borrowed" ([RefCell][refcell]) | One owner per piece of data (E3); a `RefCell` only with its reason | Review |

## Resources and termination

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-06 | Memory or a handle is never released | "forget is not marked as unsafe, because Rust's safety guarantees do not include a guarantee that destructors will always run" ([forget][forget]); a cycle of `Rc` leaks ([Leaking][leaking]) | No `Rc` cycle; a budget of memory | `mem_forget`; NFR-MEM-01 |
| SD-07 | A destructor that never runs | After `process::exit` "no destructors on the current stack or any other thread's stack will be run" ([exit][exit]); with `panic = "abort"` the process ends "upon panic" ([profiles][profiles]) | Durability never relies on `Drop`: the draft is written with a maximum delay ([persistence](../architecture/persistence.md#durability-of-typed-text)) | `exit`; the crash test of NFR-DUR-01 |
| SD-08 | A write that failed on close | "Errors detected on closing are ignored by the implementation of Drop. Use the method sync_all if these errors must be manually handled" ([File][file]) | Every own file is written by `storage`, which syncs and checks the result ([writing rules](../architecture/persistence.md#writing-rules)) | A test with a fake file system that fails the sync |

## Errors and messages

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-09 | An error discarded | `let _ = f();` is "idiomatic" for a value discarded on purpose ([must_use][must-use]), so the lint stays silent; a failed send "means that the data will never be received" ([Sender][sender]) | Every `Result` is handled or propagated with its cause | `let_underscore_must_use`, `unused_result_ok`, `map_err_ignore` |
| SD-10 | Text on the standard output of the core | The core speaks the contract over its standard streams (`StdioTransport`, [contract](../architecture/contract.md)); a `println!` or a write to `io::stdout()` compiles and corrupts the next message | Output only through the transport; records through the structured log (NFR-OBS-01); a dependency that prints is found at adoption | `print_stdout`; `std::io::stdout` disallowed outside `protocol` (**proposal**, [static analysis](static-analysis-and-supply-chain.md#clippy)); the contract test |

## Concurrency

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-11 | A deadlock | Locking a `Mutex` the thread already holds "will not return on the second call (it might panic or deadlock, for example)" ([Mutex][mutex]); a cycle in the order of locks compiles | Threads exchange messages (E3); no lock held across a call to unknown code | Review; ordering tests; `loom` only if P07 shares state (P16) |
| SD-12 | A race condition | "Rust does not prevent general race conditions" ([Races][races]) | Generations per resource: an old result is never applied (E6, FM-10) | The ordering test of E6 |
| SD-13 | A thread that panics and is never noticed | "If the panic is not caught the thread will exit" ([thread][thread]); the rest of the process goes on | A panic in any thread ends the core (E5) | `panic = "abort"` (P08); a test runs the core binary as a child |

## Time, order and paths

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-14 | A deadline measured on the wall clock | `SystemTime` "is not monotonic" ([SystemTime][systemtime]) | Deadlines on the `Clock` port over `Instant` ([ports](../architecture/building-blocks.md#ports-and-adapters)) | `disallowed_methods` on `SystemTime::now` outside its adapter (**proposal**) |
| SD-15 | An order that changes between runs | The hashing of a `HashMap` "is randomly seeded", and its iterators visit the keys "in arbitrary order" ([HashMap][hashmap]) | An ordered map, or a sort, wherever an order reaches the output, the contract or a test | `iter_over_hash_type` |
| SD-16 | A path that leaves the workspace | `Path::join`: "If path is absolute, it replaces the current path" ([Path][path]) | A path from the workspace or the frontend is a type of `sys-fs`, checked relative to the canonical root before any use | The hostile project test ([processes and trust](../architecture/processes-and-trust.md#the-hostile-project)) |
| SD-17 | A key that breaks its map | Values equal under `Eq` with different hashes, or a key changed inside a map, are logic errors, "not considered unsafe" ([logic errors][not-unsafe]) | `Hash` and `Eq` derived together; keys immutable | Review; property tests |

## Unsafe and foreign code

| ID | Defect | Why the compiler accepts it | Defense | Enforced by |
| --- | --- | --- | --- | --- |
| SD-18 | Undefined behavior in `unsafe` or in C | Inside `unsafe` the programmer upholds the invariants; the C runtime of tree-sitter is not Rust ([threat model](../architecture/threat-model.md)) | No `unsafe` in the project's own crates (NFR-QUA-05), and Miri on a crate an ADR names. The `unsafe` code of the dependencies and the C of tree-sitter remain: read at adoption, reached by a fuzz target per input, run under the sanitizer | `forbid(unsafe_code)`; the [dependency policy](static-analysis-and-supply-chain.md#the-dependency-policy); the nightly job of P09 ([static analysis](static-analysis-and-supply-chain.md#the-checks-that-need-a-nightly-toolchain)) |

The quotations were read on 2026-12-05: the Reference and the Nomicon on their `master` sources,
the standard library on the documentation of std 1.100.1.

## NOT VERIFIED

- Whether `disallowed_methods` sees every route to a disallowed function: a function pointer, a
  re-export, a trait method. Its effectiveness is measured by the method of the [gates](gates.md).
- The cost of `overflow-checks = true` in release, which P08 measures at the four sizes.

[not-unsafe]: https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html
[races]: https://doc.rust-lang.org/nomicon/races.html
[profiles]: https://doc.rust-lang.org/cargo/reference/profiles.html
[cast]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast
[str]: https://doc.rust-lang.org/std/primitive.str.html
[refcell]: https://doc.rust-lang.org/std/cell/struct.RefCell.html
[forget]: https://doc.rust-lang.org/std/mem/fn.forget.html
[leaking]: https://doc.rust-lang.org/nomicon/leaking.html
[exit]: https://doc.rust-lang.org/std/process/fn.exit.html
[file]: https://doc.rust-lang.org/std/fs/struct.File.html
[must-use]: https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-must_use-attribute
[sender]: https://doc.rust-lang.org/std/sync/mpsc/struct.Sender.html
[mutex]: https://doc.rust-lang.org/std/sync/struct.Mutex.html
[thread]: https://doc.rust-lang.org/std/thread/index.html
[systemtime]: https://doc.rust-lang.org/std/time/struct.SystemTime.html
[hashmap]: https://doc.rust-lang.org/std/collections/struct.HashMap.html
[path]: https://doc.rust-lang.org/std/path/struct.Path.html#method.join
