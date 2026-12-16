import base from '../c16/game.mjs';
import {firmware,demo} from './boot.mjs';
export const mnemonics='LI AI LD ST AD SU MU DV MD JZ NZ JP IN RD WR NO HL WT'.split(' ');
export const labels=['Continue','Step','Run 24','Restore demo',
 ...Array.from({length:12},(_,i)=>'Select line '+(i+1)),...'0123456789ABCDEF',
 ...mnemonics,'Label','A field','B field','C field','No label','Erase row','New','Reboot',
 'Input 1','Input 2','Input 3','Input 4','Input 5','Input 6'];
const words=[...firmware,...Array(32).fill(0),...demo.flat(),0,0,0,0];
const fields=[...base.fields.map(f=>({...f,start:0})),{name:'row',max:11},{name:'field',max:3}];
export default {
 id:'c16-workbench',root:'.',out:'index.html',template:'page.html',
 styles:['data.css','state.css','../c16/wiring.css','control.css','slots.css','view.css'],
 labels,actions:labels.length,history:{stretch:32,stretches:6},substeps:8,fields,
 data:()=> '/* Literal boot monitor and source, in word order. Hand edits take effect on reload. */\n:root {\n'+fields.map(f=>'  --init-'+f.name+': '+(/^m\d+$/.test(f.name)?words[+f.name.slice(1)]:0)+';').join('\n')+'\n}\n'
};
