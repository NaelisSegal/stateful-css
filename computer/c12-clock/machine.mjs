// Sizes and key order of the clocked C12. Nothing here is worked out from a program.
import { readFileSync } from 'node:fs';
import path from 'node:path';

const num = (name, v) => +(process.env[name] || v);
export const STAGES = num('C12_STAGES', 128);   // instructions in one step of the clock
export const BLOCK = 16;                        // stages between two copies of the registers
export const STORES = 16;                       // stores one step can make before it has to end
export const LINE = 6;                          // words in a memory line
export const WORDS = 65536;                     // what a program can address
export const FLOOR = 0xe000;                    // PUSH stops here
export const TURNS = num('C12_TURNS', 600);     // clicks the page has room for
export const TAKE = num('C12_TAKE', 16);         // waiting editing keys one step can take
export const PAGE = 25;                         // turns in a block; TURNS must be a multiple
if (TURNS % PAGE) throw Error(`C12_TURNS must be a multiple of ${PAGE}`);
export const PORT = 131072;                     // a bus value is a distance in px, 0 up to this
export const TEXT = 65535;                      // bytes in one text file: the length fits a register
export const FILES = 16;
// Typed characters are kept in memory lines past the last word a program can address.
export const PLACES = WORDS + Math.max(1024, TURNS);
export const LINES = Math.ceil(PLACES / LINE);
export const BANK = 64;                         // lines allocated together on first write
export const BANKS = Math.ceil(LINES / BANK);
export const PARTS = num('C12_PARTS', 16);        // elements the banks are spread over
export const masks = Array.from({ length: Math.ceil(BANKS / 16) }, (_, i) => 'used' + i);
export const SHOWN = 112;                       // characters in the source panel

export const chars = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ :@\n';
export const labels = ['Run', 'Step', 'Restart', 'Clear', 'Backspace', 'Previous', 'Next',
  ...Array.from(chars, c => c === ' ' ? 'Space' : c === '\n' ? 'Enter' : c),
  'Back 4096 words', 'Forward 4096 words'];
// What a program that waits for a key gets. A character key gives the character.
export const codes = labels.map((l, i) => ({ Clear: 12, Backspace: 8, Previous: 17, Next: 18, 'Back 4096 words': 19, 'Forward 4096 words': 20 })[l]
  ?? (i >= 7 && i < 7 + chars.length ? chars.charCodeAt(i - 7) : 0));
// A click is one number: the turn times this, plus the key.
export const RADIX = labels.length < 64 ? 64 : 128;
if (TURNS * RADIX >= PORT) throw Error('Too many turns');

// The values that one step hands to the next. First the processor's own.
export const state = ['st', 'one', 'flt', 'cpy', 'done', 'pc', 'tf', 'cyc', 'mega', 'len', 'keep', 'window',
  ...Array.from({ length: 16 }, (_, j) => `r${j}`)];
const log = p => Array.from({ length: STORES }, (_, i) =>
  [`${p}l${i}`, ...Array.from({ length: LINE }, (_, w) => `${p}d${i}_${w}`)]).flat();
// what memory listens to: changes only when something is stored
export const stores = ['up', 'beat', ...masks, ...log(''), ...log('o')];

const here = f => new URL(f, import.meta.url);
// The boot image: the assembler, as the computer assembled it. See README.md.
export const boot = readFileSync(here('boot.hex'), 'utf8').trim().split(/\s+/).map(w => parseInt(w, 16));
// The text, byte for byte. C12_SOURCE is one file, or several with the path separator (:)
// between them. The keys edit the first.
export const files = (process.env.C12_SOURCE?.split(path.delimiter) ?? [here('demo.asm')]).map(f => [...readFileSync(f)]);
if (files.length > FILES || files.some(f => f.length > TEXT)) throw Error(`At most ${FILES} files of ${TEXT} bytes`);
