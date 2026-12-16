# Processor design for the clocked computer

This is a proposal for the next instruction set. [The executable model](../tests/processor.mjs)
checks the examples below. The current CSS machine already has the 64K RAM and the
16-bit PC, register-indirect addresses and return addresses. Its guest assembler
still targets the [C12 instruction set](../c12/README.md#instruction-set).

## Addressing

Addresses count 16-bit words. RAM contains exactly 65,536 writable words, shared
by code and data. The PC, all sixteen general registers (including writable R0)
and RF link values are 16 bits. Fetch, relative branches and base-plus-offset
addressing wrap modulo 65,536. A store can change the very next instruction.
Reads see earlier writes in program order, including writes in the current clock step.

Keep the old one-word encodings. In particular Dxxx, Exxx and Fxxx still name
0000–0FFF, even when fetched above 0FFF. A full address can already be built
with LI and HI and used with JR, CR, LD or ST. Give the assembler three
two-word forms for fixed addresses anywhere in RAM. Read the second word
through the usual store forwarding path. A label following one of these forms
advances by two words. Each form retires as one instruction.

| New mnemonic | Hex words | Effect |
| --- | --- | --- |
| JX target | 0006 tttt | Jump to tttt |
| CX target | 0007 tttt | Set RF to the address after both words and jump to tttt |
| LW A value | 001A vvvv | Set RA to the entire second word |
| LN A | 002A | Set RA to the source length in bytes |
| TX A B | 0DAB | Read source byte at the old RB into RA, zero-extended |
| CP | 0004 | Copy R3 RAM words from R1 to R2 |
| CT | 0005 | Copy R3 source bytes starting at R1 into RAM starting at R2, one byte per word |
| PUSH A | 0E0A | Decrement SP, then store RA at SP |
| POP A | 0F0A | Load RA from SP, then increment SP |

A and B each denote one register digit. Reserve the other unused encodings
for later extensions. The existing assembler can emit test images with DW.
Use explicit long forms for forward labels so the first pass knows their sizes.

## Source input

Keep text in a separate read-only space. The editor supplies at most 65,535
bytes, verbatim, with offsets starting at zero. The length fits in one register.
An embedded zero is data. TX returns zero at or past the end. LN distinguishes
that case. No guest address aliases the text, even via a wrapped ST, a stack
operation, a block copy or an instruction fetch. Loading the next compiler
image into RAM therefore cannot destroy its input.

The editor can replace the text while stopped. It restarts execution and
cancels pending copies. Input queued while running waits for a stop, as on
the current clock. Save the original bytes with the boot image and replay
the same editor actions on Undo or reopen. This requires a new assembler boot
image that reads with TX and LN. The current assembler reads mutable RAM at 0400.

## Copy in bounded steps

CP has memmove semantics. CT zero-extends each byte and always copies forwards.
Both preserve R1, R2 and R3. A zero count retires immediately. Compute the ends
with 17-bit arithmetic before any write. A RAM end greater than 10000 hex or
a text end past LN faults without modifying the destination. An end exactly
at 10000 hex is valid for RAM. These bounds apply to blocks only.

1. Latch source, destination, remaining count, input space and direction.
   For CP with source < destination < source + count, start at the last word
   and decrement. Otherwise start at the first word and increment.
2. Each stage consumes at most one read and one store slot. When the store
   log fills, commit it and carry the updated copy state on the clock bus.
   Hold the PC on the instruction and skip fetch while the copy is active.
   Even a copy that overwrites its own opcode must finish.
3. After the last word advance PC by one and count one retired instruction.
   Step waits for the entire copy. A freeze leaves the latch intact. Undo
   discards it and replays the surviving clicks from boot.

This needs no 65,536-way write port. A 17-word copy with an empty 16-store
log must cross at least one clock boundary.

## Stack and calls

SP is a separate 16-bit register. Reserve E000–FFFE by software convention.
FFFF is the empty pointer, leaving FFFF free for a memory-mapped output in a
future monitor. PUSH at E000 faults. POP at FFFF faults. Ordinary loads and
stores can still access stack RAM. A failed instruction halts at its own PC,
leaves memory, registers, SP and retirement count unchanged, and reports the
fault until Restart. Restart sets PC and general registers to zero, SP to
FFFF and clears faults, copy state and counts. It keeps RAM and text.

Forward SP between stages just like PC. PUSH uses the existing store port.
POP uses the existing load and register write ports. Calls still set RF and
RT still jumps through RF. A non-leaf function saves RF before another call
and restores it before RT. This avoids two memory accesses for a call.

## Test vectors

Run `node computer/tests/processor.mjs` from the repository root.

* With input bytes 41 00 FF, CT to FFFD writes 0041 0000 00FF. A later
  store at 0000 leaves TX at offset zero equal to 0041.
* Copy 17 words from 8000 to 8001, then back. Check both overlap directions,
  preservation of the pointers, and completion after the sixteenth store.
* Run `0007 8000 0001` at 0000. At 8000 put `0E0F 0007 9000 0F0F 0003`
  and at 9000 put `0003`. The outer return reaches 0002 with SP back at FFFF.
* Check a literal split across FFFF and 0000, a zero copy, a copy over its
  opcode, an out-of-bounds block, stack underflow and stack overflow.
