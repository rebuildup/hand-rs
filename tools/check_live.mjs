import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync('target/wasm32-unknown-unknown/release/hand_motion.wasm'));
const path=process.argv[2];
const rod=readFileSync(path+'.csv','utf8').trim().split('\n').map(row=>row.split(',').map(Number));
const native=new Float32Array(readFileSync(path+'.fine').buffer);
assert.equal(e.live_setup(12,4,1,-1,1,0),0);
assert.equal(e.live_setup(12,4,1,.52,1,0),(rod.length-1)*24);
const n=e.count()*3, m=e.fine_count()*3;
assert.equal(native.length,rod.length*m);
let mesh=0, barrel=0, axis=0;
for(const [i,row] of rod.entries()){
  const ptr=e.frame(5,i*24);
  const pose=new Float32Array(e.memory.buffer,ptr+4*n,6);
  for(let j=0;j<3;j++){
    barrel=Math.max(barrel,Math.abs(row[j]-pose[j]));
    axis=Math.max(axis,Math.abs(row[j+3]-pose[j+3]));
  }
  const fp=e.fine_frame(1);
  const detail=new Float32Array(e.memory.buffer,fp,m);
  for(let j=0;j<m;j++)mesh=Math.max(mesh,Math.abs(detail[j]-native[m*i+j]));
}
console.log({frames:rod.length,mesh,barrel,axis});
assert(mesh<.01 && barrel<.001 && axis<1e-5);
for(const mu of [.2,.52]){
  e.live_setup(12,4,1,mu,1,0);
  e.frame(5,1536);
  const stats=new Float32Array(e.memory.buffer,e.live_readout(),19);
  const contacts=[1,7,13].filter(i=>stats[i]>0).length;
  console.log({mu,angle:stats[0],contacts});
  assert.equal(contacts,mu===.2?0:3);
}
