# Rust on C32

This is the [small Rust compiler](../rust/README.md) ported to the
[32-bit CSS computer](../c32/README.md). The original compiler and its
tests still target C12. The C32 sources in [compiler/](compiler/main.rs)
are regular Rust and are also the files given to the CSS computer.
There is no translation of the compiler source at boot.

The language adds u32 and a 32-bit usize. A machine word, a reference and
a code address each occupy one slot. u8 and u16 have their own literal
limits, masks on narrow results and casts, and shift widths. The machine
API in [machine.rs](machine.rs) uses u32. The [prelude](prelude.rs) uses
word addresses and lengths. Arithmetic still has the original compiler's
release-style wrapping behavior. The host build disables overflow checks
because the compiler uses wrapping arithmetic for hashes and displacements.

## Memory during self-compilation

| Hex words | Use |
| --- | --- |
| 00000–1FFFF | compiler A and its tables, up to 131,072 words together |
| 20000–20004 | error, offset, file, code length, data length |
| 20005 | input file number or in-memory text address |
| 20010–37FFF | compiler B, up to 98,288 code words |
| 38000–3FFFE | stack |
| 3FFFF | output panel |

The [layout](compiler/place.rs) leaves 77,108 words free below the report
with the current 25,433 words of code and 28,531 words of tables. The
compiler can grow until either the first region or the output region fills.
The OS has a [separate layout](../c32/os.mjs).

A forward jump awaiting a target uses its second word as a link. That link
can now exceed B000 and look like a short jump. Pending short instructions
carry a tag outside the address range until patched. Placed functions store
absolute addresses, so a call to a library below a high program origin
works too. Name and member links have 12 bits each. The current tables
allow 2,048 slots each, 600 functions and 256 types. A type still has an
eight-bit identifier in several records. These are separate limits from RAM.

## What has run

* `node computer/tests/c32.mjs model` builds A with the host version,
  executes A on the model using the same source files and compares B with A.
  The model reproduced all 25,433 words in 39,953,496 instructions.
* `node computer/tests/c32.mjs compiler` boots A in Chrome with a short Rust
  program as input. It compares the result to the host compiler and checks
  the CSS machine against the model, including all 262,144 memory words.
* `node computer/tests/rust32.mjs` runs the existing examples adapted to the
  new machine API against rustc, checks mixed-width arithmetic and invalid
  literals, and runs a 67,031-word program with a high call target.
* `node computer/tests/c32.mjs itself` runs the full self-build in Chrome.
  This long run has **not** been verified to completion on C32.

## Plan for more Rust

These changes are future work. Keep testing each addition both with rustc
and with the compiler compiling itself. An unsupported case should produce
a diagnostic before a program runs.

1. **Signed integers and checked arithmetic.** Add i8, i16, i32 and isize,
   default unconstrained integer literals to i32 and represent negatives
   in two's complement. Use SL for comparison. Lower signed division through
   unsigned magnitudes with truncation toward zero and the dividend's sign
   for remainder. Trap division by zero and MIN divided by −1. For debug
   arithmetic, branch to the existing panic path on carry, signed overflow,
   invalid shifts and out-of-range products. Check multiplication against a
   divided bound before multiplying. Keep wrapping operations explicit in
   the compiler's hashes and jump arithmetic before enabling checks by default.
2. **Tuples and slices.** Reuse aggregate layout for tuple fields and
   patterns. Pass a slice as an address and element count. Check both ends
   of a subslice and scale offsets by the element's word size. Migrate
   strings, byte slices and prelude calls together so their layouts agree.
3. **Control flow and ownership.** Build a temporary graph per function
   with places for individual fields, reads, moves, writes and borrows.
   Resolve labelled break and continue to edges on the correct enclosing
   loop. Intersect definite initialization at joins for `let x;` and iterate
   loop edges until stable. Track live loans backwards from uses, reject
   overlapping mutable access and references escaping a local, and check
   reborrows and returned references. Reuse the space after each function.
4. **Closures and iterators.** Lower a closure to a capture struct and
   a function with an environment argument. Infer shared, mutable and
   by-value captures with the same place analysis. Specialize iterator
   state and `next` for concrete types, then implement adapters in the
   prelude. Measure code growth per specialization. Start with borrowed
   slice traversal, map and filter, including early exit and mutable captures.
