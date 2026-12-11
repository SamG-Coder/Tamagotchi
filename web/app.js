import init, { Machine } from './p1.js';
import { mountShell } from './shell.js';

const $ = id => document.getElementById(id);
mountShell($('device'));
const context = $('lcd').getContext('2d');
const icons = [
  ['001000010','101010111','101010111','111110111','011100010','001000010','001000010','001000010','001000010'],
  ['000111000','001010100','010000010','010000010','001000100','001111100','001000100','001111100','000111000'],
  ['000000000','001111100','011111110','110111011','111111111','110000011','010000010','000000000','000000000'],
  ['000111000','000111000','000111000','111111111','111111111','111111111','000111000','000111000','000111000'],
  ['001000100','010001000','001000100','000000000','111111111','011111110','001111100','000111000','001111100'],
  ['001111100','010000010','110111011','100010001','101010101','101010101','110000011','010000010','001111100'],
  ['000001000','000011001','001111010','111111010','111111001','111111010','001111010','000011001','000001000'],
  ['000000000','011101110','111111111','111111111','111111111','011111110','001111100','000111000','000010000']
];
let lastFrame, lastContrast;
function render() {
  const data = machine.lcd(), contrast = machine.peek(0xf72);
  if (lastContrast===contrast && lastFrame && data.every((v,i)=>v===lastFrame[i])) return;
  lastFrame=data; lastContrast=contrast;
  const g=context;
  g.clearRect(0,0,640,600);
  g.fillStyle='#202a26';
  for(let i=0;i<512;i++) {
    g.globalAlpha=data[i] ? .56 + .43*Math.sqrt(contrast/15) : .061;
    g.fillRect(32+(i%32)*18,156+Math.floor(i/32)*18,16.6,16.6);
  }
  for(let n=0;n<8;n++){
    const x=65+(n%4)*146, y=n<4?43:485;
    g.globalAlpha=data[512+n] ? .88 : .174;
    icons[n].forEach((line,row)=>{
      for(let k=0;k<line.length;k++) if(line[k]==='1') g.fillRect(x+k*8,y+row*8,8,8);
    });
  }
}

let machine, playing=true, rate=1, muted=false, inspecting=false;
let then=performance.now(), debt=0, lastInspect=0, noticeTimer;
let audio, nextSound=0;
const clock=32768;
function notify(message, duration=3300){
  clearTimeout(noticeTimer);
  $('message').textContent=String(message);
  $('message').hidden=false;
  noticeTimer=setTimeout(()=>$('message').hidden=true,duration);
}
function icon(id,name,label,title=label){
  $(id).querySelector('use').setAttribute('href','#'+name);
  $(id).setAttribute('aria-label',label);
  $(id).title=title;
}
function soundOn(){
  if(muted || !window.AudioContext) return;
  if(!audio) {
    try { audio=new AudioContext({latencyHint:'interactive'}); }
    catch { muted=true;icon('audio','mute','Unmute');notify('Audio unavailable in this browser.');return; }
  }
  if(audio.state==='suspended') audio.resume().catch(()=>{});
}
function schedule(samples) {
  if(!audio || muted || !samples.length || audio.state!=='running') return;
  // Preserve the high/low intervals of R43, including the envelope and brief shots.
  const start=Math.max(nextSound,audio.currentTime+.026);
  nextSound=start+samples.length/(2*clock*rate);
  if(!samples.some(v=>v!==0)) return;
  const buffer=audio.createBuffer(1,samples.length,clock*2);
  const channel=buffer.getChannelData(0);
  for(let i=0;i<samples.length;i++) channel[i]=samples[i]*.105;
  const src=audio.createBufferSource();
  src.buffer=buffer;src.playbackRate.value=rate;
  src.connect(audio.destination);src.start(start);
}
function advance(now=performance.now()){
  if(!machine) return;
  const dt=Math.max(0,now-then);
  then=Math.max(then,now);
  if(!playing) return;
  debt+=dt*clock*rate/1000;
  // Use whole oscillator ticks. Preserve elapsed time across background tabs.
  const n=Math.min(Math.floor(debt),clock*60);
  debt-=n;
  if(!n) return;
  if(audio && !muted && n<clock/8 && !document.hidden) schedule(machine.run_audio(n));
  else {machine.run(n);nextSound=0;}
  if(machine.error()) {
    playing=false;updatePlay();
    notify(machine.error()+' · Reset or load another ROM.',10000);
  }
}
function frame(){
  const now=performance.now();
  advance(now);
  render();
  if(inspecting && now-lastInspect>90){refreshPanel();lastInspect=now;}
  requestAnimationFrame(frame);
}
function updatePlay(){
  document.body.classList.toggle('stopped',!playing);
  $('paused').hidden=playing;
  const label=playing?'Pause':'Resume';
  icon('toggle',playing?'pause':'play',label,label+' (Space)');
  if(inspecting) refreshPanel();
}
function pause(){
  advance();
  if(machine.error()){notify(machine.error());return;}
  playing=!playing;
  then=performance.now();
  nextSound=0;
  updatePlay();
}
function toggleAudio(){
  muted=!muted;
  if(!muted) soundOn();
  nextSound=0;
  const label=muted?'Unmute':'Mute';
  icon('audio',muted?'mute':'vol',label,label+' (M)');
}
const keys=Array.from(document.querySelectorAll('.key'));
const held=new Map();
function syncKeys(){
  let mask=0;
  for(const {pin} of held.values()) mask|=pin;
  for(const key of keys) key.classList.toggle('down',!!(mask&Number(key.dataset.pin)));
  machine.buttons(mask);
}
function press(key,source){
  if(!machine) return;
  soundOn();advance();
  // End any artificially extended tap before starting the next one. Real
  // simultaneous presses remain down and share a single K0 interrupt line.
  for(const [id,data] of held) {
    if(data.pending) {held.delete(id);syncKeys();}
  }
  if(held.has(source))return;
  held.set(source,{pin:Number(key.dataset.pin),start:performance.now()});
  syncKeys();
}
function release(source){
  const data=held.get(source);
  if(!data) return;
  const delay=playing?32-(performance.now()-data.start):0;
  // A tap between animation frames still has a measurable contact interval.
  if(delay>0) {
    data.pending=true;
    setTimeout(()=>{ if(held.get(source)===data) release(source); },Math.ceil(delay));
    return;
  }
  advance();held.delete(source);syncKeys();
}
function releaseAll(){
  held.clear();if(machine) syncKeys();
}
for(const key of keys){
  key.addEventListener('pointerdown',e=>{
    if(e.button!==0) return;
    key.setPointerCapture(e.pointerId);press(key,e.pointerId);
  });
  for(const type of ['pointerup','pointercancel','lostpointercapture']) key.addEventListener(type,e=>release(e.pointerId));
  key.addEventListener('click',e=>{
    if(e.detail===0 && !e.pointerType) {press(key,key.id);release(key.id);}
  });
}
window.addEventListener('blur',releaseAll);
document.addEventListener('visibilitychange',()=>{advance();if(document.hidden)releaseAll();});
window.addEventListener('keydown',e=>{
  if(!machine || e.ctrlKey || e.altKey || e.metaKey || $('guide').open || e.target.matches('input,select')) return;
  if(e.key==='Escape'){
    $('stateMenu').hidden?panel(false):menu(false);
    return;
  }
  if(e.code==='Space' && e.target.matches('button:focus-visible')) return;
  const key=keys.find(k=>k.id===e.code.replace('Key','key'));
  if(key || ['Space','KeyI','KeyM'].includes(e.code)) {
    e.preventDefault();
    if(e.repeat)return;
    if(key)press(key,e.code);
    else if(e.code==='Space')pause();
    else if(e.code==='KeyM') toggleAudio();
    else panel(!inspecting);
  }
});
window.addEventListener('keyup',e=>release(e.code));

function boot(m,name,isTest){
  releaseAll();machine?.free();machine=m;
  $('romName').textContent=name;
  $('romName').title=name;
  $('returnTest').hidden=isTest;
  $('useTest').hidden=isTest;
  const hints=isTest?['Display','Buzzer','Icons']:['Left','Middle','Right'];
  document.querySelectorAll('#hints b').forEach((el,i)=>{
    el.textContent=hints[i];
    keys[i].setAttribute('aria-label',String.fromCharCode(65+i)+' · '+hints[i]);
  });
  $('message').hidden=true;
  debt=0;nextSound=0;then=performance.now();
  playing=true;updatePlay();render();
}
function useTest(){
  $('guide').close();boot(Machine.diagnostic(),'Diagnostic ROM',true);
}
function downloadState(){
  advance();
  const data=machine.save();
  const link=document.createElement('a');
  link.download='Tamagotchi-'+hex(machine.checksum(),8)+'-'+Date.now()+'.sav';
  link.href=URL.createObjectURL(new Blob([data],{type:'application/octet-stream'}));
  link.click();setTimeout(()=>URL.revokeObjectURL(link.href),10000);
}
async function loadFile(file,state=false){
  if(!file)return;
  try{
    if(file.size>12288) throw new Error('Expected an uncompressed P1 ROM or save state.');
    const data=new Uint8Array(await file.arrayBuffer());
    if(state || file.name.toLowerCase().endsWith('.sav')){
      machine.restore(data);
      releaseAll();debt=0;nextSound=0;then=performance.now();
      render();updatePlay();notify('State restored');
    }else boot(new Machine(data),file.name,false);
  }catch(err){notify(err.message || err,6000);}
}
function menu(open){
  $('stateMenu').hidden=!open;
  $('stateBtn').setAttribute('aria-expanded',String(open));
}
$('stateBtn').onclick=()=>menu($('stateMenu').hidden);
document.addEventListener('click',e=>{if(!e.target.closest('#stateBtn'))menu(false);});
$('saveFile').onclick=downloadState;
$('openFile').onclick=()=>$('stateInput').click();
$('load').onclick=()=>{soundOn();$('romInput').click();};
$('returnTest').onclick=$('useTest').onclick=useTest;
$('helpBtn').onclick=()=>$('guide').showModal();
$('closeGuide').onclick=()=>$('guide').close();
for(const id of ['romInput','stateInput']) $(id).onchange=e=>{
  loadFile(e.target.files[0],id==='stateInput');e.target.value='';
};
document.addEventListener('dragover',e=>{e.preventDefault();document.body.classList.add('drag');});
document.addEventListener('dragleave',e=>{if(!e.relatedTarget)document.body.classList.remove('drag');});
document.addEventListener('drop',e=>{
  e.preventDefault();document.body.classList.remove('drag');loadFile(e.dataTransfer.files[0]);
});
$('toggle').onclick=pause;
$('audio').onclick=toggleAudio;
$('restart').onclick=()=>{
  releaseAll();machine.reset();debt=0;then=performance.now();
  playing=true;updatePlay();notify('Device reset',1300);
};
$('speed').onchange=e=>{
  advance();rate=Number(e.target.value);nextSound=0;
  $('rateLabel').textContent=rate+'×';e.target.blur();
};

function hex(n,len=1){return n.toString(16).toUpperCase().padStart(len,'0');}
function panel(open){
  inspecting=open;
  $('inspect').setAttribute('aria-pressed',String(open));
  document.querySelector('main').classList.toggle('expanded',open);
  $('panel').hidden=!open;
  if(open) refreshPanel();
  if(innerWidth<=900) $(open?'panel':'bench').scrollIntoView({behavior:'smooth',block:'nearest'});
}
function refreshPanel(){
  const regs=machine.registers();
  $('mode').textContent=machine.error()?'Fault':!playing?'Paused':machine.halted()?'HALT':'Active';
  $('registers').innerHTML=['PC','OP','A','B','X','Y','SP','IDZC'].map((k,i)=>
    '<div>'+k+'<code>'+(i===7?regs[i].toString(2).padStart(4,'0'):hex(regs[i],[4,3,1,1,3,3,2][i]))+'</code></div>').join('');
  const stats={
    'Oscillator ticks':machine.ticks().toLocaleString('en-US'),
    Instructions:machine.retired().toLocaleString('en-US'),
    Interrupts:machine.interrupts().toString(),
    'Watchdog resets':machine.watchdog_resets(),
    ['SEG at COM'+machine.common()]:hex(machine.segments(machine.common()),10),
    'K03 … K00':machine.peek(0xf40).toString(2).padStart(4,'0'),
    'Buzzer':machine.buzzer_hz()?machine.buzzer_hz().toFixed(1)+' Hz':'Off',
    'ROM CRC32':hex(machine.checksum(),8)
  };
  $('stats').innerHTML=Object.entries(stats).map(([k,v])=>'<dt>'+k+'</dt><dd>'+v+'</dd>').join('');
  $('volts').textContent=(machine.battery_mv()/1000).toFixed(2)+' V';
  $('battery').value=machine.battery_mv();
  const start=Number($('memory').value);
  const lines=[];
  for(let n=0;n<(start===0xe00?10:8);n++){
    const addr=start+16*n+(start===0xe00 && n>=5?48:0);
    const digits=Array.from({length:16},(_,j)=>hex(machine.peek(addr+j))).join('');
    lines.push(hex(addr,3)+'   '+digits.match(/.{4}/g).join(' '));
  }
  $('dump').textContent=lines.join('\n');
}
$('inspect').onclick=()=>panel(!inspecting);
$('closePanel').onclick=()=>panel(false);
$('battery').oninput=e=>{machine.set_battery_mv(Number(e.target.value));refreshPanel();};
$('memory').onchange=refreshPanel;
function step(singleTick){
  if(playing)pause();
  if(singleTick)machine.run(1);else machine.step();
  if(machine.error())notify(machine.error());
  refreshPanel();render();
}
$('stepButton').onclick=()=>step(false);
$('cycleButton').onclick=()=>step(true);

async function start(){
  await init();
  useTest();
  requestAnimationFrame(frame);
}
start().catch(err=>{ $('romName').textContent='Startup failed';notify(String(err),60000); });
