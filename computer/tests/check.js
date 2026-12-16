// Pass this function to a DevTools evaluate_script call on a fresh local tab.
// Never linked by the computer. Model uses direct memory mutation, no write log.
async (suite='maze')=>{
 const vu=getComputedStyle(document.querySelector('.vu'));
 const read=n=>Number(vu.getPropertyValue('--'+n));
 const assert=(ok,msg)=>{if(!ok)throw Error(msg)};
 assert(document.scripts.length===0,'script in page');
 assert(!read('turn'),'reload the computer first');
 const start=Array.from({length:256},(_,i)=>read('m'+i));
 const boot=()=>({m:start.slice(),r:Array(16).fill(0),cycles:0,pc:0,halt:0,draft:0,cursor:0,digits:0,turn:0});
 let s=boot(),actions=0,refused=0,undo=0;
 const snapshots=[],times=[],executed=new Set();
 function run(key){
   let {m,r}=s;
   for(let k=0;k<(key===8?1:24);k++){
     const w=m[s.pc],op=w>>12,a=w>>8&15,b=w>>4&15,c=w&15,x=w&255;
     executed.add(op.toString(16));s.pc=(s.pc+1)&255;s.cycles=(s.cycles+1)&65535;
     switch(op){
       case 0: if(a===1){s.pc=x;return} if(a===2){s.halt=1;return} break;
       case 1:r[a]=x;break;
       case 2:r[a]=(r[a]+(x<128?x:x-256))&65535;break;
       case 3:r[a]=m[(r[b]+c)&255];break;
       case 4:m[(r[b]+c)&255]=r[a];break;
       case 5:r[a]=(r[b]+r[c])&65535;break;
       case 6:r[a]=(r[b]-r[c])&65535;break;
       case 7:r[a]=(r[b]*r[c])&65535;break;
       case 8:r[a]=r[c]?Math.floor(r[b]/r[c]):0;break;
       case 9:r[a]=r[c]?r[b]%r[c]:0;break;
       case 10:if(!r[a])s.pc=x;break;
       case 11:if(r[a])s.pc=x;break;
       case 12:s.pc=x;break;
       case 13:r[a]=key<=6?key:0;break;
       case 14:r[a]=m[x];break;
       case 15:m[x]=r[a];break;
     }
   }
 }
 function input(key){
   if(key<=8){if(s.halt)return false;run(key)}
   else if(key===9){s.pc=s.cursor;s.halt=0}
   else if(key===10){if(!s.digits)return false}
   else if(key<=26){
     if(s.digits===4)return false;
     s.draft=s.draft*16+key-11;s.digits++;return true
   }else if(key===27){
     if(s.digits!==4)return false;
     s.m[s.cursor]=s.draft;s.cursor=(s.cursor+1)&255;
   }else if(key===28){
     if(!s.digits||s.draft>255)return false;
     s.cursor=s.draft;
   }else if(key<=30)s.cursor=(s.cursor+(key===29?-8:8))&255;
   else if(key<=38)s.cursor=(s.cursor&248)+key-31;
   else if(key===39)s.cursor=s.pc;
   else s={...boot(),turn:s.turn};
   s.draft=0;s.digits=0;return true;
 }
 function check(key){
   for(const [n,v] of Object.entries(s)){
     if(Array.isArray(v))v.forEach((z,i)=>assert(read(n+i)===z,'action '+actions+' key '+key+' '+n+i+' expected '+z+' got '+read(n+i)));
     else assert(read(n)===v,'action '+actions+' key '+key+' '+n+' expected '+v+' got '+read(n));
   }
 }
 function press(...keys){
   for(const key of keys){
     actions++;const prev=structuredClone(s);
     let el;
     if(key===0){el=document.querySelector('details[name=a'+s.turn+'][open]');s=snapshots.pop();undo++}
     else{
       el=document.querySelector('details[name=a'+(s.turn+1)+']:nth-of-type('+key+')');
       if(input(key)){snapshots.push(prev);s.turn++}else refused++;
     }
     const t=performance.now();
     el.querySelector('summary').click();check(key);times.push(Math.round(performance.now()-t))
   }
 }
 const hex=str=>press(...[...str].map(x=>parseInt(x,16)+11));
 const deposit=words=>{for(const word of words.split(' ')){hex(word);press(27)}};
 let route='';
 if(suite==='maze'){
   // Check outer walls and protect stars and the player from the editor.
   press(1,2,6,1,2,5,4,5);assert(s.m[114]===1,'paint');
   press(6,4);assert(s.m[80]===113,'collision');
   press(6,4,5,4,4,4,5,6);assert(s.m[114]===0&&s.m[117]===2,'erase / protected star');
   press(40);
   // Route independently on actual screen RAM.
   while(!s.halt){
     const seen=new Set(),q=[[s.m[80],[]]];
     let path;
     while(q.length){
       let [loc,steps]=q.shift();
       if(s.m[loc]===2){path=steps;break}
       if(seen.has(loc)||s.m[loc]!==0)continue;
       seen.add(loc);
       [-1,-16,16,1].forEach((d,i)=>q.push([loc+d,[...steps,i+1]]));
     }
     assert(path?.length,'star unreachable');route+=path.join('');press(...path);
   }
   assert(s.m[88]===5,'score');press(4,4,0,Number(route.at(-1)));
 }else if(suite==='monitor'){
   press(27,28,10,11,12,13,14,15,28,10,29,30,32,31);
   deposit('1004');press(1);assert(s.m[80]===114,'patch');press(0,0,27,40);
   press(8,8,39,7,40);
   // Last store wins. Overwrite the instruction at 09 before fetching it.
   deposit('21FF 22FE 7312 8413 8520 9620 17EE F709 F309 0200 0200');
   press(31,29,31,9,7);
   assert(s.r[3]===2&&s.m[9]===2&&s.halt,'self-modifying code');
   press(40,29,30);
   deposit('1103 21FF B101 C005 0200 C005');
   press(31,9,7);assert(s.cycles===24&&s.pc===5,'budget');
 }else if(suite==='tail'){
   for(let i=0;i<128;i++)press(29,30);
   assert(s.turn===256,'tail');press(0,8);
 }else throw Error('unknown suite');
 times.sort((a,b)=>a-b);
 return {suite,actions,refused,undo,turn:s.turn,cycles:s.cycles,route,opcodes:[...executed].sort().join(''),medianMs:times[Math.floor(times.length/2)],maxMs:times.at(-1)};
}
