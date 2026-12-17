# The processor of the clocked computer

Built in CSS in [stage.css.in](stage.css.in) and [control.css](control.css). The
[reference model](../tests/processor.mjs) does the same in JavaScript, and the
[browser tests](../tests/c12-clock.mjs) compare the two. It replaces the
[C12 instruction set](../c12/README.md#instruction-set) on this page. C12
machine code doesn't run here. C12 source has to be assembled again, with LA
written as LW D, one digit after JR and CR, and MV 00 for NO.

## Registers and memory

* 65,536 words of 16 bits, addressed by word. Code and data share them, and all
  can be written. Addresses wrap at the end.
* Sixteen registers, R0 to RF. All are general. CL, CR and CX put the return
  address in RF. PU and PO use RE as the stack pointer.
* A store can change the very next instruction. Reads see all earlier writes.
* The text is separate, and programs can only read it. See [Text](#text).

Run starts at address 0. Restart, or any edit, sets the PC and the registers to
zero and RE to FFFF, chooses text file 0, and clears a fault. It leaves memory
as it is.

## Instructions

A, B and C are one hex digit, a register. K is one digit, II a byte, KK a
constant from 00 to 7F, DDD a distance and TTTT a whole word. Arithmetic wraps
to 16 bits. A distance is signed and counts from the next instruction.

| Source | Word | Effect |
|---|---|---|
| HL, WT, RT | 0001 to 0003 | Halt, wait for Run, jump to RF |
| CP | 0004 | Copy R3 words of memory from R1 to R2 |
| CT | 0005 | Copy R3 bytes of text from R1 to memory at R2, one to a word |
| JX T, CX T | 0006 TTTT, 0007 TTTT | Jump to or call T, anywhere |
| LW A T | 001A TTTT | Load a whole word |
| LN A | 002A | Set A to the length of the text file |
| TF A | 003A | Choose text file A, or a text in memory |
| JR A, CR A | 004A, 005A | Jump to or call the address in A |
| PU A, PO A | 006A, 007A | Push A, pop into A |
| KY A | 008A | Wait for a key and put its code in A |
| MV BC, NT BC | 01BC, 09BC | Set B to C, or to its complement |
| LT BC, SL BC, EQ BC | 02BC, 03BC, 0CBC | Set B to 1 or 0 for unsigned B < C, signed B < C, B = C |
| AN BC, OR BC, XR BC | 04BC to 06BC | Set B to the AND, OR or XOR of B and C |
| SH BC, SR BC | 07BC, 08BC | Shift B left or right by the low four bits of C |
| TX BC | 0ABC | Set B to the text byte at C, or zero past the end |
| BE BC T, BN BC T | 0BBC TTTT, 0DBC TTTT | Jump to T if B = C, if B ≠ C |
| BL BC T, BA BC T | 0EBC TTTT, 0FBC TTTT | Jump to T if B < C, if B ≥ C, unsigned |
| LI A II | 1AII | Load a byte |
| AW ABC T | 2ABC TTTT | A = B + C + T. With R0 as C, it is B plus a whole word |
| AI A II | 3AII | Add a signed byte to A |
| LD ABK, ST ABK | 4ABK, 5ABK | Read A from, or store it at, B plus K |
| AD, SU, MU, DV, MD ABC | 6ABC to AABC | A = B + C, B − C, B × C, B ÷ C, remainder. Dividing by zero gives zero |
| JZ A II, NZ A II | BAII, CAII | Jump by II if A is zero, or isn't |
| JP DDD, CL DDD | DDDD, EDDD | Jump or call up to 2,048 words back or 2,047 on |
| IE A KK T, IN A KK T | FAKK TTTT, FA(KK+80) TTTT | Jump to T if A = KK, if A ≠ KK |

Every other word, including 0000, is a fault. So a jump into empty memory stops
at once. `MV 00` does nothing.

**Compare and jump** is one instruction because it is what a compiler does most.
In the old assembler's own run it would save 25% of all instructions. A Rust
`match` is a load and a row of IEs.

**JP and CL** are distances, so code that uses them can be moved. They used to
reach only the first 4,096 words.

## The stack

RE starts at FFFF, which means empty, and grows down. PU takes one from RE and
stores there. PO loads from RE and adds one. `PU E` stores the old RE. `PO E`
keeps the value it loaded.

RE is an ordinary register, so a function can make room for its locals and reach
them:

```
:FN
PU F          ; the return address, if this calls anything
AI E FD       ; three locals
ST 1E0        ; the first
CL @GN
LD 1E0
AI E 03
PO F
RT
```

PU faults when RE is E000 or lower, so the stack holds 8,191 words and a frame
that went too far is caught at the next PU. PO faults at FFFF. Loads and stores
aren't checked. A program that wants RE for something else can have it.

The word at FFFF is never part of the stack. The panel shows it as the output.

## Text

Up to 16 files of up to 65,535 bytes each, so a compiler's source can be split
into files as Rust's modules are. TF chooses one, LN gives its length, and TX and
CT read it. Offsets start at zero. A zero byte is data: LN tells it from the end.
A file that isn't there has length zero.

No address reaches the text, so nothing a program does can spoil it, and it
costs nothing until it is read.

The on-screen keys add to and delete from the end of file 0. What is typed is
kept in memory lines past word 65,535, where no address reaches either. The
machine remembers how much of the original file is left in front of it. Typing
restarts the processor, and waits while a program runs. The files come with the
page and the typing is replayed from the clicks, so Undo and reopening a saved
page bring back the same text.

From 16 on, the number for TF is the address of a text in memory: a word with its
length, then a word for each character. LN and TX read it like a file, so a
compiler can read what was just typed. TX doesn't look where it ends, so there
should be zeros after it. CT from one is a fault.

## Keys

KY stops until a key is clicked. A key with a character gives that character.
Backspace is 8, Clear 12, Previous and Next 17 and 18, and the two keys for 4,096
words 19 and 20. Run and Step choose between running and stepping, as always, and
Restart restarts. While a program waits, the keys don't change the text.

## Block copy

CP works as if it read everything before it wrote anything, so the two places
can overlap. CT adds a zero high byte. Both leave the registers as they were.
A count of zero does nothing. If any word is past the end of memory or of the
text, it is a fault and nothing is copied.

Each clock step copies 16 whole memory lines, 96 words. The instruction counts
as one, when the last word is done. Step waits for all of it. A copy that writes
over its own opcode still finishes.

## Faults

| Fault | Message |
|---|---|
| 1 | Not an instruction |
| 2 | Stack full |
| 3 | Stack empty |
| 4 | Copy out of range |

The machine stops on the instruction. Memory, registers and the count are as
they were before it. The fault stays until Restart or an edit.

## The assembler

[assembler.asm](assembler.asm) is written in its own language and runs on this
processor. A line is a two-letter mnemonic and its hex digits. Spaces don't
matter, and `;` starts a comment. Only capitals are read outside comments.

* `:A`, `:A1` or `:AB`, alone on a line, names the next instruction. `@A1`
  gives its address, or the distance to it in JZ, NZ, JP and CL.
* `DW HHHH` or `DW @A` puts in a word.
* `AT HHHH` says what address the next word will have when it runs. It doesn't
  move the output.

It reads file 0 twice, puts the program at 0800 with a halt after it, and waits.
Run then jumps to 0800. A program can be 53,248 words. Errors stop with the line
in RC and a code in RD: 1 syntax, 2 label used twice, 3 unknown label, 4 unknown
mnemonic, 5 jump too far, 6 program too long.

Labels are kept at DC00 to DFC1. D800 to DBFF has to stay zero: the assembler
copies it over the old labels. Wherever it is started, the assembler first moves
itself to 0.

### Assembling itself

[boot.hex](boot.hex) is the assembler's machine code. A small assembler in
JavaScript, [seed.mjs](seed.mjs), made the first one. On the page, the assembler
turns its own source into the same words, the copy takes over, and does it again
with the same result. From the repository root:

```sh
C12_SOURCE=computer/c12-clock/assembler.asm node computer/c12-clock/build.mjs
C12_SOURCE=computer/c12-clock/assembler.asm node computer/tests/c12-clock.mjs itself
node computer/c12-clock/build.mjs        # back to the demo
```

## Limits

* One text file can't pass 65,535 bytes, and they can't be written by a program.
* Code, output, tables and stack share 65,536 words.
* Storing gets a little slower as more of memory is written. See
  [the timings](README.md#timings).
