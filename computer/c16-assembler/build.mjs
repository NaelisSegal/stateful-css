import path from 'node:path';
import {build} from '../../engine/build.mjs';
import game,{labels,mnemonics} from './game.mjs';
import fs from 'node:fs';
const css=['/* Repeated front-panel contacts and source memory slots. */'];
const add=s=>css.push(s);
const ascii=s=>s.charCodeAt(0)*256+s.charCodeAt(1);
add('.t:has(> .r'+ ' > .inner'.repeat(game.substeps)+' > .t > .r > details[open]) > .r > details[open]{display:none;--rewind:0}');
labels.forEach((name,i)=>{
 add(`.s${i+1}{anchor-name:--lab${i+1}} .r > details:nth-of-type(${i+1}) > summary{position-anchor:--lab${i+1}}`);
});
add('.r {--symbol:if('+mnemonics.map((op,i)=>`style(--k:${33+i}):${ascii(op)};`).join('')+'else:0);}');
// Source survives reboot. Every key edits at most one record, apart from New.
for(let r=0;r<12;r++){
 for(let f=0;f<5;f++){
  const j=192+5*r+f;
  add(`.t > .r {--m${j}-new:if(
   style(--k:4):var(--init-m${j});
   style(--k:57) or (style(--k:56) and style(--row:${r})):${f===1?ascii('NO'):0};
   ${f===1?`style(--opkey:1) and style(--row:${r}):var(--symbol);`:`style(--digit:1) and style(--source:${j}):calc(var(--k) - 17 + ${f===0?1:0});`}
   ${f===0?`style(--k:55) and style(--row:${r}):0;`:''}
   style(--cold:1) or style(--dirty${Math.floor(j/16)}:0):var(--m${j});
   else:--read24(${j}));}`);
 }
}
add('.source i::before{content:if('+mnemonics.map(op=>`style(--name:${ascii(op)}):"${op}";`).join('')+'else:"??");}');
fs.writeFileSync(path.join(import.meta.dirname,'slots.css'),css.join('\n')+'\n');
await build(import.meta.dirname);
