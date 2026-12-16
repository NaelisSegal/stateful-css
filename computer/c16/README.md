# Cascade 01

For the newer CPU, open [the C12 assembly lab](../c12/index.xhtml) in Chrome.
Its [programming guide](../c12/README.md) covers 4,096 words of writable memory,
the guest text assembler and the recursive factorial example. The original
[assembler experiment](../c16-assembler/README.md) and the Starpath machine below still
use C16.

Open **index.html** in a recent desktop Chrome. It runs directly from disk. The page loads only local stylesheets. No server or build required.

**Starpath** is the boot cartridge. Use the on-screen arrows to collect five stars. Press B to enter the wall editor, move to an empty square and press A. Press B again and try walking through the wall. Undo reverses one input, including every instruction that ran during it. The brush protects stars, the player and the boundary. You can still trap yourself.

## Try programming it

The right panel displays the live RAM, decoded as instructions even when it contains data. The current PC is green. The orange outline is the address selected for writing or jumping. Numbers in the memory and register windows are hex. CYC and FREE are decimal instruction and remaining action counts.

* **Change play.** At address 00 type **1004** on the hex pad and press **Write word**. Press left. The machine loads a constant 4 in place of sampling the controller, so the explorer walks right. Select 00 and write **D000** to restore the input instruction.
* **Change the map.** Type **72** and press **Go to address**. Write **0001** to put a wall immediately to the right of the starting square. The display and collision routine both read the same RAM. Raw writes bypass the cartridge's editor protections.
* **Run your own program.** Reset. Select address 00. Type each word below, pressing **Write word** after each. Each write advances the cursor. Press **Find PC** to select 00, then **Run 24** repeatedly. The counter at the top of the display will advance by three each time. Step runs one instruction. Jump sets PC to the selected address and resumes a halted processor without executing yet.

```
E158   LD   R1, [58]
2103   ADDI R1, 3
F158   ST   R1, [58]
0100   WAIT 00
```

A write needs exactly four digits. Go to address accepts a value up to FF. Other controls clear pending digits. Click a rejected control again to dismiss the error. Reset reloads the initial state and can be undone. Reloading the original file clears the history.

## C16 instruction set

256 writable 16-bit words, 16 general-purpose 16-bit registers, an 8-bit PC and a 16-bit cycle counter. Unsigned arithmetic wraps at 65536. Addresses wrap at 256. Instructions share memory with video and data. Each nibble below is one hexadecimal digit. a, b and c usually name registers, i is an immediate byte written as ii, and x is ignored.

| Word | Meaning |
| --- | --- |
| 00xx | NOP. Other unassigned 0xxx words also act as NOP. |
| 01ii | WAIT. Set PC to ii and end this batch. |
| 02xx | HALT. PC has advanced to the next word. |
| 1aii | Load unsigned ii into Ra. |
| 2aii | Add signed two’s complement ii to Ra. |
| 3abc / 4abc | Load Ra from / store Ra to memory at Rb + literal nibble c. |
| 5abc / 6abc | Ra gets Rb + Rc / Rb − Rc. |
| 7abc | Ra gets the low word of Rb × Rc. |
| 8abc / 9abc | Ra gets unsigned quotient / remainder of Rb divided by Rc. Both return 0 on division by zero. |
| Aaii / Baii | Jump to ii if Ra is zero / nonzero. |
| Cxii | Jump to ii unconditionally. |
| Daxx | Read current input into Ra. Left, up, down, right, A, B are 1 through 6. Step and Run supply 0. |
| Eaii / Faii | Load Ra from / store Ra to absolute address ii. |

One controller press holds the same input for up to 24 instructions. There is no timer or background execution. A program can loop across presses. A new key arriving mid-routine can go unread. HALT blocks further execution until Jump, Reset or Undo.

## Boot memory map

| Hex range | Use |
| --- | --- |
| 00–16 | Starpath. Read input, branch to editor for B, otherwise fetch offset, add to player position, reject odd tiles, collect a star on a nonzero even tile. Halt on reaching the goal. |
| 20–42 | Editor. Copy the player address to the cursor. WAIT at 23 between commands. Move over interior tiles, XOR a wall by computing 1 − tile, or hide cursor and return to 00. |
| 48–4D | Direction offsets for input 0–5. |
| 50–53 | Sprite addresses. Point outside the display to hide. Priority is 51, 50, 52, 53. |
| 54–57 | Corresponding sprite glyphs. 4 explorer, 5 cursor, 6 orb, 7 diamond. |
| 58–59 | Two numeric display registers, used as score and goal. |
| 60–FF | 16 × 10 tile display, row major. Low nibble 0 floor, 1 wall, 2 star, 3 border. Other values render as floor. |

The controller, video glyphs, labels and status messages are built into the faceplate. The cartridge's movement, collision, scoring, victory test and brush execute as machine code. The monitor and disassembler are implemented directly in CSS. The machine has no resident assembler, OS, filesystem or compiler yet.

## How the machine runs

Each accepted click opens one HTML details element on the Cascade engine's action tape. The CPU computes a batch inside the current rules element. A stage emits one destination and value. Register writes use internal destinations 256–271, memory stores use 0–255, and a non-writing instruction emits −1. Fetches, operand reads and loads search the newest preceding writes first, then read the old state. At commit, only touched banks need that lookup. This lets a store change an instruction later in the same batch.

The page reserves 256 actions, including front-panel input. Undo gives a slot back. A copy of the live HTML with its open attributes and matching CSS reproduces the machine by replaying those actions. There is no automatic disk persistence. The Chrome Save menu and other browsers have not been validated.

## Source

* Run `node computer/c16/build.mjs` from the repo root to rebuild. The build repeats fixed wiring, input labels, field plumbing and the same 24 instruction stages. It never runs the cartridge. The literal image in `game.mjs` is transcribed to `data.css`. You can edit that CSS and reload without a build. Rebuilding overwrites that file.
* `cpu.css` handles input and commit. `alu.css.in` and `stage.css.in` hold the arithmetic, branching and stage logic. Repeated CSS goes into `wiring.css`. Stage-specific function names avoid Chrome treating a dependency on an earlier call of the same function as recursion.
* `panel.css` renders the front panel and disassembly. The engine is the one in this repo's `engine/`.
* `computer/tests/check.js` is a browser automation function, never included by the page. Pass the function to a DevTools evaluate_script call on a fresh local tab. The default is the maze suite. Wrap the function as `async () => (FUNCTION)('monitor')` for programming tests or use 'tail' for the history limit. Reload before each suite. The reference CPU independently executes mutable arrays and compares all words, registers and control fields after every input.

## First verification

The independent reference matched every compared field over 449 test actions in hidden Chrome on this Mac. Maze covered 66 actions, including editor protections, all five stars, HALT and undo. Monitor covered 125, including invalid input, a live patch, overwriting a later instruction, division by zero, a backward jump and an infinite loop cut off at 24 cycles. Together these reached all 16 opcode families. The final 258 actions tested the history boundary, undo and reuse of the last slot.

The median times measured from simulated click through full state comparison were 241 ms (maze), 246 ms (monitor) and 318 ms (history). The slowest history action took 1.89 seconds. These are test-run observations, not frame rates or throughput promises.

A serialized copy of the live HTML after the win restored all 279 checked values from the 62 retained actions, including HALT and the count of 642 instructions. Changing only the first word of a copy of data.css from 53248 to 4100 made Left move right without rebuilding. All 40 input centers hit the intended controls at the tested desktop size.

Development findings: sharing a CSS function across dependent stages silently zeroed some decoded values. Distinct function names per stage and separate fetch, operand and load paths fixed this. The first editor ROM tested the input register in three branches instead of the comparison result. The stage trace exposed the wrong register. The first test harness also tried to undo while a rejected key was still open. It now dismisses the rejection before using Undo, as the on-screen controls require.
