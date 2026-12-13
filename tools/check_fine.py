"""Blender background test for the subdivided, displaced geometry."""
import sys
import numpy as np
from mathutils.bvhtree import BVHTree
name=sys.argv[sys.argv.index('--')+1]
faces=np.fromfile(name+'.top','<u4').reshape(-1,4)
points=np.memmap(name+'.fine','<f4','r').reshape(-1,int(faces.max())+1,3)
f=np.concatenate([faces[:,[0,1,2]],faces[:,[2,3,0]]])
ids=f.tolist()
verts=list(map(set,ids))
collisions={}
for i,p in enumerate(points):
    tree=BVHTree.FromPolygons(p.tolist(),ids,all_triangles=True)
    hits=[(a,b) for a,b in tree.overlap(tree) if a<b and verts[a].isdisjoint(verts[b])]
    if hits:collisions[i]=len(hits)
    if i%15==0:print(name,i,len(collisions),hits[:3],flush=True)
print(name,len(points),'frames',len(collisions),'failed',collisions,flush=True)
assert not collisions
