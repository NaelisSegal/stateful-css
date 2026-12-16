import fs from 'node:fs';
import path from 'node:path';
import {build} from '../../engine/build.mjs';
import {blocks,stages,chars,labels,turns} from './game.mjs';
const here=name=>path.join(import.meta.dirname,name);
const read=name=>fs.readFileSync(here(name+'.css.in'),'utf8');
const repeat=(n,f,join='\n')=>Array.from({length:n},(_,i)=>f(i)).join(join);
const lines=['/* Generated connections. Edit the stage, ALU and build sources. */'];
const add=s=>lines.push(s);
const prop=(n,inherit=false)=>add(`@property --${n}{syntax:"<integer>";inherits:${inherit};initial-value:0}`);
const fn=(name,body)=>add(`@function --${name}(--at <integer>) returns <integer>{result:if(${body});}`);
const match=(j,value)=>`style(--at:${j}):${value};`;
const pageCount=64,width=64;
// A commit rewrites RAM a page at a time. These pages need not be the lookup's banks.
const commitPages=+(process.env.C12_COMMIT_PAGES||32),commitWidth=4096/commitPages;
// Read one page, then one word. Unwritten addresses read zero.
for(let p=0;p<pageCount;p++){
 fn('bank'+p,repeat(width,i=>match(p*width+i,`var(--m${p*width+i},0)`))+'else:0');
}
add(`@function --ram(--at <integer>) returns <integer>{result:--lookup(var(--at),round(down,var(--at) / 64));}
@function --lookup(--at <integer>,--pn <integer>) returns <integer>{
 result:if(${repeat(pageCount,p=>`style(--pn:${p}):--bank${p}(var(--at));`)}else:0);}`);
fn('register',repeat(16,i=>match(4096+i,'var(--r'+i+')'))+'else:0');
for(const n of 'ip0 stop0 pause0 count0 budget editing'.split(' '))prop(n);
for(const n of 'fuel1 fuel2 wa0 wv0 page0'.split(' '))prop(n,true);
const alu=read('alu').replace(/\/\* repeat-bit \*\/(.*?)\/\* end-bit \*\//,(_,expr)=>repeat(16,i=>expr.replaceAll('BIT',2**i),' + '));
const stage=read('stage').replaceAll('%W%',commitWidth);
const circuit=[];
for(let s=0;s<=stages;s++){
 if(s){
  const expand=str=>str.replace(/S(?=[:()])/g,s).replace(/P(?=[(), ])/g,s-1);
  const body=expand(stage);
  for(const [,name] of body.matchAll(/^--(\w+):/gm))prop(name,/^(wa|wv|page)/.test(name));
  add(expand(alu));circuit.push(body);
 }
 for(const name of ['fetch','load','reg','link']){
  const base=['reg','link'].includes(name)?'register':'ram';
  fn(name+s,repeat(s,i=>`style(--wa${s-i}:var(--at)):var(--wv${s-i});`)+`else:--${base}(var(--at))`);
 }
}
// The parent announces a live block. Idle editor clicks and blocks after a
// WAIT should copy the small register file without evaluating the CPU.
for(let p=0;p<commitPages;p++)prop('hit'+p);
// An idle block publishes no writes: without these, a block that does not run would hand on
// the ports it inherited from the last block that did. Only the front panel's port (0) can
// then mark a page.
add(`.r{${repeat(stages,s=>`--wa${s+1}:-1;--page${s+1}:-1;`)}--page0:round(down,var(--wa0) / ${commitWidth});
${repeat(commitPages,p=>`--hit${p}:if(style(--page0:${p}):1;else:0);`)}}`);
add('.r.inner{--wa0:-1;--page0:-1}');
// --hit<p>: this block stored into commit page p. Worked out here with inline if(), once per
// page, so the commit below asks one container question per page. A container style() question
// costs time in proportion to how deep the element is nested (about 20 microseconds each, 4,500
// levels down); the old commit asked 25 per page and made a deep Run click eight times slower.
add(`@container style(--go:1){.r{
${circuit.join('\n')}
${repeat(commitPages,p=>`--hit${p}:if(${repeat(stages+1,s=>`style(--page${s}:${p})`,' or ')}:1;else:0);`)}}}`);
add('.r{'+repeat(16,i=>`--r${i}-new:if(style(--editing:1):${i===1?'1024':i===2?'calc(1024 + var(--len-new))':'0'};style(--budget:0):var(--r${i});else:--reg${stages}(${4096+i}));`)+'}');
// Only instantiate a page's declarations if this block actually stored there.
// The commit child inherits the write ports, then overrides the latest hits.
for(let p=0;p<commitPages;p++){
 add(`@container style(--hit${p}:1){.commit{`);
 for(let j=p*commitWidth;j<(p+1)*commitWidth;j++)
  add(`--m${j}:if(${repeat(stages,i=>`style(--wa${stages-i}:${j}):var(--wv${stages-i});`,'')}style(--wa0:${j}):var(--wv0);else:inherit);`);
 add('}}');
}
add('.r{--wv0:if('+repeat(chars.length,i=>'style(--k:'+(i+8)+'):'+chars.charCodeAt(i)+';')+'else:0)}');
labels.forEach((_,i)=>add(`.key${i+1}{anchor-name:--key${i+1}}.r > input:nth-of-type(${i+1}){position-anchor:--key${i+1}}`));
add(`.remaining{counter-reset:free calc(${turns} - var(--turn))}`);
// Front-panel contacts and display wiring. The text window reads ASCII
// directly from memory. A zero counter is a blank, including past EOF.
for(let i=0;i<36;i++){
 add(`.keypad b:nth-child(${i+1}){anchor-name:--key${i+8}}.keypad b:nth-child(${i+1})::before{content:"${chars[i]}"}`);
}
add('@counter-style glyph{system:fixed 0;symbols:'+repeat(91,i=>i===10?'"\\A "':i===32?'" "':chars.includes(String.fromCharCode(i))?'"'+String.fromCharCode(i)+'"':'" "',' ')+';}');
add('.source::before{counter-reset:'+repeat(112,i=>`c${i} if(style(--n${i}:0):0;else:--ram(calc(1024 + max(0,var(--len) - 112) + ${i})))`,' ')+';content:'+repeat(112,i=>'counter(c'+i+',glyph)',' ')+';}');
for(let i=0;i<112;i++)prop('n'+i);
add('.source::before{'+repeat(112,i=>`--n${i}:clamp(0,var(--len) - ${i},1);`)+'}');
for(const name of ['ram','regs']){
 add(`.${name}::before{counter-reset:`+repeat(16,i=>'d'+i+' '+(name==='ram'?`--ram(calc(16 * var(--window) + ${i}))`:`var(--r${i})`),' ')+
 ';content:'+repeat(16,i=>(name==='regs'?'"'+i.toString(16).toUpperCase()+' " ':'')+'counter(d'+i+',word) '+(i%4===3?'"\\A "':'"   "'),' ')+';}');
}
fs.writeFileSync(here('wiring.css'),lines.join('\n')+'\n');
await build(import.meta.dirname);
