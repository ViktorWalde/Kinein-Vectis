#!/usr/bin/env bash
# Runs the Cargo jobs of the CI on the local workspace, in the development box.
#
# Documented in: docs/engineering/toolchain-and-build.md, section "The development box"
#
# Order: cargo fmt --check first; then Clippy, cargo check with no test target, the tests in debug,
# the tests in release, cargo deny and the doctests on the nightly toolchain of the image in
# parallel, as the separate jobs of the CI. Each job builds in a --target-dir of its own under a
# temporary directory in /tmp, removed at the end on success, failure or interruption; the target/
# of the repository is not touched. The jobs run at nice 10, each in a session of its own, so an
# interruption stops every process of a job before the directory is removed.
#
# Usage: tools/ci-local.sh [workspace]   (default: the repository that holds this script)
# Outside the box, the script runs itself again inside the Distrobox named by VECTIS_BOX
# (default: vectis-dev). Exit status: 0 when every job passes; 1 when a job fails; 2 when the
# workspace has no Cargo.toml or VECTIS_NIGHTLY, set in the box, is unset.
set -uo pipefail

if [[ -z "${CONTAINER_ID:-}" && ! -f /run/.containerenv ]]; then
    exec distrobox enter --no-tty --name "${VECTIS_BOX:-vectis-dev}" -- "$0" "$@"
fi

repo="${1:-$(git -C "$(dirname "$0")" rev-parse --show-toplevel)}"
cd "$repo" || exit 2
if [[ ! -f Cargo.toml ]]; then
    echo "ci-local: $repo has no Cargo.toml; the workspace enters with the first crate." >&2
    exit 2
fi
if [[ -z "${VECTIS_NIGHTLY:-}" ]]; then
    echo "ci-local: VECTIS_NIGHTLY is unset; it names the nightly toolchain of the box." >&2
    exit 2
fi

work=$(mktemp -d /tmp/vectis-ci.XXXXXX)
# Only the trap on EXIT below invokes cleanup, and ShellCheck "is currently bad at figuring out
# functions that are invoked via trap" (https://www.shellcheck.net/wiki/SC2329).
# shellcheck disable=SC2329
cleanup() {
    local -a pids
    local p
    mapfile -t pids < <(jobs -pr)
    # Each job leads a process group of its own (setsid in parallel), so the negative id stops
    # cargo and the compilers and tests it started, not only the shell of the job.
    for p in "${pids[@]}"; do
        kill -- "-$p" 2>/dev/null
    done
    wait 2>/dev/null
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

echo "== fmt"
if ! nice -n 10 cargo fmt --all --check; then
    echo "ci-local: cargo fmt --all --check failed" >&2
    exit 1
fi

names=(clippy check test-debug test-release deny nightly-doc)
# nice runs a program, not a function, so parallel hands run_job to a child bash through
# declare -f; ShellCheck does not see that call (https://www.shellcheck.net/wiki/SC2329).
# shellcheck disable=SC2329
run_job() {
    case "$1" in
        clippy) cargo clippy --workspace --all-targets --locked --target-dir "$work/clippy" ;;
        check) cargo check --workspace --locked --target-dir "$work/check" ;;
        test-debug) cargo test --workspace --locked --target-dir "$work/debug" ;;
        test-release) cargo test --workspace --locked --release --target-dir "$work/release" ;;
        deny) cargo deny --locked check ;;
        nightly-doc)
            cargo +"$VECTIS_NIGHTLY" test --doc --workspace --locked \
                --target-dir "$work/nightly-doc"
            ;;
        *)
            echo "ci-local: no job is named $1" >&2
            return 2
            ;;
    esac
}

parallel() {
    local n
    declare -gA pid
    for n in "${names[@]}"; do
        nice -n 10 setsid bash -c "$(declare -f run_job); work='$work'; run_job $n" \
            >"$work/$n.log" 2>&1 &
        pid[$n]=$!
    done
    declare -gA rc
    for n in "${names[@]}"; do
        wait "${pid[$n]}"
        rc[$n]=$?
    done
}

echo "== in parallel: ${names[*]}"
TIMEFORMAT='%R %U %S'
{ time parallel; } 2>"$work/time"
peak=$(du -sh "$work" | cut -f1)
read -r real user sys <"$work/time"
cpu=$(awk -v r="$real" -v u="$user" -v s="$sys" -v n="$(nproc)" \
    'BEGIN { printf "%.0f", 100 * (u + s) / r / n }')

failed=0
for n in "${names[@]}"; do
    if [[ ${rc[$n]} -eq 0 ]]; then
        echo "   ok      $n"
    else
        echo "   FAILED  $n (exit ${rc[$n]})"
        failed=1
    fi
done
for n in "${names[@]}"; do
    if [[ ${rc[$n]} -ne 0 ]]; then
        echo
        echo "--- $n (last 60 lines)"
        tail -n 60 "$work/$n.log"
    fi
done
echo
echo "time ${real}s, mean CPU ${cpu}% of $(nproc) threads, ${peak} in /tmp, removed."
exit "$failed"
