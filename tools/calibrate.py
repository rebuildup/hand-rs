"""One offline bind correction pass using several training poses. Re-bake the
internal vertices after running. No changes to the rig, skin or pose curves."""
import sys
from pathlib import Path
import numpy as np
from scipy.spatial import cKDTree
from scipy.sparse import csr_matrix

root=Path('assets')
cache=Path(sys.argv[1])
file=root/'atlas.bin'
count=np.fromfile(file,'<u4',count=1)[0]
bind=np.memmap(file,'<f4','r+',offset=12,shape=(count,16))
faces=np.fromfile(file,'<u4',offset=12+64*int(count)).reshape(-1,3)
quads=np.fromfile(root/'right.bin','<u4',offset=8+4224*40).reshape(-1,4)
rest=np.fromfile(root/'right.bin','<f4',offset=8,count=4224*10).reshape(-1,10)[:,:3]
skin=np.memmap(cache/'study.bin','<f4','r').reshape(-1,4224,3)
points=np.memmap(cache/'atlas.bin','<f4','r').reshape(-1,count,3)

def frames(p):
    a,b,c,d=p[quads].transpose(1,0,2)
    def unit(v):return v/np.linalg.norm(v,axis=1)[:,None]
    n=unit(np.cross(c-a,d-b))
    return (a+b+c+d)/4,n
_,normals=frames(rest)
worst=np.zeros(count)
move=np.zeros_like(points[0])
for i in [0,23,42,57,71,82,91,100,105,117,128]:
    centre,n=frames(skin[i])
    dist,index=cKDTree(centre).query(points[i])
    sdf=np.sum((points[i]-centre[index])*n[index],axis=1)
    mask=(dist<10)&(sdf>-.90)&(points[i,:,1]>-231)&(sdf+.9>worst)
    worst[mask]=sdf[mask]+.9
    move[mask]=-worst[mask,None]*normals[index[mask]]
edges=csr_matrix((np.ones(faces.size),(faces.ravel(),np.roll(faces,1,axis=1).ravel())),shape=(count,count))
deg=np.maximum(1,edges.sum(axis=1).A)
spread=move.copy()
for _ in range(4):spread=.45*spread+.55*(edges@spread)/deg
bind[:,:3]+=move*.55+spread*.68
bind.flush()
