# A computer in CSS

A processor, its memory and an assembler, worked out by CSS. The pages have no JavaScript. They run
from the local files in Chrome. The click-driven machines share the engine in `engine/` with chess
and the database. The clocked machine uses view timelines to advance automatically.

- [The clocked computer](c12-clock/README.md) runs by itself after one click. It has 65,536
  words of 16-bit memory, a stack, block copy and up to 16 read-only text files. Its
  [assembler](c12-clock/assembler.asm) can assemble itself in the page.
- [An operating system](os/README.md) for it, written in Rust: a command line, files, an editor,
  and a [Rust compiler](rust/README.md) that also runs in the page. You can write a program there,
  compile it and run it.
- [The 32-bit computer](c32/README.md), with 262,144 words of memory, the same operating system and
  a [bigger Rust compiler](rust32/README.md) with a borrow checker. You build its page yourself.
- [`c12/`](c12/README.md): the click-driven computer. 16-bit words, 4,096 words of writable memory, 16
  registers, subroutine calls, and up to 216 instructions a click. Its assembler is written in its
  own machine code: you type a program with the on-screen keys, the computer turns it into machine
  code in its memory, and then runs it.
- [`c16/`](c16/README.md): the first version, with 256 words of memory. It starts with a small maze
  game written in machine code, and you can change the program while it runs.
- [`c16-assembler/`](c16-assembler/README.md): the first assembler, on the first version.
- `tests/`: the same processors in plain JavaScript. The tests compare them with the pages after
  every click.

The [goal](c12/GOAL.md) was a Rust compiler that runs on this computer and can compile itself. The
[small compiler](rust/README.md) did that on the clocked computer's page on 17 December 2026. The
32-bit one has compiled itself on a JavaScript model of the processor, and not in Chrome yet.

It isn't the first processor in CSS: Lyra Rebane's [x86CSS](https://lyra.horse/x86css/) runs
compiled 8086 programs. It keeps going by itself with an animation clock. Here you can undo each input.
