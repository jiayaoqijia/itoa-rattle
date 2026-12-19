# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `itoa`

By David Tolnay, under the [MIT](licenses/itoa/LICENSE-MIT) or [Apache-2.0](licenses/itoa/LICENSE-APACHE) license, as you
choose.

| Files | Follow |
|:--|:--|
| `itoa/src/lib.rt` | The interface of version 1.0.19, in its `src/lib.rs`: the names and what `format` does |
| `tests/oracle/src/main.rs` | The cases of its own tests |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE).

| Files | Come from |
|:--|:--|
| `itoa/src/digits.rt`, `itoa/proofs/Digits.antt`, parts of `itoa/proofs/Text.antt` | The functions that write two, four and eight digits, and their proofs, with changes |

Rattle adapted these functions from Rust's standard library, which is under [MIT](licenses/rust/LICENSE-MIT) or
[Apache-2.0](licenses/rust/LICENSE-APACHE).

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Another `itoa` in Rattle

[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/itoa) has one, with a proof about the length of the text. Nothing here
comes from it.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
