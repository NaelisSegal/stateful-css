import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {cpu} from './c12.mjs';
import {firmware} from '../c12/boot.mjs';
import {demo} from '../c12/game.mjs';
const rom=firmware.join(' ').split(/\s+/).map(w=>parseInt(w,16));
function assemble(text,pc=0x45){
 const v=cpu(rom,text);
 v.run(100000);
 assert.equal(v.pc,pc,text+' pc '+v.pc.toString(16));
 assert.equal(v.halt,pc!==0x45);
 return v;
}
const words=(v,n)=>Array.from(v.m.slice(2048,2048+n));
const v=assemble(demo);
assert.deepEqual(words(v,10),[0x110a,0xe805,0xffff,0x52d0,1,0x6221,0x31ff,0xc1fd,3,1]);
v.run(100);assert.equal(v.m[4095],55);
for(const [s,pc,line] of [['LI 1 GG',209,1],['LI 1 00\n:A\n:A',210,3],['JP @X',211,1],
 ['XX 123',212,1],['JZ 1@B\n'+'NO\n'.repeat(128)+':B',213,1],['LI 1',209,1],
 [':',209,1],[':AB',209,1],['HL 0',209,1],['AD @B\n:B',209,1],['JP @',209,1],['A',209,1]]){
 assert.equal(assemble(s,pc).r[14],line);
}
for(let n=0;n<256;n++){
 const h=n.toString(16).padStart(2,'0').toUpperCase();
 const vm=assemble('LI1'+h+'\nHI 1 '+h+'\nLA FFF\nST 1D0\n');
 vm.run(10);assert.equal(vm.m[4095],257*n);
}
assert.deepEqual(words(assemble('JP @Z\n:A\nDW FFFF\n:Z\nJZ 0@A\n'),4),[0xd802,65535,0xb0fe,1]);
assert.deepEqual(words(assemble('JZ 1@B\n'+'NO\n'.repeat(127)+':B'),1),[0xb17f]);
assert.equal(assemble(':Z\n'+'NO\n'.repeat(127)+'NZ 0@Z').m[2048+127],0xc080);
const all='NO HL WT RT MV LT SL AN OR XR SH SR NT JR CR EQ LI HI AI LD ST AD SU MU DV MD JZ NZ JP CL LA DW'.split(' ');
const sample=all.map((op,i)=>op+(i<4?'':i<16?' AB':i<31?' ABC':' ABCD'));
const expected=all.map((_,i)=>i<4?i:i<16?((i-3)<<8)+171:i<31?((i-15)<<12)+2748:43981);
assert.deepEqual(words(assemble(sample.join('\n')),32),expected);
const rec=assemble(readFileSync(new URL('../c12/factorial.asm',import.meta.url),'utf8'));
rec.run(500);
assert.ok(rec.halt);
assert.equal(rec.m[4095],720);
assert.equal(rec.r[14],0xf00);
console.log('C12 firmware passed. All mnemonics, 256 byte patterns, labels, range limits and errors.');
