<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">itoa-rattle</h1>

<p align="center">
  <strong>Integers to decimal text, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/dtolnay/itoa"><code>itoa</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20itoa%201.0.19-388%2C064%20integers-blue" alt="tested against itoa 1.0.19: 388,064 integers" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/dtolnay/itoa"><img src="https://img.shields.io/badge/port%20of-itoa-dea584?logo=rust&amp;logoColor=white" alt="port of: itoa" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

`itoa` writes an integer as decimal text into a buffer on the stack, without the heap and without `core::fmt`.
Serialisers such as JSON writers do this for every number.

```rust
use itoa::Buffer;

let mut buffer = Buffer::new();
assert!(buffer.format(1234) == "1234");
assert!(buffer.format(i64::MIN) == "-9223372036854775808");
```

| Claim | Basis |
|:--|:--|
| `format` writes the one decimal text that an integer has, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| The texts are those of the Rust crate, for 388,064 integers | **Tested** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/itoa)
has an `itoa` in Rattle too. Its contracts bound the length of the text. These say which text it is. Rattle's own
library also proves its integer formatting, and some of the code here [comes from there](THIRD_PARTY.md).

## Features

- **Proved for every integer of every type**, from `u8` and `i8` to `u128` and `i128`.
- **One right answer**: a theorem says that no integer has two texts that meet the contract.
- **It reads back**: another says that a correct parser gets the same integer from the text.
- **It never panics**, and every call ends.
- **The interface of the Rust crate**, and a similar [speed](#benchmarks) for most integers.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/itoa-rattle.git
cd itoa-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and compare them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/itoa.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/itoa.txt
```

The first build also checks the proofs of Rattle's standard library, and took 29 minutes on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "itoa_rattle")
local_path_override(module_name = "itoa_rattle", path = "../itoa-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@itoa_rattle//itoa",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails.
[`itoa/specs/Lib.antt`](itoa/specs/Lib.antt) says in 28 lines what the decimal text of an integer is.

```mermaid
flowchart LR
    src["<b>itoa/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>itoa/specs</b><br/>what a decimal text is"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>itoa/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Claim | Where |
|:--|:--|
| The text is one or more digits that read as the number in base ten. | `IsDecimal` in [`itoa/specs/Lib.antt`](itoa/specs/Lib.antt) |
| It has no zero in front, unless it is just `0`. | The same |
| A negative integer has a minus sign, and then the text of its size. | The same |
| `format` gives such a text for every integer of every type, and it is no longer than `MAX_STR_LEN`. | The contracts in [`itoa/src/lib.rt`](itoa/src/lib.rt) |
| No integer has two such texts. | `one_text` in [`itoa/proofs/Text.antt`](itoa/proofs/Text.antt) |
| A parser with the contract of Rattle's `str::parse` reads the same integer back. | `parses_back` in the same file |

Nothing panics, overflows or reads outside an array, and every call ends. There is one `unsafe` call, which turns the
digits into a `str`. The build asks for a proof that they are valid UTF-8.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`itoa/src/lib.rt`](itoa/src/lib.rt) and the 28 lines of [`itoa/specs/Lib.antt`](itoa/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 145 | 48 | 646 |

That is more than four lines of proof for each line of code. Most of them are about division: that four digits from one
division, or eight from a group, are the digits of the whole number. A reader can skip them, since the build checks
them. The contracts and the specification have to be read.

## Design

The digits are written from the last to the first, at the end of a buffer of 40 bytes. Four digits come from one
division, and a table has the text of each number below 100.

```mermaid
flowchart LR
    n["-1234567"] -- "its size" --> a["1234567"]
    a -- "% 10,000" --> d4["<b>4567</b><br/>two pairs<br/>from the table"]
    a -- "/ 10,000" --> b["123"]
    b -- "% 100" --> d2["<b>23</b><br/>a pair<br/>from the table"]
    b -- "/ 100" --> d1["<b>1</b>"]
    d1 --> text["-1234567<br/>at the end of the buffer"]
    d2 --> text
    d4 --> text
    n -- "is negative" --> sign["<b>-</b>"] --> text
    classDef digits fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class d4,d2,d1,sign digits
```

Dividing an integer of 128 bits is slow, so it's first cut into groups of eight digits with divisions of 64 bits.

## API

| Item | Meaning |
|:--|:--|
| `Buffer::new()` | A buffer of 40 bytes, on the stack |
| `buffer.format(i)` | The text of `i`, as a `&str` that borrows the buffer |
| `Integer` | The trait of `u8` to `u128`, `i8` to `i128`, `usize` and `isize` |
| `Integer::MAX_STR_LEN` | The length of the longest text of that type |

### Differences from the Rust crate

- `Buffer::new` sets its 40 bytes to zero. The Rust crate leaves them uninitialised.
- `Integer` isn't sealed. Another type can implement it, if it proves the same of its texts.

## Use it with an AI model

[`skills/itoa-rattle`](skills/itoa-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what `format` promises, and
how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/itoa-rattle
/plugin install itoa-rattle@itoa-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/itoa-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write these totals as decimal text without allocating, and prove that they fit in 20 bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`itoa/src`](itoa/src) | The code, with its contracts |
| [`itoa/specs`](itoa/specs) | What the decimal text of an integer is |
| [`itoa/proofs`](itoa/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes the test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that checks them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program gives the text of the Rust crate 1.0.19 for 388,064 integers. Among them are every integer of 8
and 16 bits, the ends of each type's range, the numbers around each power of 2 and of 10, and the cases of the crate's
own tests. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a wrong pair in the table of digits
- a loop that ends too early
- a zero in front
- the negation of the lowest integer
- a `MAX_STR_LEN` that is too short
- a plus for a minus
- a text that starts too late
- two groups of digits swapped

</details>

## Benchmarks

Nanoseconds for one call, and the lower the better. `Rust` is `itoa` 1.0.19, compiled by rustc 1.97 with LTO. A Rattle
program always needs a processor with AVX2, and Rust's default is any x86-64, so there is a column for each.

| Integer | This crate | Rust, with AVX2 | Rust, as it comes |
|:--|--:|--:|--:|
| `0u64` | **2.6** | 3.0 | 3.0 |
| `4294967295u64` | 8.3 | **7.4** | 8.5 |
| `u64::MAX` | 14.1 | **12.6** | 15.0 |
| `i64::MIN` | 17.8 | **12.4** | 13.5 |
| `0i16` | 4.2 | 3.0 | **2.6** |
| `i16::MIN` | 5.3 | **4.1** | 4.4 |
| `1234567u32` | 6.1 | **5.7** | 6.8 |
| `0u128` | 4.6 | 2.3 | **1.9** |
| `u128::MAX` | 45.2 | **30.3** | 30.7 |
| `u64`, random lengths | 7.6 | **7.3** | 8.2 |

These are the best of three runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
For most integers it's about as fast as the Rust crate. The longest ones take up to 1.5 times as long, and a zero of
128 bits twice as long, since the Rust crate has a case of its own for it. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source. For AVX2 in Rust, set `RUSTFLAGS="-C target-feature=+avx2"`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Does it write floats or other bases?

No, as in the Rust crate.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //itoa:itoa.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/itoa-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

itoa-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows [`itoa`](https://github.com/dtolnay/itoa) by David Tolnay, which is under the
[MIT](licenses/itoa/LICENSE-MIT) or [Apache-2.0](licenses/itoa/LICENSE-APACHE) license. The functions that write two,
four and eight digits, and their proofs, follow Rattle's own library, copyright 2026 Anthropic PBC, under
[Apache-2.0](licenses/rattle/LICENSE). It adapted them from Rust's standard library, which is under
[MIT](licenses/rust/LICENSE-MIT) or [Apache-2.0](licenses/rust/LICENSE-APACHE). Their authors have no part in this
port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
