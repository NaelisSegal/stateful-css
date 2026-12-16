# A computer in CSS

A processor, its memory and an assembler, worked out by CSS. The pages have no JavaScript. They run
on the same engine as chess and the database (`engine/`): the data is the registers and memory, and
a click runs a batch of instructions.

- [`c12/`](c12/README.md): the current computer. 16-bit words, 4,096 words of writable memory, 16
  registers, subroutine calls, and up to 216 instructions a click. Its assembler is written in its
  own machine code: you type a program with the on-screen keys, the computer turns it into machine
  code in its memory, and then runs it.
- [`c16/`](c16/README.md): the first version, with 256 words of memory. It starts with a small maze
  game written in machine code, and you can change the program while it runs.
- [`c16-assembler/`](c16-assembler/README.md): the first assembler, on the first version.
- `tests/`: the same processors in plain JavaScript. The tests compare them with the pages after
  every click.

The [long-term goal](c12/GOAL.md) is a Rust compiler that runs on this computer and can compile
itself, starting with part of Rust and then growing. That isn't built yet. The assembler can't rebuild itself yet either.

It isn't the first processor in CSS: Lyra Rebane's [x86CSS](https://lyra.horse/x86css/) runs
compiled 8086 programs. It keeps going by itself with an animation clock. This one moves on when you
click, and you can undo each click.
