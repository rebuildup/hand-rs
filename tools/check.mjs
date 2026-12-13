import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const { instance }=await WebAssembly.instantiate(readFileSync('target/wasm32-unknown-unknown/release/hand_motion.wasm'));
const e=instance.exports;
assert.equal(e.quads(),4222);
assert.equal(e.count(),4224);
assert.equal(e.control(25,0),0);
assert.equal(e.reset(1,0,0.05,0.56),1);
const len=e.count()*3;
function sample(mode,tick){
 const ptr=e.frame(mode,tick);
 return new Float32Array(e.memory.buffer,ptr,len+6).slice();
}
for (const [mode,name,step,n] of [[0,'study',100,144],[1,'turn',40,84]]){
 const path=process.argv[2]+'/'+name;
 const native=new Float32Array(readFileSync(path+'.bin').buffer);
 const rod=mode?readFileSync(path+'.csv','utf8').trim().split('\n').map(line=>line.split(',').map(Number)):null;
 let err=0,delta=0;
 assert.equal(native.length,n*len);
 for(let i=0;i<n;i++){
    const pose=sample(mode,i*step);
    for(let j=0;j<len;j++)err=Math.max(err,Math.abs(pose[j]-native[i*len+j]));
    if(mode)for(let j=0;j<6;j++)delta=Math.max(delta,Math.abs(pose[len+j]-rod[i][j]));
 }
 console.log(name,{maxVertexErrorMm:err,rodPositionOrAxisError:delta});
 assert(err<0.01 && delta<0.01);
 const a=sample(mode,step*25);
 sample(mode,step*4);
 assert.deepEqual(sample(mode,step*25),a);
}
assert.equal(e.control(5,.8),1);
assert.notDeepEqual(sample(2,1200),sample(2,1200));
