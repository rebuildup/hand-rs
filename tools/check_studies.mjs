import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync('target/wasm32-unknown-unknown/release/hand_motion.wasm'));
const folder=process.argv[2];
const scenes=['writing','phone','piano','pads','mixer','wave'];
const n=e.fine_count()*3;
assert.equal(e.study_frame(6,0,1),0);
assert.equal(e.study_frame(0,9601,1),0);
const floats=path=>{
  const file=readFileSync(path);
  return new Float32Array(file.buffer,file.byteOffset,file.byteLength/4);
};
for(const [id,name] of scenes.entries()){
  const points=floats(folder+'/'+name+'.fine');
  const props=floats(folder+'/'+name+'.props');
  assert.equal(points.length,121*n);
  let off=0,mesh=0,objects=0;
  for(let i=0;i<=120;i++){
    const ptr=e.study_frame(id,80*i,1);
    assert(ptr);
    const data=new Float32Array(e.memory.buffer,ptr);
    const len=props[off+11]*4;
    assert.equal(data[11]*4,len);
    for(let j=0;j<12;j++)assert(Math.abs(data[j]-props[off+j])<1e-5);
    for(let j=0;j<n;j++)mesh=Math.max(mesh,Math.abs(data[12+j]-points[i*n+j]));
    for(let j=0;j<len;j++)objects=Math.max(objects,Math.abs(data[12+n+j]-props[off+12+j]));
    off+=12+len;
  }
  console.log(name,{mesh,objects,frames:121});
  assert.equal(off,props.length);
  assert(mesh<.001 && objects<.001);
}
