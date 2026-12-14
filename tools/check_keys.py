"""Check both hands against each other and 61 full-width cap solids in Blender."""
import sys
import numpy as np
from mathutils.bvhtree import BVHTree
name=sys.argv[sys.argv.index('--')+1]
keys=np.loadtxt(name+'-keys.csv',delimiter=',')
trace=np.loadtxt(name+'-trace.csv',delimiter=',',skiprows=1)
faces=np.fromfile(name+'.top','<u4').reshape(-1,4)
hands=np.memmap(name+'.fine','<f4','r').reshape(len(trace),2,int(faces.max())+1,3)
tri=np.concatenate([faces[:,[0,1,2]],faces[:,[2,3,0]]])
def subset(p,mask):
    ids,ps=np.unique(tri[mask[tri].any(axis=1)],return_inverse=True)
    if not len(ids): return None
    return BVHTree.FromPolygons(p[ids].tolist(),ps.reshape(-1,3).tolist(),all_triangles=True)
def board(key,travel):
    points=[]; faces=[]
    for i,(_,x,y,w) in enumerate(keys):
        base=len(points)
        points.extend((x+u*w/2,y+v*8.5,z) for z in [-9,-travel if i==key else 0]
                      for u,v in [(-1,-1),(1,-1),(1,1),(-1,1)])
        for quad in [[0,1,2,3],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]]:
            faces.append([base+j for j in quad])
    return BVHTree.FromPolygons(points,faces)
# The padded wrist rest is independent from the keycaps.
rest=BVHTree.FromPolygons([(x,y,z) for z in [-20.,13.45] for x,y in
    [(-154.,-172.),(170.,-172.),(170.,-103.),(-154.,-103.)]],
    [[0,1,2,3],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]])
bad=[]
for i,(pair,(_,_,_,_,k,travel,_)) in enumerate(zip(hands,trace)):
    a,b=pair
    if a[:,0].max()>=b[:,0].min():
        left=subset(a,a[:,0]>=b[:,0].min())
        right=subset(b,b[:,0]<=a[:,0].max())
        if left.overlap(right): bad.append((i,'hand'))
    for p in pair:
        tree=subset(p,(p[:,1]<-90)&(p[:,2]<14))
        if tree and tree.overlap(rest):bad.append((i,'wrist'))
    if pair[:,:,2].min()>0: continue
    caps=board(k,travel)
    for p in pair:
        tree=subset(p,p[:,2]<=0)
        if tree and tree.overlap(caps): bad.append((i,'key'))
print(len(hands),'pairs,',len(keys),'caps, collisions',bad,flush=True)
assert not bad
