import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const { instance }=await WebAssembly.instantiate(readFileSync('target/wasm32-unknown-unknown/release/hand_motion.wasm'));
const e=instance.exports;
assert.equal(e.quads(),4222);
assert.equal(e.count(),4224);
assert.equal(e.control(25,0),0);
assert.equal(e.reset(1,0,12,4,1),1);
const len=e.count()*3;
function sample(mode,tick){
 const ptr=e.frame(mode,tick);
 return new Float32Array(e.memory.buffer,ptr,len+6).slice();
}
for (const [mode,name,step,n] of [[0,'study',100,144],[1,'turn',24,187]]){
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
const count=new Uint32Array(e.memory.buffer,e.atlas_data(),3)[0];
const reference=new Float32Array(readFileSync(process.argv[2]+'/atlas.bin').buffer);
assert.equal(reference.length,144*count*3);
let maxDelta=0;
for(let frame=0;frame<144;frame++){
  e.frame(0,frame*100);
  const ptr=e.atlas_frame(0);
  const x=new Float32Array(e.memory.buffer,ptr,3*count);
  for(let j=0;j<x.length;j++)maxDelta=Math.max(maxDelta,Math.abs(x[j]-reference[frame*x.length+j]));
}
console.log('atlas max difference (mm)',maxDelta);
assert(maxDelta<.001);
for(const [mode,name,step,nFrames] of [[1,'turn',24,187],[3,'gestures',100,121],[4,'thumb',100,121]]){
 const ref=new Float32Array(readFileSync(process.argv[2]+'/'+name+'.fine').buffer);
 const n=e.fine_count()*3;assert.equal(ref.length,nFrames*n);
 let max=0;
 for(let i=0;i<nFrames;i++){
   e.frame(mode,step*i);
   const ptr=e.fine_frame(1);
   const actual=new Float32Array(e.memory.buffer,ptr,n);
   for(let j=0;j<n;j++)max=Math.max(max,Math.abs(actual[j]-ref[i*n+j]));
 }
 console.log(name,'fine error (mm)',max);
 assert(max<.001);
}
if(process.argv[3]){
 const stem=process.argv[3], len=e.fine_count()*6;
 const native=new Float32Array(readFileSync(stem+'.fine').buffer);
 const trace=readFileSync(stem+'-trace.csv','utf8').trim().split('\n').slice(1);
 const keys=readFileSync(stem+'-keys.csv','utf8').trim().split('\n').map(row=>row.split(',').map(Number));
 assert.equal(e.typing_frame(e.typing_ticks()+1,1),0);
 assert.equal(e.typing_ticks(),(trace.length-1)*60);
 assert.equal(native.length,trace.length*len);
 let err=0, text='';
 for(const [i,row] of trace.entries()){
   const [time,entered,side,digit,key,depth,force]=row.split(',').map(Number);
   const ptr=e.typing_frame(i*60,1);
   const a=new Float32Array(e.memory.buffer,ptr,len+6+keys.length*5+entered);
   for(let j=0;j<len;j++)err=Math.max(err,Math.abs(a[j]-native[i*len+j]));
   assert.deepEqual(Array.from(a.slice(len,len+4)),[entered,side,digit,key]);
   assert(Math.abs(a[len+4]-force)<.001);
   assert.equal(a[len+5],keys.length);
   for(let k=0;k<keys.length;k++){
     const off=len+6+k*5;
     assert.deepEqual(Array.from(a.slice(off,off+4)),keys[k]);
     assert(Math.abs(a[off+4]-(key===k?depth:0))<.001);
   }
   if(entered>text.length)text+=String.fromCharCode(keys[key][0]);
   assert.equal(String.fromCharCode(...a.slice(len+6+keys.length*5)),text);
 }
 console.log('paired hands',{frames:trace.length,err,text});
 for(let i=0;i<text.length;i++){
   const tick=e.typing_strike(i);
   const ptr=e.typing_frame(tick,1);
   const stats=new Float32Array(e.memory.buffer,ptr+len*4,6);
   assert.equal(stats[0],i+1);
   assert(stats[4]>.28);
   assert.equal(keys[stats[3]][0],text.charCodeAt(i));
 }
 assert(e.typing_strike(text.length)>e.typing_ticks());
 assert(err<.001);
}
