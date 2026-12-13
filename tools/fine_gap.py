"""Closest fine-skin vertex to the straight part of the shaft, by digit."""
import numpy as np
from pathlib import Path
import sys
path=Path(sys.argv[1])
with open(Path(__file__).resolve().parents[1]/'assets/right.bin','rb') as h:
    n,m=np.fromfile(h,'<u4',2)
    weights=np.fromfile(h,'<f4',10*n).reshape(-1,10)[:,3:8]
    coarse=np.fromfile(h,'<u4').reshape(-1,4)
fine=np.fromfile(path.with_suffix('.top'),'<u4').reshape(len(coarse),16,4)
points=np.memmap(path.with_suffix('.fine'),'<f4','r').reshape(-1,int(fine.max())+1,3)
rod=np.loadtxt(path.with_suffix('.csv'),delimiter=',')
active=np.loadtxt(str(path)+'-trace.csv',delimiter=',',skiprows=1)[:,6:9]>0
regions=weights[coarse].mean(1)
labels=np.where(regions.max(1)>.56,regions.argmax(1),5)
groups=[np.unique(fine[labels==d]) for d in range(6)]
assert len(points)==len(rod)==len(active)
out=[]
for p,row in zip(points,rod):
    u=row[3:]
    d=p-row[:3]
    axial=(d*u).sum(1)
    gap=np.linalg.norm(d-u*axial[:,None],axis=1)-5
    gap[(axial< -67)|(axial>71)]=np.inf
    out.append([gap[g].min() for g in groups])
data=np.array(out)
np.savetxt(str(path)+'-fine-gap.csv',data,delimiter=',',header='thumb,index,middle,ring,little,other')
print('minimum (mm)',data.min(0))
print('loaded min/max (mm)',data[:,:3][active].min(),data[:,:3][active].max())
print('no load min (mm)',data[:,:3][~active].min())
