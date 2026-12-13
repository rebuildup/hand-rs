"""Test the exported triangles against the entire hand and all prop surfaces in Blender."""
from mathutils.bvhtree import BVHTree
import numpy as np
import sys
for name in sys.argv[sys.argv.index('--')+1:]:
    quads=np.fromfile(name+'.top','<u4').reshape(-1,4)
    points=np.memmap(name+'.fine','<f4','r').reshape(-1,int(quads.max())+1,3)
    tris=np.vstack([quads[:,[0,1,2]],quads[:,[2,3,0]]])
    idx=tris.tolist()
    verts=list(map(set,idx))
    props=np.fromfile(name+'.props','<f4')
    cur=0
    faults=[]
    for i,p in enumerate(points):
        end=cur+12+int(props[cur+11])*4
        scene=props[cur+12:end].reshape(-1,4)
        cur=end
        tree=BVHTree.FromPolygons(p.tolist(),idx,all_triangles=True)
        hits=[a for a,b in tree.overlap(tree) if a<b and verts[a].isdisjoint(verts[b])]
        crossings=[]
        if len(scene):
            objects=BVHTree.FromPolygons(scene[:,:3].tolist(),np.arange(len(scene)).reshape(-1,3).tolist(),all_triangles=True)
            crossings=[a for a,b in tree.overlap(objects)]
        if hits or crossings:
            faults.append(i)
            if len(faults)<6:
                print(name,i,[(len(x),np.round(p[tris[x]].mean((0,1)),1).tolist()) for x in [hits,crossings] if x],flush=True)
    print(name,len(points),'frames',len(faults),'failed',faults,flush=True)
    assert cur==len(props)
    if faults:raise ValueError(name)
