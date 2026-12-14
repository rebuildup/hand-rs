"""Load an archived scene and verify the coordinates in the evaluated stack."""
import sys
import bpy,numpy as np
from pathlib import Path
from mathutils import Vector
cache=Path(sys.argv[sys.argv.index('--')+1])
frames=np.fromfile(cache,'<f4').reshape(-1,4224,3)
scene=bpy.context.scene
mesh=bpy.data.objects['Forearm']
assert scene.frame_end==len(frames)
for name in ['back','palm']:
    im=bpy.data.images[name]
    assert im.packed_file and list(im.size)==[1120,3360]
    print(name,im.packed_file.size,list(im.pixels[600000:600004]))
mesh.modifiers[0].show_viewport=False
bpy.data.objects['Nail plates'].modifiers[0].show_viewport=False
out=np.empty(frames[0].size,'f')
if cache.with_suffix('.csv').exists():
    rod=np.loadtxt(cache.with_suffix('.csv'),delimiter=',')
    pivot=bpy.data.objects['Free rod']
worst=0.
for i,frame in enumerate(frames):
    scene.frame_set(i+1)
    dg=bpy.context.evaluated_depsgraph_get()
    geom=mesh.evaluated_get(dg).data
    geom.vertices.foreach_get('co',out)
    worst=max(worst,abs(out.reshape(-1,3)*100-frame).max())
    if 'rod' in globals():
        assert (pivot.location*100-Vector(rod[i,:3])).length<.001
        assert (pivot.rotation_quaternion@Vector((0,0,1))-Vector(rod[i,3:])).length<.0001
print('max coordinate difference (mm)',worst)
assert worst<.001
