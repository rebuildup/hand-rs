"""Verify the 64 objects with their evaluated shape keys at integer frames."""
from pathlib import Path
import bpy, sys, csv
import numpy as np
root=Path(__file__).resolve().parents[1]/'assets'
cache=Path(sys.argv[sys.argv.index('--')+1])
count=int(np.fromfile(root/'atlas.bin','<u4',count=1)[0])
native=np.memmap(cache,'<f4','r').reshape(-1,count,3)
objects={o['BodyParts3D']:o for o in bpy.data.objects if 'BodyParts3D' in o}
parts=list(csv.DictReader((root/'atlas.csv').read_text().splitlines()))
assert len(objects)==len(parts)==64
assert bpy.context.scene.frame_end==len(native)
points=np.empty_like(native[0])
worst=0.
for frame,target in enumerate(native):
    bpy.context.scene.frame_set(frame+1)
    graph=bpy.context.evaluated_depsgraph_get()
    for part in parts:
        start,n=int(part['start']),int(part['vertices'])
        o=objects[part['object']].evaluated_get(graph)
        o.data.vertices.foreach_get('co',points[start:start+n].ravel())
    err=abs(points*100-target).max()
    assert err<.001,(frame,err)
    worst=max(worst,err)
print('64 objects x',len(native),'frames. Max vertex residual (mm)',worst)
