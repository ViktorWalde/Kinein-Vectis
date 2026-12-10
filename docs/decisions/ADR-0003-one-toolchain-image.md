# ADR-0003: One toolchain image for the CI and the development box

Owner: why the CI and the development of the IDE run the same toolchain image, what it holds, and
how it is consumed and changed. The toolchain it pins is in
[toolchain and build](../engineering/toolchain-and-build.md); the jobs that run in it, in
[gates](../engineering/gates.md#the-ci).

- **Status:** accepted.
- **Decided by the maintainer:** 2026-12-09 (one Fedora 45 image for the CI of Kinein Vectis and of
  Kinein Fulcrum, and a Distrobox made from the same image for local work; the linters of the
  documents enter with it); extended on 2026-12-10 with the tools of P09, P16 and P19.

## Context

- **A gate must fail in the same place where it is written and where it is enforced**
  ([gates](../engineering/gates.md)). Each job of the CI runs the same `cargo` commands a
  contributor runs, so the two must run the same rustc, Clippy and rustfmt: a new Clippy can add a
  finding, and warnings are denied (NFR-QUA-01).
- **A GitHub runner is not the machine of reference**
  ([constraints](../product/constraints.md#the-machine-of-reference)). Installing the toolchain on
  each run repeats a download per job and leaves the rest of the runner's system as it comes.
- **rustc links through the system C compiler.** In the image without `gcc`, `cargo build` of an
  empty binary fails with "linker `cc` not found" (measured on 2026-12-09).

## Decision

1. **One OCI image,** defined in `container/Containerfile`, on `fedora:45` pinned by digest. It
   holds rustup and the toolchain of the machine of reference (Rust 1.100.1, the minimal profile,
   Clippy, rustfmt, rust-analyzer and rust-src), `gcc` as the linker rustc calls, and the linters
   of the repository: actionlint for the workflows, markdownlint-cli2 and typos for the
   documents. It also holds the test tools cargo-mutants, cargo-deny and cargo-fuzz, and
   `nightly-2026-12-09` with Miri and rust-src, named by `VECTIS_NIGHTLY`, with the sysroot of
   Miri built in `MIRI_SYSROOT`. A binary missing from Fedora is downloaded with a fixed version
   and SHA-256.
2. **The toolchain inside is closed.** A `rust-toolchain.toml` that names another version fails
   instead of downloading it: `RUSTUP_AUTO_INSTALL=0` for root, and a `RUSTUP_HOME` that no other
   user can write. A new version of Rust is a new image.
3. **The workflow `.github/workflows/toolchain-image.yml` builds, tests and publishes it** to
   GHCR, on a change of `container/`. Only that job gets `packages: write`; the workflow starts
   from `permissions: {}`. Its smoke test checks every tool, links a binary with no network,
   checks that rust-analyzer resolves the standard library, that another toolchain is refused,
   and that Miri and AddressSanitizer each report a defect planted for them.
4. **The image is consumed only by digest**
   (`ghcr.io/viktorwalde/kinein-vectis-toolchain@sha256:…`), by the `container:` of each job of
   the CI and by the Distrobox `vectis-dev`. The tags `latest` and the commit SHA only help to find
   it.
5. **Local work uses the Distrobox `vectis-dev`,** made from that digest. The home directory is
   shared, so the paths of the sources and of `target/` are the same inside and outside the box,
   and the editor on the host runs `cargo` and rust-analyzer through it.

`gcc` in the image is the linker, and `gcc-c++` compiles only the libFuzzer runtime that the build
script of `libfuzzer-sys` builds for cargo-fuzz. Neither compiles code of the IDE, so item 5 of
[ADR-0001](ADR-0001-rust-and-slint.md) holds: CMake, clangd, GCC and Clang as tools of the C and
C++ levels belong to the requirements, not to this image.

## Reasons

| Decision | Reason | Source |
| --- | --- | --- |
| 1, 4 | The same rustc, Clippy and rustfmt in the CI and on the machine of reference: inside the image, `rustc -V`, `cargo clippy -V`, `rustfmt -V` and `rustup -V` give 1.100.1, 0.1.100, 1.11.0 and 1.29.3, the versions of [constraints](../product/constraints.md#the-machine-of-reference) | Measured on 2026-12-09 |
| 1, 5 | rust-analyzer of the version of rustc, which reads the standard library from rust-src: one on the host would read the sysroot of another toolchain | Measured on 2026-12-09: `rust-analyzer --version` gives 1.100.1, and with no network it reports `expected String, found usize` on `let n: String = Vec::<u8>::new().len();` |
| 1 | rustc needs `cc` to link a binary | Measured on 2026-12-09, above |
| 1 | The tools of P09, P16 and P19 in the image: a check runs the same tool in the CI and in the box, and Miri downloads nothing at run time | The maintainer's decision of 2026-12-10; measured on 2026-12-10: in the image, `cargo +"$VECTIS_NIGHTLY" miri run --offline` reports "Undefined Behavior" on an out-of-bounds read, and `cargo fuzz run` reports "AddressSanitizer: heap-use-after-free" on a use after free |
| 1 | Fedora 45, the base of the image of Kinein Fulcrum: one base and one way of working for both projects | The maintainer's decision of 2026-12-09 |
| 2 | `RUSTUP_AUTO_INSTALL`, "When set to `1`, installs the active toolchain when it is absent. Set this value to `0` to disable automatic installation"; a silent download would change the toolchain without a commit | [rustup environment variables][rustup-env]; measured on 2026-12-09: `toolchain '1.0.0-x86_64-unknown-linux-gnu' is not installed` |
| 3 | The workflow is part of the supply chain: each action pinned by its full SHA, the token read-only by default | [Threat model](../architecture/threat-model.md#the-build-and-the-shipped-binary); [gates](../engineering/gates.md#the-ci) |
| 4 | A tag can move without a commit of the repository; a digest "uniquely identifies content by taking a collision-resistant hash of the bytes" | [OCI descriptor][oci-digest] |
| 5 | A box that shares the home directory keeps the terminal and any editor on the same paths, which a container with a home of its own does not | Measured on 2026-12-09 with Distrobox 1.8.2.5: inside a box, `$HOME` is `/home/<user>` and a file of the repository has the same inode as on the host |

## Rejected alternatives

- **The toolchain installed on the runner on each job:** a download per job, and the linters and
  the rest of the system in the versions of the runner, not of the machine of reference.
- **An editor's development container:** it ties the work to one editor and gives the container a
  home directory of its own.
- **A version pinned per RPM:** the Fedora repositories do not keep old versions; the digest of
  the published image pins the whole set.
- **The image consumed by tag:** the CI would change without a commit.

## Consequences

- **A failure of the CI reproduces locally** with `distrobox enter vectis-dev`.
- **A change of toolchain is one commit:** edit `container/`, publish, then change the digest in
  the CI and recreate the box. The new version of Rust also follows
  [toolchain and build](../engineering/toolchain-and-build.md#the-toolchain).
- **The performance is still measured only on the host** of the machine of reference, in the
  release build ([test strategy](../engineering/test-strategy.md#performance)): the image pins the
  toolchain, not the machine.
- **The libraries of Slint are not in the image.** They enter with the adoption of `slint`.
- **Accepted cost:** an image of 2.29 GB, the sum of the layers `podman history` lists for the
  published digest; the layer of the nightly toolchain and Miri is 0.80 GB of it, and
  cargo-mutants, cargo-deny and cargo-fuzz are 0.02 GB (measured on 2026-12-10 with podman 6.2.1,
  whose `podman image ls` reports 2.37 GB for the same digest). The CI depends on GHCR.

## NOT VERIFIED

- The time of the publish job and of pulling the image on a GitHub runner.
- The packages of `markdownlint-cli2` that npm resolves: npm installs it without a lock file, so
  only the digest of the published image pins them.

[rustup-env]: https://rust-lang.github.io/rustup/environment-variables.html
[oci-digest]: https://github.com/opencontainers/image-spec/blob/main/descriptor.md#digests
