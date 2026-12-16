export const keys=['Left','Up','Down','Right','A','B','Run 24','Step','Jump','Clear',...'0123456789ABCDEF',
 'Write word','Go to address','Previous page','Next page',...Array.from({length:8},(_,i)=>'Select row '+(i+1)),'Find PC','Reset'];
// The cartridge is literal machine code. No assembler, generated paths or game calculations.
// Locations 00–16: collect the five stars. 20–42: a live wall editor. See README.md.
const rom = [
  'D000 20FA A020 204E 3200 E150 5112 3310 1402 9534 B515 F150 A315 1600 4610 E758',
  '2701 F758 E859 6778 A716 0100 0200 0000 0000 0000 0000 0000 0000 0000 0000 0000',
  'E150 F151 0123 D000 20FA A040 2001 A031 204D 3200 E151 5112 3310 23FD A33D F151',
  '0123 E151 E250 6312 A33D 3310 1402 6534 A53D 1401 6443 4410 0123 0123 0000 0000',
  '1100 F151 0100 0000 0000 0000 0000 0000 0000 FFFF FFF0 0010 0001 0000 0000 0000',
  '0071 0000 0000 0000 0004 0005 0006 0007 0000 0005 0000 0000 0000 0000 0000 0000'
];
// 0 floor, 1 wall, 2 star, 3 boundary. First avatar at 71.
const screen = [
  '3333333333333333',
  '3000020100000023',
  '3011100100110103',
  '3000100000010103',
  '3100111110010003',
  '3200000020011103',
  '3011101000000003',
  '3000101011011103',
  '3000001000000203',
  '3333333333333333'
];
const words = [...rom.flatMap(s=>s.split(' ')), ...screen.join('')].map(w=>parseInt(w,16));
if(words.length!==256) throw Error('cartridge size');
const group=(n,f)=>Array.from({length:n},(_,i)=>f(i));
const fields=[
  ...group(256,i=>({name:'m'+i,max:65535,start:words[i]})),
  ...group(16,i=>({name:'r'+i,max:65535})),
  {name:'pc',max:255},{name:'halt',max:1},{name:'cycles',max:65535},
  {name:'cursor',max:255},{name:'draft',max:65535},{name:'digits',max:4}
];
export default {
  id:'cascade-01',root:'.',out:'index.html',template:'page.html',
  styles:['data.css','state.css','cpu.css','wiring.css','panel.css'],
  labels:keys,actions:40, history:{stretch:32,stretches:8},fields,
  data:()=> '/* Boot image. Edit here directly, or change game.mjs and rebuild. */\n:root {\n'+fields.map(f=>'  --init-'+f.name+': '+(f.start??0)+';').join('\n')+'\n}\n'
};
