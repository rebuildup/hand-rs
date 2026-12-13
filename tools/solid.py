"""Closed-profile mesh against triangulated fine skin, Blender background script."""
import sys, numpy as np
from mathutils.bvhtree import BVHTree
from pathlib import Path
args=sys.argv[sys.argv.index('--')+1:]
base=Path(args[0])
rings=[(-74,.1),(-67,4.85),(-66,5),(0,5),(.1,4.96),(.3,5),(71,5),(73,4.6),(74,.05)]
n=48
q=np.fromfile(base.with_suffix('.top'),'<u4').reshape(-1,4)
faces=q[:,[0,1,2,2,3,0]].reshape(-1,3)
p=np.memmap(base.with_suffix('.fine'),'<f4','r').reshape(-1,int(q.max())+1,3)
rod=np.loadtxt(base.with_suffix('.csv'),delimiter=',')
with open(Path(__file__).resolve().parents[1]/'assets/right.bin','rb') as file:
    nv,nf=np.fromfile(file,'<u4',2)
    v=np.fromfile(file,'<f4',10*nv).reshape(-1,10)
    w=v[np.fromfile(file,'<u4').reshape(-1,4),3:8].mean(1)
labels=np.where(w.max(1)>.55,w.argmax(1),5)
ang=np.arange(n)[:,None]*2*np.pi/n
poly=[]
for i in range(len(rings)-1):
    for j in range(n):
        a=i*n+j;b=i*n+(j+1)%n
        poly.extend([[a,b,b+n],[a,b+n,a+n]])
for j in range(1,n-1):
    k=(len(rings)-1)*n
    poly.extend([[0,j+1,j],[k,k+j,k+j+1]])
records=[]
assert len(p)==len(rod)
for frame,(skin,row) in enumerate(zip(p,rod)):
    center,u=row[:3],row[3:]
    e=np.cross(u,[0.,0.,1.]);e/=np.linalg.norm(e)
    shell=np.vstack([center+y*u+r*(np.cos(ang)*e+np.sin(ang)*np.cross(u,e)) for y,r in rings])
    pen=BVHTree.FromPolygons(shell.tolist(),poly,all_triangles=True)
    lo,hi=shell.min(0)-.0001,shell.max(0)+.0001
    xyz=skin[faces]
    keep=np.where(((xyz.min(1)<=hi)&(xyz.max(1)>=lo)).all(1))[0]
    surface=BVHTree.FromPolygons(skin.tolist(),faces[keep].tolist(),all_triangles=True)
    hits=surface.overlap(pen)
    regions=[labels[keep[a]//32] for a,b in hits]
    records.append([frame,len(hits),*np.bincount(regions,minlength=6)])
a=np.array(records)
np.savetxt(args[1],a,fmt='%d',delimiter=',',header='frame,pairs,thumb,index,middle,ring,little,other')
print('frames',len(a),'frames with crossings',np.count_nonzero(a[:,1:],axis=0),'total pairs',a[:,1].sum(),'worst frame',a[a[:,1].argmax()])
if len(args)>2:assert not np.any(a[:,1])
