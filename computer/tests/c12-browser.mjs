import {cpu} from './c12.mjs';
import {firmware} from '../c12/boot.mjs';
import {demo} from '../c12/game.mjs';
import {chars,stages,blocks,turns,stretch} from '../c12/game.mjs';
function check(cpu,rom,src,chars,batch,turns,stretch,suite){
 // A test fixture replaces the literal boot words before the first input.
 // No writes to CSS or the VM under test are made during execution.
 if(suite==='isa'||suite==='boundary'){
  // WAIT in the last slot of block one must suppress all remaining blocks.
  const fixture=suite==='boundary'?
   [...Array(23).fill(0x3101),2,0x3101,1]:[
   // 00 unsigned/signed comparisons, logical ops, shifts, divisor zero
   '11FF 21FE 12F0 2201 0131 0232 0141 0342',
   '0151 0452 0161 0562 0171 0672 0981 1904',
   '01A1 07A9 01B1 08B9 01C1 0CC1 9D10 AE10',
   // 18 pause, then nonzero arithmetic
   '0002 83A1 9412 A512 0002 0000 0000 0000',
   // 20 write and read every page, including word FFF. Last store wins.
   'F03F 1140 1240 53D0 52D0 44D0 6DD1 32FF',
   'C2FA 0002 F031 1102 51D0 43D0 0BD0 0002',
   // 30 indirect jump and a return via RF. 031 becomes WAIT.
   'D034 0001 0003 0000 F036 0AD0 0001'
  ].join(' ').split(' ').map(x=>parseInt(x,16));
  fixture.forEach((w,i)=>{rom[i]=w;document.documentElement.style.setProperty('--m'+i,w)});
 }
 const v=cpu(rom,src),rs=document.querySelectorAll('.t:not(.pass) > .r'),history=[],times=[];
 const assert=(ok,msg)=>{if(!ok)throw Error('click '+times.length+' '+msg)};
 assert(!document.scripts.length&&rs.length===turns+1,'wrong page');
 function compare(){
  const s=getComputedStyle(rs[history.length]);
  function equal(k,x){
   const raw=s.getPropertyValue('--'+k);
   assert((raw!==''||k.startsWith('m'))&&+raw===x,k+' expected '+x+' got '+raw);
  }
  equal('turn',history.length); equal('head',1);
  for(const key of ['pc','cycles','halt','len','window'])equal(key,+v[key]);
  v.r.forEach((x,i)=>equal('r'+i,x));v.m.forEach((x,i)=>equal('m'+i,x));
 }
 function press(k){
  const n=history.length;
  const el=(k?rs[n].children[k-1]:rs[n].querySelector(':scope > button.undo'));
  assert(getComputedStyle(el).display==='block','key hidden '+k);
  if(!k){
   const state=history.pop();
   v.m.set(state.m);v.r.set(state.r);
   Object.assign(v,state.fields);
  }else{
   const {pc,cycles,halt,len,window}=v;
   history.push({m:v.m.slice(),r:v.r.slice(),fields:{pc,cycles,halt,len,window}});
   if(k<=2)v.run(k===1?batch:1);
   else if(k===6||k===7)v.window=(v.window+(k===6?255:1))%256;
   else{
    if(k===4)v.len=0;
    if(k===5&&v.len)v.len--;
    if(k>=8&&v.len<1024)v.m[1024+v.len++]=chars.charCodeAt(k-8);
    v.restart();
   }
  }
  const t=performance.now();el.click();
  getComputedStyle(rs[history.length]).getPropertyValue('--turn');
  times.push(Math.round(performance.now()-t));compare();
 }
 function type(s){for(const c of s)press(chars.indexOf(c)+8)}
 function finish(){for(let i=0;!v.halt&&i<60;i++)press(1);assert(v.halt,'no halt')}
 compare();
 if(suite==='demo'){
  finish();assert(v.m[4095]===55,'sum');
  press(0);press(2);finish();press(6);press(7);press(3);press(1);press(0);
 }else if(suite==='edit'){
  press(4);type('LI 1 29');press(5);type('A\nLA FFF\nST 1D0');finish();
  assert(v.m[4095]===42,'typed program');
  press(4);type('JP @X');finish();assert(v.pc===0xd3,'undefined symbol');
 }else if(suite==='cross'){
  // Assemble across the first chain boundary: RAM written in one chain must arrive in the
  // next, and Undo must lead back over the boundary.
  press(1);press(1);while(history.length<stretch-3)press(7);
  for(let i=0;i<6;i++)press(1);
  for(let i=0;i<5;i++)press(0);for(let i=0;i<5;i++)press(1);
  finish();assert(v.m[4095]===55,'sum after crossing');
 }else if(suite==='tail'){
  while(history.length<turns)press(7);press(0);press(6);
 }else if(suite==='isa'){
  press(1);assert(v.pc===25&&v.r[4]===1&&v.r[3]===0,'signed vs unsigned');
  press(1);assert(v.pc===29,'second pause');
  finish();assert(v.pc===55&&v.r[3]===2,'patched instruction and indirect return');
  for(let i=0;i<64;i++)assert(v.m[64*i+63]===64-i,'page '+i);
  press(0);finish();
 }else if(suite==='factorial'){
  finish();assert(v.m[4095]===720&&v.r[14]===0xf00,'recursive return');
 }else if(suite==='boundary'){
  press(1);assert(v.pc===24&&v.cycles===24&&!v.halt,'WAIT at last stage');
  press(1);assert(v.pc===26&&v.halt,'resume after WAIT');
 }
 else throw Error('Unknown suite');
 const med=times.slice().sort((a,b)=>a-b)[times.length>>1];
 return {suite,clicks:times.length,median:med,ms:times.reduce((a,b)=>a+b,0),cycles:v.cycles,output:v.m[4095]};
}
const rom=firmware.join(' ').split(/\s+/).map(x=>parseInt(x,16));
console.log('()=>('+check+')('+cpu+','+[rom,demo,chars,stages*blocks,turns,stretch,process.argv[2]||'demo'].map(x=>JSON.stringify(x)).join(',')+')');
