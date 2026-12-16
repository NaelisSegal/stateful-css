// Independent expected-word encoder in tests only. Nothing here builds the page.
import {cpu} from './c16.mjs';
import {firmware,demo} from '../c16-assembler/boot.mjs';
import assert from 'node:assert/strict';
import {performance} from 'node:perf_hooks';
const initial=src=>[...firmware,...Array(32).fill(0),...src.flat(),0,0,0,0];
const table=['NO','LI','AI','LD','ST','AD','SU','MU','DV','MD','JZ','NZ','JP','IN','RD','WR','HL','WT'];
const token=s=>s.charCodeAt(0)*256+s.charCodeAt(1);
const compile=src=>{
 const vm=cpu(initial(src));vm.run(4000);
 assert.equal(vm.pc,176);assert.equal(vm.m[253],3);assert.equal(vm.m[188],512);
 assert.deepEqual([...vm.r],Array(16).fill(0));
 const labels=new Map(src.map(([id],i)=>[id-1,i+176]));
 const expected=src.map(([,op,a,b,c])=>{
    const i=table.findIndex(s=>token(s)===op);
    if(i===0)return 0;
    if(i===16)return 512;
    if(i===17)return 256+labels.get(c);
    return i*4096+a*256+([10,11,12].includes(i)?labels.get(c):16*b+c);
 });
 assert.deepEqual([...vm.m.slice(176,188)],expected);
 return vm;
};
for(let i=0;i<=255;i++){
 const src=structuredClone(demo);
 src[0][3]=i>>4;src[0][4]=i&15;
 const vm=compile(src);vm.run(1000);
 assert.equal(vm.m[252],i*(i+1)/2);assert(vm.halt);
}
for(let i=0;i<288;i++){
 const src=Array.from({length:12},(_,row)=>{
   const n=i+row;
   return [row+1,token(table[n%18]),n%16,(i>>1)%16,(i*7+row)%12];
 });
 compile(src);
}
for(const [id,op,code,row] of [[1,'LI',4,4],[0,'ZZ',5,1],[0,'JP',6,1]]){
 const src=structuredClone(demo);src[0]=[id,token(op),0,0,8];
 const vm=cpu(initial(src));vm.run(4000);assert(vm.halt);assert.equal(vm.m[253],code);assert.equal(vm.m[254],row);
}
const image=initial(demo);
const sample=compile(demo);
console.log('Assembly cycles',sample.cycles);
sample.run(216);console.log('Assembly + execution',sample.cycles,'Output',sample.m[252]);
const run=()=>{const x=cpu(image);x.run(4000);x.run(216);return x.m[252]};
for(let i=0;i<300;i++)run();
const start=performance.now();let sum=0;
for(let i=0;i<10000;i++)sum+=run();
assert.equal(sum,550000);console.log('Mean JS ms for one boot, assembly and execution (CPU only, including trace)',(performance.now()-start)/10000);
