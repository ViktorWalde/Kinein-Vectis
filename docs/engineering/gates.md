# Gates

Owner: the order in which the gates run, how a gate of the project proves that it works, the CI,
and the record of each gate's measurement. What each tool checks is in
[static analysis](static-analysis.md) and [supply chain](supply-chain.md); what each test proves,
in the [test strategy](test-strategy.md).

State on 2026-12-11: the CI runs the jobs Documents and workflows, Format and lint, Tests,
Dependency graph and Nightly, which holds only the doctests, and no gate of the project exists.
Each other job and check of the CI below enters with the trigger it names, not before.

## The order

```mermaid
flowchart LR
    PUSH["a push to a pull request<br/>or to main"] --> DOCS["documents<br/>and workflows"]
    PUSH --> LINT["format and lint<br/>rustfmt, Clippy, cargo check"]
    PUSH --> TEST["tests<br/>debug and release"]
    PUSH --> DEPS["dependency graph<br/>cargo deny"]
    PUSH --> NIGHTLY["nightly<br/>doctests, Miri,<br/>sanitizer, fuzz"]
    DOCS --> GREEN{"every required<br/>check green?"}
    LINT --> GREEN
    TEST --> GREEN
    DEPS --> GREEN
    NIGHTLY --> GREEN
    GREEN -->|yes| REVIEW["review, then the<br/>squash merge"]
    GREEN -->|no| FIX["the pull request<br/>does not merge"]
```

The jobs of the CI run in parallel: none waits for another (`.github/workflows/ci.yml` has no
`needs`), so one run shows every failure. The check of the crate graph and the gate of file roles
join them as jobs of their own when they enter. The checks are of three kinds, the first two in the
CI:

1. **The tools,** which are deterministic: rustfmt, rustc and Clippy with warnings denied, the
   tests of every layer, and the check of the dependency graph (`cargo deny --locked check`).
2. **The gates of the project,** each one only with its effectiveness measured by the method below
   and recorded in [the record](#the-record): the check of the crate graph
   ([building blocks](../architecture/building-blocks.md#what-enforces-each-rule)), the gate of
   file roles ([file roles](../architecture/file-roles.md#what-enforces-each-rule)) and each list
   of `disallowed_methods` ([static analysis](static-analysis.md#clippy)).
3. **Review** reads the diff, proposes test cases and builds the corpora of the gates.

A gate that reads source text instead of its structure never enters
([FM-15](../risks/failure-modes.md)), and every check reads the artifact of its own run (FM-17).

## The method

```mermaid
flowchart LR
    CORPUS["versioned corpus<br/>N defects, M correct forms"] --> RUN["the gate runs on<br/>a copy of the tree"]
    RUN --> D{"N of N defects<br/>rejected?"}
    D -->|no| OUT["recorded with the verdict<br/>does not enter"]
    D -->|yes| A{"M of M correct<br/>forms accepted?"}
    A -->|no| OUT
    A -->|yes| MUT["mutants of the gate<br/>each must fail its test"]
    MUT --> IN["enters the CI,<br/>measured on every build"]
```

- **N planted defects** the gate must reject, each applied alone to a copy of the tree, never to
  the checkout.
- **M correct forms** the gate must accept, including the hard ones: a comment, a string literal, a
  macro, generated code, a test module.
- **An equivalent mutant,** a change that does not alter the property, does not count as a defect
  and is recorded as equivalent, with the reason.
- **The gate enters the CI only with N of N rejected and M of M accepted.** Below that, the
  measurement is recorded with the verdict "does not enter".
- **The corpus is versioned with the gate,** and the measurement runs again on every build, so a
  change of the gate or of the toolchain that weakens it fails.

## The CI

One workflow on GitHub Actions, which runs the same `cargo` commands a contributor runs, with the
toolchain of `rust-toolchain.toml` and `--locked`
([toolchain and build](toolchain-and-build.md)). Each job runs in the toolchain image, named by
its digest; a contributor runs the same image in the Distrobox `vectis-dev`
([ADR-0003](../decisions/ADR-0003-one-toolchain-image.md)). The image itself is built, tested
and published by the workflow `toolchain-image`.

| Job | Runs | Fails on | Enters with |
| --- | --- | --- | --- |
| Documents and workflows | `markdownlint-cli2` with `.markdownlint-cli2.jsonc` (rule 6 of the [documents](../README.md#rules-of-this-tree)); `typos`; `actionlint` | A line past 100 columns or another Markdown finding; a misspelled word; an error in a workflow | The first published digest of the image |
| Format and lint | `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked`; `cargo check --workspace --locked`, which builds no test target | A difference of layout; a warning or a Clippy finding; product code that uses a test double ([ports and adapters](../architecture/building-blocks.md#ports-and-adapters)) | The first crate; the check of the product code, with the first test double |
| Tests | `cargo test --workspace --locked`, in debug and with `--release` | A failing test; a warning | The first crate |
| Crate graph | The check of the crate graph | An edge to an equal or higher rank; `sys-process` used by a crate other than `launch` | The second crate of the core, in `crates/` |
| File roles | The gate of file roles, in check mode ([file roles](../architecture/file-roles.md#what-enforces-each-rule)) | A header field missing or wrong; a cycle or a use upward between files; a generated graph that differs from the code; a flow whose participants are not the files used | The second crate of the core, in `crates/` |
| Dependency graph | `cargo deny --locked check`, with `deny.toml` ([supply chain](supply-chain.md#the-check-of-the-dependency-graph)) | A refused license, advisory, crate or source | The first crate |
| Nightly | On `$VECTIS_NIGHTLY`: `cargo test --doc --workspace --locked`, `cargo miri test` and a short round of `cargo fuzz run` under AddressSanitizer ([test strategy](test-strategy.md#the-checks-that-need-a-nightly-toolchain)) | A `compile_fail` doctest stopped by an error other than the code it names; undefined behavior; a crash | Milestone 1, with the doctests; Miri and fuzz join it with the first `unsafe` block or the first parser of external input |
| Sign-off | Each commit of a pull request carries `Signed-off-by` ([DCO.txt](../../DCO.txt)) | A commit without it | The first pull request of another author |

**What makes a check required** is the ruleset of the default branch on GitHub, which has no
bypass, not even for the maintainer. A change reaches `main` only through a pull request whose
required checks pass on a branch up to date with `main`, with its conversations resolved; it merges
by squash, so `main` has a linear history, and `main` takes no force push and no deletion. The
ruleset is the truth for its rules (`gh api repos/{owner}/{repo}/rules/branches/main`,
[rule 2](../README.md#rules-of-this-tree)). A job of the table becomes a required check once it is
on `main`: a required check that never runs blocks every pull request. Measured on 2026-12-12
through the GitHub API: the required checks are the five jobs on `main`,
`documents-and-workflows`, `format-and-lint`, `tests`, `dependency-graph` and `nightly`, and the
ruleset reports `current_user_can_bypass: never` for the maintainer.

The workflow itself is part of the supply chain
([threat model](../architecture/threat-model.md#the-build-and-the-shipped-binary)):

- **Each action is pinned by its full commit SHA,** with `# vX.Y.Z` after it: pinning "helps
  mitigate the risk of a bad actor adding a backdoor to the action's repository"
  ([secure use][gha-secure]).
- **The token is read-only:** "set the default permission for the GITHUB_TOKEN to read access only
  for repository contents", and raise it per job only where a job needs it
  ([secure use][gha-secure]).
- **No credential stays on the runner:** `actions/checkout` persists the token by default, and
  `persist-credentials: false` opts out ([checkout][checkout]).
- **The repository runs no other action:** only actions of GitHub itself, each pinned by its full
  commit SHA (`allowed_actions: selected`, `sha_pinning_required: true`), and the CI of a pull
  request from an outside contributor runs only after the maintainer approves it
  (`approval_policy: all_external_contributors`). Measured on 2026-12-10 through the GitHub API.

A run on a GitHub runner proves the toolchain of the image, not the
[machine of reference](../product/constraints.md#the-machine-of-reference): the performance is
measured only there.

## The record

The proof of each gate, and the one exception to "state, not history"
([rule 8](../README.md#rules-of-this-tree)): each measurement stays, with its date.

No gate has been measured. Each gate gets a section here with: the date, the toolchain, the version
of the corpus, N of N defects rejected, M of M correct forms accepted, the mutants of the gate and
the verdict.

## NOT VERIFIED

- The time of pulling the toolchain image on a GitHub runner.
- The time of each job, measured when the workflow exists.

[gha-secure]: https://docs.github.com/en/actions/reference/security/secure-use
[checkout]: https://github.com/actions/checkout/blob/main/README.md
