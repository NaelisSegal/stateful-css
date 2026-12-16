// Test-only, intentionally ordinary mutable JS. No trace or output used in building.
export function cpu(words, registers=Array(16).fill(0), pc=0){
 const m=Uint16Array.from(words),r=Uint16Array.from(registers);
 const machine={m,r,pc,halt:false,cycles:0,trace:[],run(n=216,key=0){
   if(machine.halt)return 0;
   let used=0;
   for(;used<n;){
    const address=machine.pc,w=m[address],op=w>>>12,a=w>>8&15,b=w>>4&15,c=w&15,x=w&255;
    machine.trace.push(address);
    machine.pc=address+1&255;machine.cycles++;used++;
    switch(op){
     case 0:if(a===1){machine.pc=x;return used}if(a===2){machine.halt=true;return used}break;
     case 1:r[a]=x;break;
     case 2:r[a]+=x<128?x:x-256;break;
     case 3:r[a]=m[r[b]+c&255];break;
     case 4:m[r[b]+c&255]=r[a];break;
     case 5:r[a]=r[b]+r[c];break;
     case 6:r[a]=r[b]-r[c];break;
     case 7:r[a]=r[b]*r[c];break;
     case 8:r[a]=r[b]/r[c];break;
     case 9:r[a]=r[b]%r[c];break;
     case 10:if(!r[a])machine.pc=x;break;
     case 11:if(r[a])machine.pc=x;break;
     case 12:machine.pc=x;break;
     case 13:r[a]=key;break;
     case 14:r[a]=m[x];break;
     case 15:m[x]=r[a];break;
    }
   }
   return used;
 }};
 return machine;
}
