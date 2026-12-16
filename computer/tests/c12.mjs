// Mutable-array reference. The browser never loads this module.
export function cpu(rom,source,words=4096){
 const mask=words-1;
 const vm={m:new Uint16Array(words),r:new Uint16Array(16),pc:0,cycles:0,halt:false,len:source.length,window:128};
 const {m,r}=vm;
 m.set(rom);m.set(Array.from(source,c=>c.charCodeAt(0)),1024);
 function restart(){
  r.fill(0);r[1]=1024;r[2]=1024+vm.len;vm.pc=vm.cycles=0;vm.halt=false;
 }
 function run(n){
  while(n-->0&&!vm.halt){
   const w=m[vm.pc],op=w>>12,a=w>>8&15,b=w>>4&15,c=w&15;
   const x=r[b],y=r[c],imm=w&255,signed=imm<<24>>24;
   vm.pc=(vm.pc+1)&mask;vm.cycles=(vm.cycles+1)&65535;
   switch(op){
    case 0:
     if(w===1)vm.halt=true;
     if(w===2)return;
     if(w===3)vm.pc=r[15]&mask;
     switch(a){
      case 1:r[b]=y;break;
      case 2:r[b]=+(x<y);break;
      case 3:r[b]=+((x<<16)<(y<<16));break;
      case 4:r[b]=x&y;break;
      case 5:r[b]=x|y;break;
      case 6:r[b]=x^y;break;
      case 7:r[b]=x<<(y&15);break;
      case 8:r[b]=x>>>(y&15);break;
      case 9:r[b]=~y;break;
      case 10:vm.pc=x&mask;break;
      case 11:r[15]=vm.pc;vm.pc=x&mask;break;
      case 12:r[b]=+(x===y);
     }break;
    case 1:r[a]=imm;break;
    case 2:r[a]=(imm<<8)|(r[a]&255);break;
    case 3:r[a]+=signed;break;
    case 4:r[a]=m[(x+c)&mask];break;
    case 5:m[(x+c)&mask]=r[a];break;
    case 6:r[a]=x+y;break;
    case 7:r[a]=x-y;break;
    case 8:r[a]=x*y;break;
    case 9:r[a]=y?Math.floor(x/y):0;break;
    case 10:r[a]=y?x%y:0;break;
    case 11:if(!r[a])vm.pc=(vm.pc+signed)&mask;break;
    case 12:if(r[a])vm.pc=(vm.pc+signed)&mask;break;
    case 13:vm.pc=w&4095;break;
    case 14:r[15]=vm.pc;vm.pc=w&4095;break;
    case 15:r[13]=w&4095;
   }
  }
 }
 restart();return Object.assign(vm,{restart,run});
}
