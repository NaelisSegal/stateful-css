# C12 goal · A self-hosting compiler for a Rust subset

Build a compiler written in the Rust subset it accepts. Run it on the
HTML/CSS computer and use it to compile its own source to a new executable.
It worked on 17 December 2026: the [small compiler](../rust/README.md#compiling-itself) compiled
its own source on the [clocked computer](../c12-clock/README.md)'s page, word for word.

## Language target

Keep the compiler source valid Rust. Check supported programs against rustc
with the same integer semantics. Document restrictions, including any Rust
checks the compiler omits.

* Use enums with payloads for tokens and syntax nodes.
* Use exhaustive `match` expressions that bind the values inside variants.
  Reject a missing case unless a catch-all covers it.
* Start with a small trait system. Allow a trait method, an `impl` for each
  concrete type, and calls resolved at compile time. Test two types with
  different implementations and reject a missing implementation.

One useful test is to give tokens and instructions a shared `width` method.
The lexer can count source characters and the emitter can count machine words.
Use these features in the compiler itself where they help.

These are the minimum for the compiler to be written in its own language, not
the limit. After it compiles itself, add as much of Rust as will fit, using the
compiler to build each new version of itself:

* Generics, with traits as bounds.
* Ownership and moves, then a borrow checker that rejects programs rustc
  rejects for the same reason. Start with borrows inside one function.
* Whatever the compiler's own source would be better for having.

## What counts as proof

1. Document how the initial compiler A was built. An external seed is fine.
2. Run A on the CSS CPU with the compiler source as input. The page must
   produce a complete executable B, including any assembly and address fixups.
3. Boot B and compile the same source again to produce C. Verify that B and C
   match word for word, including their lengths. A may differ.
4. Change a compiler diagnostic in the source, rebuild it and run the result
   on an invalid program. Show the changed diagnostic. Keep the source, output
   and reproduction steps so someone else can repeat the experiment.

Prefer transferring control to B in the page. If a fresh page is needed, a
copier may transfer the finished words unchanged into a fixed boot template.
It may also copy source verbatim. It must never parse the program, assemble,
resolve labels, relocate code or repair output. Publish the copier and verify
that the boot image matches the emitted words. External comparisons are tests.

Describe a cross-page demo as “a self-hosting compiler for a Rust subset
running on a CPU built in CSS.” Disclose the transfer step. Reserve “the
entire bootstrap runs inside one page” for a demonstration that does so.
