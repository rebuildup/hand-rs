"""Blender background script. Check disjoint triangle intersections on baked skin."""
from pathlib import Path
import sys
import numpy as np
from mathutils.bvhtree import BVHTree
sys.path.insert(0,str(Path(__file__).parent))
from sections import read

rest,_,triangles=read(Path(__file__).resolve().parents[1]/'assets/right.bin')
vertices=[set(t) for t in triangles]
indices=triangles.tolist()
failed=False
for cache in sys.argv[sys.argv.index('--')+1:]:
    frames=np.fromfile(cache,'<f4').reshape(-1,len(rest),3)
    collisions={}
    for frame,v in enumerate(frames):
        tree=BVHTree.FromPolygons(v.tolist(),indices,all_triangles=True)
        hits=[(i,k) for i,k in tree.overlap(tree) if i<k and vertices[i].isdisjoint(vertices[k])]
        if hits:
            collisions[frame]=len(hits)
    failed|=bool(collisions)
    print(cache,len(frames),'frames, intersecting frames',len(collisions),collisions)
if failed: raise RuntimeError('Skin intersects itself')
