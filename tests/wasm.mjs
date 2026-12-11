// Run with Node 22+ from the project root after build.ps1.
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { crc32 } from 'node:zlib';
import assert from 'node:assert/strict';
import { initSync, Machine } from '../web/p1.js';
const log = execFileSync('cargo',['run','--locked','--quiet','--example','replay'],{encoding:'utf8'});
initSync({module:readFileSync('web/p1_bg.wasm')});
let m = Machine.diagnostic();
let elapsed = 0, audible=0;
for (const line of log.trim().split(/\r?\n/)) {
  const [ticks,pins,state,lcd,wave]=line.split(',').map(Number);
  m.buttons(pins);
  const sound = m.run_audio(ticks);
  elapsed += ticks;
  if (sound.some(s=>s)) audible++;
  assert.equal(m.error(),'');
  assert.equal(crc32(new Uint8Array(sound.buffer,sound.byteOffset,sound.byteLength)),wave);
  assert.equal(crc32(m.lcd()),lcd);
  assert.equal(crc32(m.save()),state);
  const bytes=m.save();
  m.reset();
  m.restore(bytes);
  assert.equal(m.ticks(),BigInt(elapsed));
}
assert(audible>0);
assert.equal(m.watchdog_resets(),0);
console.log('Native and WASM match across',elapsed,'ticks and 512 checkpoints, including',audible,'audio blocks with buzzer output.');
m.free();
