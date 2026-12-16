import {keys} from './game.mjs';
// Only transcribes repeated selectors, wiring and identical CPU stages.
import fs from 'node:fs';
import path from 'node:path';
import {build} from '../../engine/build.mjs';
const here=name=>path.join(import.meta.dirname,name);
const stage=fs.readFileSync(here('stage.css.in'),'utf8');
const alu=fs.readFileSync(here('alu.css.in'),'utf8');
const named=(src,s)=>src.replace(/--(dest|alu|next)\(/g,'--$1'+s+'(');
const lines=['/* Repeated wiring, from build.mjs and stage.css.in. */'];
const add=s=>lines.push(s);
const reg=n=>add('@property --'+n+' { syntax:"<integer>"; inherits:false; initial-value:0; }');
const cases=(n,f)=>Array.from({length:n},(_,i)=>f(i)).join('\n');
for(let b=0;b<=16;b++) {
 add(`@function --bank${b}(--addr <integer>) returns <integer>{result:if(${cases(16,j=>
   `style(--addr: ${16*b+j}): var(--${b===16?'r'+j:'m'+(16*b+j)});`)}else:0);}`);
}
add(`@function --bank-read(--page <integer>,--addr <integer>) returns <integer>{result:if(${cases(17,b=>
   `style(--page: ${b}): --bank${b}(var(--addr));`)}else:0);}`);
add('@function --read0(--addr <integer>) returns <integer>{result:--bank-read(round(down,var(--addr) / 16),var(--addr));}');
for(const n of ['ip0','stop0','pause0','count0'])reg(n);
for(const name of ['fetch','load'])add(`@function --${name}0(--addr <integer>) returns <integer>{result:--read0(var(--addr));}`);
add('.r { --ip0:var(--pc); --stop0:var(--halt); --pause0:var(--halt); --count0:0; }');
for(let s=1;s<=24;s++){
 add(named(alu,s));
 const text=named(stage.replace(/S(?=[:)])/g,s).replace(/P(?=[() ])/g,s-1),s);
 for(const [,n] of text.matchAll(/^--(\w+):/gm)) reg(n);
 add(`.r {\n${text}}`);
 for(const name of ['read','fetch','load'])add(`@function --${name}${s}(--addr <integer>) returns <integer> {result:if(
 ${cases(s,i=>`style(--wa${s-i}: var(--addr)): var(--wv${s-i});`)}
 else:--read0(var(--addr)));}`);
}
// An untouched bank skips the 24-way forwarding lookup on each word.
for(let b=0;b<=16;b++) {
 reg('dirty'+b);
 add(`.r {--dirty${b}: if(${Array.from({length:24},(_,i)=>'style(--wb'+(i+1)+': '+b+')').join(' or ')}: 1; else: 0);}`);
}
add('.r {');
for(let j=0;j<272;j++){
 const f=j<256?'m'+j:'r'+(j-256);
 add(` --${f}-new: if(style(--cold: 1): var(--init-${f}); style(--patch: 1) and style(--cursor: ${j}): var(--draft); style(--dirty${Math.floor(j/16)}: 0): var(--${f}); else: --read24(${j}));`);
}
add('}');
fs.writeFileSync(here('wiring.css'),lines.join('\n'));

// Panel keys overlay normal-flow anchor slots. The 40 labels identify physical
// keys for assistive tools. No computed value or cartridge information here.

const wiring=keys.map((label,i)=>{
 const k=i+1;
 const slot=k>=11&&k<=26?'.hex > div:nth-child('+(k-10)+')':k>=31&&k<=38?'.rows > div:nth-child('+(k-30)+')':'.k'+k;
 return slot+'{anchor-name:--slot'+k+'}\n.r > details:nth-of-type('+k+') > summary{position-anchor:--slot'+k+'}'+
   (k>=11&&k<=26?slot+'::before{content:"'+label+'"}':'');
});
fs.appendFileSync(here('wiring.css'),wiring.join('\n')+'\n');
await build(import.meta.dirname);
