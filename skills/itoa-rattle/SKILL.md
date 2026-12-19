---
name: itoa-rattle
description: "Use itoa-rattle, a proved and fast integer-to-decimal-text conversion for Rattle that needs no heap. Use when Rattle code (.rt files) turns integers into text, as in JSON, CSV, logs, HTTP headers or protocol writers, when porting Rust code that uses the `itoa` crate, when `to_string` or `format!` on integers is too slow, or when a proof has to say what the text of a number is."
license: GPL-3.0-only
---

# itoa-rattle

It writes an integer as decimal text into a buffer on the stack, and is proved to write the right text.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `itoa-rattle`. If there is none, clone `https://github.com/jiayaoqijia/itoa-rattle.git` beside the
   project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "itoa_rattle")
   local_path_override(module_name = "itoa_rattle", path = "../itoa-rattle")
   ```

3. Add `"@itoa_rattle//itoa"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use itoa::Buffer;

let mut buffer = Buffer::new();              // 40 bytes on the stack
let text: &str = buffer.format(-1234_i64);   // borrows the buffer
out.extend_from_slice(text.as_bytes());
```

`format` takes every integer type from `u8` and `i8` to `u128`, `i128`, `usize` and `isize`. It never panics. Use one
buffer again and again, but copy the text out before the next `format`, since the text borrows the buffer.
`<u64 as itoa::Integer>::MAX_STR_LEN` is the length of the longest text of a type. There are no floats and no other bases.

## Prove with it

After `buffer.format(i)`, two facts are there:

- `known.format.ensures.text : specs.IsDecimal (number i) result.now`. It says that the text is the number's one decimal
  text: digits that read as the number, no zero in front, and a minus sign if it's negative.
- `known.format.ensures.short : length result.now ≤ MAX_STR_LEN`.

`IsDecimal`, `IsNatural` and `decimal_text` are in `Rattle.itoa.specs`. `number i` is `pos i` for the unsigned types, and
`i` itself for the signed ones, as an `ℤ`. The default tactic sees through all of them, so this needs no proof by hand:

```rattle
pub fn digits(number: u64) -> usize
    ensures { (1 ≤ result) × (result ≤ 20) }
{
    let mut buffer = Buffer::new();
    buffer.format(number).len()
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
