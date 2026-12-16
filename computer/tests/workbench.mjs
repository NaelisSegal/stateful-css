// Run from the repo root. stdout is an evaluate_script function for a freshly
// opened lab tab. It never writes state directly or runs as part of the app.
import {cpu} from './c16.mjs';
async function check(cpu,suite){
 const style=getComputedStyle(document.querySelector('.vu'));
 const read=name=>+style.getPropertyValue('--'+name);
 const assert=(v,msg)=>{if(!v)throw Error(msg)};
 assert(!read('turn')&&!document.scripts.length,'Expected a fresh static page');
 const orig=Array.from({length:256},(_,i)=>read('m'+i));
 let vm=cpu(orig),row=0,field=0,turn=0,actions=0;
 const records=[],times=[];
 const names='LI AI LD ST AD SU MU DV MD JZ NZ JP IN RD WR NO HL WT'.split(' ');
 const token=name=>name.charCodeAt(0)*256+name.charCodeAt(1);
 function compare(){
   const equal=(n,v)=>assert(read(n)===v,'Action '+actions+' '+n+' expected '+v+' got '+read(n));
   vm.m.forEach((v,i)=>equal('m'+i,v));vm.r.forEach((v,i)=>equal('r'+i,v));
   equal('pc',vm.pc);equal('cycles',vm.cycles&65535);equal('halt',+vm.halt);
   equal('turn',turn);equal('row',row);equal('field',field);
 }
 function press(...keys){
   for(const k of keys){
     const el=document.querySelector('details[name=a'+(turn+(k?1:0))+']'+(k?':nth-of-type('+k+')':'[open]'));
     actions++;
     if(!k){
       const old=records.pop();vm=cpu(old.m,old.r,old.pc);vm.halt=old.halt;vm.cycles=old.cycles;
       row=old.row;field=old.field;turn--;
     }else{
       const exec=k<=3||k>=59;
       if(!exec||!vm.halt){
         records.push({m:vm.m.slice(),r:vm.r.slice(),pc:vm.pc,halt:vm.halt,cycles:vm.cycles,row,field});
         turn++;
         if(exec)vm.run(k===1?216:k===2?1:24,k>=59?k-58:0);
         else if(k>=5&&k<=16){row=k-5;field=0}
         else if(k>=51&&k<=54)field=k-51;
         else{
           const source=vm.m.slice(192,252),p=5*row;
           if(k===4){row=field=0;source.set(orig.slice(192,252))}
           else if(k===57){row=field=0;for(let i=0;i<12;i++)source.set([0,token('NO'),0,0,0],5*i)}
           else if(k===56)source.set([0,token('NO'),0,0,0],p);
           else if(k===55)source[p]=0;
           else if(k>=17&&k<=32){
             if(!field)source[p]=k-16;else source[p+field+1]=k-17;
             field=Math.min(3,field+1)
           }else if(k>=33&&k<=50){source[p+1]=token(names[k-33]);field=1}
           vm=cpu(orig);vm.m.set(source,192)
         }
       }
     }
     const t=performance.now();el.firstChild.click();compare();times.push(Math.round(performance.now()-t));
   }
 }
 const finish=(k=1)=>{for(let j=0;j<60&&!vm.halt;j++)press(k);assert(vm.halt,'no halt')};
 compare();
 if(suite==='edit'){
   press(1,1,1,1,1);assert(vm.pc===176&&vm.cycles===929,'bad assembly');
   press(1);assert(vm.m[252]===55,'demo');press(1,1,0,1); // refusal, close it, undo, rerun
   press(5,54,22);finish();assert(vm.m[252]===15,'edited sum');
   press(5,17,1);assert(vm.m[253]===4&&vm.m[254]===4,'duplicate 0');
   press(55,11,55);finish();assert(vm.m[253]===6&&vm.m[254]===3,'unknown F');
   press(4,2,0,3,58,1,1,0,1,1,1,1,1);assert(vm.m[252]===55,'reboot');
 }else if(suite==='input'){
   // Build an I/O program on the blank machine, then use WAIT to loop.
   press(57,5,17,45,20,6,47,20,32,29,7,50,54,17);
   while(!vm.halt&&vm.pc!==176&&turn<35)press(1);
   assert(vm.pc===176,'assembly failed');
   for(let i=1;i<=6;i++){press(58+i);assert(vm.m[252]===i&&vm.pc===176,'input')}
   press(0,64,7,56,49);finish();assert(vm.m[252]===0,'replace wait with halt');
 }else if(suite==='slow')finish(3);
 else if(suite==='fast')finish();
 else throw Error('unknown suite');
 times.sort((x,y)=>x-y);
 return {suite,actions,turn,cycles:vm.cycles,output:vm.m[252],median:times[times.length>>1],total:times.reduce((a,b)=>a+b,0)};
}
console.log('async()=>('+check.toString()+')('+cpu.toString()+','+JSON.stringify(process.argv[2]||'edit')+')');
