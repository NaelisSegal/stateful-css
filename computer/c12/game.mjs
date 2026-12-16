import {readFileSync} from 'node:fs';
import {firmware} from './boot.mjs';
// Pass the source through literally. Only the guest decodes instructions.
export const demo=readFileSync(process.env.C12_SOURCE || new URL('demo.asm',import.meta.url),'utf8');
export const chars='0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ :@\n';
export const labels=['Run','Step','Restart','Clear','Backspace','Previous','Next',
 ...Array.from(chars,c=>c===' '?'Space':c==='\n'?'Enter':c)];
// A page is several chains of turns (stretches). Chrome's XML parser allows 5,000 levels of
// nesting: 150 turns of 19 levels, under the 2,048 containers that bring RAM in from the
// chain before. More stretches give more actions, a bigger page and slower clicks in each
// later chain (README, Limits).
export const blocks=9, stages=24, stretch=150, stretches=+(process.env.C12_STRETCHES||2), turns=stretch*stretches;
const fields=[...Array.from({length:16},(_,i)=>({name:'r'+i,max:65535})),
 {name:'pc',max:4095},{name:'halt',max:1},{name:'cycles',max:65535},
 {name:'len',max:1024},{name:'window',max:255}];
export default {
 id:'cascade-c12',root:'.',out:'index.xhtml',template:'page.xhtml',
 styles:['data.css','state.css','wiring.css','control.css','view.css'],
 labels,actions:labels.length,history:{stretch,stretches},bulk:{name:'m',words:4096,max:65535},substeps:blocks-1,fields,
 view:false,checkboxes:true,resetUndo:true,commitLayer:true,headMarkup:`
  <div class="readout"></div><div class="stats"></div><div class="remaining"></div>
  <div class="size"></div><div class="source"></div><div class="value"></div>
  <div class="addr"></div><div class="regs"></div><div class="ram"></div>`,
 data(){
  if([...demo].some(c=>!chars.includes(c)))throw Error('Use uppercase ASCII, digits, spaces, @, : and LF in source');
  const rom=firmware.flatMap(row=>row.trim().split(/\s+/));
  if(rom.some(w=>!/^([\da-f]{4})$/i.test(w))||rom.length>1024||demo.length>1024)throw Error('Bad image');
  const init={r1:1024,r2:1024+demo.length,len:demo.length,window:128};
  return ':root {\n'+[
   ...fields.map(({name})=>' --init-'+name+':'+(init[name]??0)+';'),
   ...rom.map((w,i)=>' --m'+i+':'+parseInt(w,16)+';'),
   ...Array.from(demo,(c,i)=>' --m'+(1024+i)+':'+c.charCodeAt(0)+';')
  ].join('\n')+'\n}\n';
 }
};
