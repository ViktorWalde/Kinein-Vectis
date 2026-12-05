# Definition of done

Owner: when a change and when a milestone may be called done. "Done" without every item is not
done: it is "partial", with the list of what is missing. The five conditions before any code are
in [constraints](../product/constraints.md#engineering-before-code).

## Every change

1. **Zero warnings** of rustc and Clippy, in every target of the workspace, with the tests
   (NFR-QUA-01, NFR-QUA-02; [code standard](code-standard.md#lint-levels)).
2. **The layout of rustfmt** (`cargo fmt --all --check`).
3. **Tests green** in the debug and release profiles, with `--locked` (NFR-QUA-03).
4. **A test for the behavior added,** a mutant for each guard added, and a test that fails without
   the fix of a defect ([test strategy](test-strategy.md#rules-of-every-test)).
5. **No `unsafe`** outside a crate an ADR names (NFR-QUA-05), and no new dependency without the
   checks of the [dependency policy](static-analysis-and-supply-chain.md#the-dependency-policy).
6. **Performance measured before and after** at the four sizes, when the change touches a path that
   depends on the size of a file or of the workspace
   ([performance](test-strategy.md#performance)).
7. **The owning document updated in the same commit,** when the change alters one of its facts.
8. **The explicit list of what was not verified:** an environment, a platform or a case the change
   did not exercise.
9. **A commit with the sign-off of the DCO** (`git commit -s`, [DCO.txt](../../DCO.txt)), whose
   message states what was measured and what was not verified.

The checks of the nightly job (P09) and of the gates of the project run in the CI
([gates](gates.md)); a change that one of them fails is not done.

## Every milestone

- **The done criteria are written before the code,** each with a number, a method and the test that
  enforces it.
- **The milestone closes** with the measurement of each criterion, or with an explicit NOT PROVEN.
- **A defect of data loss or of security** found on the way comes before the rest of the milestone.

## The criteria of each milestone

The milestones follow the order of the base proposed in P03
([pending decisions](../risks/pending-decisions.md#the-order-of-the-base-p03)). The criteria of each
step are written here, before its code, when the maintainer approves that order.
