# itoa-rattle

Integers to decimal text in [Rattle](https://github.com/anthropics/rattle), with the interface of the
Rust crate [`itoa`](https://github.com/dtolnay/itoa): `Buffer::new`, `Buffer::format` and the trait
`Integer`, for `u8` to `u128`, `i8` to `i128`, `usize` and `isize`.

```rust
let mut buffer = itoa::Buffer::new();
let shown = buffer.format(1234);
```

**Status: proved.** `bazel build` checks the proofs of every contract below, and it passes with Rattle
`3237c1496` on x86-64 Linux. There are no axioms and no unproved functions in this repository. The
proof rests on Rattle itself and on the specification.

## What the contracts say

[`itoa/specs/Lib.antt`](itoa/specs/Lib.antt) says what the decimal text of an integer is:

- It is one or more digits that read as the number in base ten.
- It has no zero in front, unless it is just `0`.
- A negative integer has a minus sign, and then the text of its size.

`format` promises such a text for every integer of every type, and that it is no longer than
`MAX_STR_LEN`. Nothing panics, overflows or reads outside an array, and every call ends.

Two theorems in [`itoa/proofs/Text.antt`](itoa/proofs/Text.antt) show that this is all there is to say:
`one_text` proves that no integer has two such texts, and `parses_back` that a parser with the contract
of Rattle's `str::parse` reads the same integer back.

## What it doesn't do

- `Buffer::new` sets its 40 bytes to zero. The Rust crate leaves them uninitialised.
- `Integer` isn't sealed. Another type can implement it, if it proves the same of its texts.

## Tests

The proved program gives the text of the Rust crate 1.0.19 for 388,064 integers. Among them are every
integer of 8 and 16 bits, the ends of each type's range, the numbers around each power of 2 and of 10,
and the cases of the crate's own tests.

```sh
bazel build //itoa //tests/vector_test
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/itoa.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/itoa.txt
```

As a check on the contracts, eight bugs were planted one at a time, and the build refused each of them: a wrong pair in the table
of digits, a loop that ends too early, a zero in front, the negation of the lowest integer, a
`MAX_STR_LEN` that is too short, a plus for a minus, a text that starts too late and two groups of
digits swapped.

Rattle's compiler runs on x86-64 Linux. Set the path of your Rattle checkout in `MODULE.bazel` first.

## Speed

Nanoseconds for one call, the best of three runs, on a shared cloud machine (Intel Xeon at 2.2 GHz).
`rust` is `itoa` 1.0.19, compiled by rustc 1.75 with LTO.

| Integer | this | rust |
|:--|--:|--:|
| `0u64` | 2.7 | 3.0 |
| `4294967295u64` | 8.4 | 7.6 |
| `u64::MAX` | 14.1 | 12.6 |
| `i64::MIN` | 17.8 | 12.6 |
| `0i16` | 4.2 | 4.2 |
| `i16::MIN` | 5.3 | 6.1 |
| `1234567u32` | 6.1 | 7.3 |
| `0u128` | 4.6 | 2.0 |
| `u128::MAX` | 45.8 | 31.0 |
| `u64`, random lengths | 7.8 | 7.2 |

Short integers are about as fast as with the Rust crate, and the longest up to 1.5 times as slow. A zero
of 128 bits takes twice as long, since the Rust crate has a case of its own for it.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## Licence

MIT or Apache-2.0, as you prefer. The functions that write two, four and eight digits and their proofs
follow those of Rattle's own library, which is under Apache-2.0.
