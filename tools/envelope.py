"""Signed distance proxy to the plane of the closest skin quad centre.
Exclude the proximal crop. Does not check collisions within the atlas."""
from pathlib import Path
import numpy as np
from scipy.spatial import cKDTree
import sys

root=Path('assets')
cache=Path(sys.argv[1])
count=np.fromfile(root/'atlas.bin','<u4',count=1)[0]
bind=np.memmap(root/'atlas.bin','<f4','r',offset=12,shape=(count,16))
quads=np.fromfile(root/'right.bin','<u4',offset=8+4224*40).reshape(-1,4)
skin=np.memmap(cache/'study.bin','<f4','r').reshape(-1,4224,3)
atlas=np.memmap(cache/'atlas.bin','<f4','r').reshape(-1,count,3)
assert len(skin)==len(atlas)==144
rows=[]
for frame,(p,x) in enumerate(zip(skin,atlas)):
    a,b,c,d=p[quads].transpose(1,0,2)
    n=np.cross(c-a,d-b);n/=np.linalg.norm(n,axis=1)[:,None]
    center=(a+b+c+d)/4
    dist,index=cKDTree(center).query(x)
    out=np.sum((x-center[index])*n[index],axis=1)
    bone=bind[:,11]==0
    rows.append([frame,*[out[mask&(x[:,1]>-219)].max() for mask in (bone,~bone)]])
np.savetxt(cache/'envelope.csv',rows,delimiter=',',header='frame,bone_max_mm,soft_max_mm',fmt=['%d','%.5f','%.5f'])
print('Peak signed bone / tissue distances and frames',np.max(rows,axis=0)[1:],np.argmax(rows,axis=0)[1:])
