# Contributing to tempora

Thank you for helping improve `tempora`. This guide explains how to report a problem, set up the project, and get a change merged.

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). To report a security issue, follow the [security policy](SECURITY.md) and do not open a public issue.

## Project Principles

Every review comes back to these, so read them before you write code. The [crate documentation](https://docs.rs/tempora) covers the layers, profiles and bounds in more detail.

- **The standards decide.** The crate reads the durations of ISO 8601-1 and the duration datatypes of XSD 1.1 Part 2. A change to what it reads, writes or compares cites the clause that requires it.
- **Nothing is rounded.** Every number keeps its exact value, and a number that does not fit its type is an error.
- **The public API is a contract.** Every public item is a SemVer commitment.
- **`no_std`, no allocation.** The crate and its dependencies build without `std` and never allocate.
- **No panics a caller can reach, no global state, no `unsafe`.**

## Reporting a Bug

Open an issue that gives

- the crate version and the Cargo features you enabled
- a minimal code sample that reproduces the problem, with the text it reads
- what you expected and what happened
- if the crate disagrees with a standard, the clause and the text that says so

If another library reads a duration differently, check the standard first. The crate follows the standard, not other implementations.

## Proposing a Change

Open a pull request directly for a bug fix or a documentation fix.

Open an issue first for new functionality, a new public item, a new dependency or a breaking change, so the design is agreed before the code is written.

## Setting Up

The toolchain is pinned in `rust-toolchain.toml`, and `rustup` installs it on first use. Formatting needs nightly `rustfmt`, because `rustfmt.toml` uses unstable options. The MSRV check needs Rust 1.88.0, the `rust-version` in `Cargo.toml`, and the `no_std` check needs the `thumbv7em-none-eabihf` target. The other checks need three tools.

```sh
rustup toolchain install nightly --profile minimal --component rustfmt
rustup toolchain install 1.88.0 --profile minimal
rustup target add thumbv7em-none-eabihf
cargo install --locked taplo-cli cargo-deny cargo-machete
```

The only feature is `serde`, off by default.

## Before You Open a Pull Request

Each check below runs in CI and must pass with no warnings.

| Check | Command |
| --- | --- |
| Format | `cargo +nightly fmt --check` |
| TOML format | `taplo fmt --check` |
| Clippy | `cargo clippy --all-targets --locked -- -D warnings`, once with `--no-default-features` and once with `--all-features` |
| MSRV | `cargo +1.88.0 check --locked`, once with `--no-default-features` and once with `--all-features` |
| `no_std` | `cargo check --target thumbv7em-none-eabihf --locked`, once with `--no-default-features` and once with `--all-features` |
| Tests | `cargo test --all-features --locked` |
| Examples | `cargo run --all-features --locked --example NAME` for each file in `examples/` |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked` |
| Licences, advisories, bans and sources | `cargo deny check` |
| Unused dependencies | `cargo machete --with-metadata` |

The lint levels in `Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `.taplo.toml` and `deny.toml` are project policy. Fix the code and leave the lint alone. Do not lower a level or add `#[allow(...)]` or `#[expect(...)]`. If you think a lint is wrong for one specific case, say why in the pull request.

## Tests

- Tests use the public API and live in `tests/integration/`, in the module of the layer they cover.
- A syntax error is tested with its position and the tokens it expects there.
- Each profile is checked against regular expressions of its grammar, over generated and random text. Those of the XSD profiles come from XSD 1.1 Part 2 3.3.6.2, 3.4.26.1 and 3.4.27.1. A change to what a profile accepts changes its expressions in the same pull request.
- Every value round-trips through its canonical text, and no text makes a parser panic.
- The examples in the README run as documentation tests, but only with `--all-features`.
- The order of `xsd::Duration` is checked against the instants jiff reaches from the four reference dates of XSD 1.1, and past jiff's years against the timeline of XSD 1.1.
- The value of every accepted XSD text is checked against the lexical mapping of XSD 1.1 Part 2 E.2, and the canonical text of XSD values against its canonical mapping.

## Benchmarks

```sh
cargo bench --bench parse
cargo bench --bench parse -- --warm-up-time 1 --measurement-time 3 --noplot
```

The second command is a shorter run without plots. Criterion draws plots only when gnuplot is installed. Both time XSD lexical forms and values, ISO 8601 durations beside jiff 1.1.1's `SpanParser`, the orders of `duration` and `dayTimeDuration` values, and the canonical text of both standards.

## Dependencies

- Every downstream build pays for a dependency, so add one only when the crate cannot do without it.
- A runtime dependency builds without `std`, does not allocate and brings in no procedural macro. Set `default-features = false` when its defaults turn on `std`, and list only the features the crate uses. Development dependencies may use `std`.
- Declare full versions (`1.2.3`, never `1` or `1.2`) and no range operators.
- Keep every dependency table in alphabetical order.
- Name a feature in kebab-case after what it enables, and enable optional dependencies with `dep:`.
- `Cargo.lock` is committed, and CI builds with `--locked`.

## Commits

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), written in lowercase. The types are `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `style`, `build`, `ci` and `chore`. Mark a breaking change with `!`, as in `feat(xsd)!: rename the order of durations`.

The changelog is generated from commit messages with `git-cliff`, and a commit that does not follow the format is left out of it.

## Pull Requests

- Keep a pull request to one concern.
- A change to an API updates every caller in the same pull request, and nothing is kept around for compatibility.
- A change to what the crate reads, writes or compares also updates [how it follows its standards](docs/standards.md).

## Licence

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under the [Apache License, Version 2.0](LICENSE-APACHE.md) and the [MIT licence](LICENSE-MIT.md), without any additional terms or conditions.
