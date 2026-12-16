// Sizes and key order of the clocked C12. Nothing here is worked out from a program.
import { readFileSync } from 'node:fs';
export { firmware } from '../c12/boot.mjs';

const num = (name, v) => +(process.env[name] || v);
export const STAGES = num('C12_STAGES', 128);   // instructions in one step of the clock
export const BLOCK = 16;                        // stages between two copies of the registers
export const STORES = 16;                       // stores one step can make before it has to end
export const LINE = 6;                          // words in a memory line
export const WORDS = 65536;
export const LINES = Math.ceil(WORDS / LINE);
export const BANK = 64;                         // lines allocated together on first write
export const BANKS = Math.ceil(LINES / BANK);
export const masks = Array.from({ length: Math.ceil(BANKS / 16) }, (_, i) => 'used' + i);
export const TURNS = num('C12_TURNS', 600);     // clicks the page has room for
export const TAKE = num('C12_TAKE', 16);         // waiting editing keys one step can take
export const PAGE = 25;                         // turns in a block; TURNS must be a multiple
if (TURNS % PAGE) throw Error(`C12_TURNS must be a multiple of ${PAGE}`);
export const PORT = 131072;                     // a bus value is a distance in px, 0 up to this
export const SOURCE = 1024, SOURCE_MAX = 1024;
export const SHOWN = 112;                       // characters in the source panel

export const chars = '0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ :@\n';
export const labels = ['Run', 'Step', 'Restart', 'Clear', 'Backspace', 'Previous', 'Next',
  ...Array.from(chars, c => c === ' ' ? 'Space' : c === '\n' ? 'Enter' : c),
  'Back 4096 words', 'Forward 4096 words'];

// The values that one step hands to the next. First the processor's own.
export const state = ['st', 'one', 'pc', 'cyc', 'mega', 'len', 'window',
  ...Array.from({ length: 16 }, (_, j) => `r${j}`)];
const log = p => Array.from({ length: STORES }, (_, i) =>
  [`${p}l${i}`, ...Array.from({ length: LINE }, (_, w) => `${p}d${i}_${w}`)]).flat();
// what memory listens to: changes only when something is stored
export const stores = ['up', 'beat', ...masks, ...log(''), ...log('o')];

export const demo = readFileSync(process.env.C12_SOURCE || new URL('demo.asm', import.meta.url), 'utf8');
