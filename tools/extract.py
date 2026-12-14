"""Run inside Blender with the Human Base Meshes v1.4.1 file open."""
import bpy
import numpy as np
o = bpy.data.objects['Hand  - Realistic']
for col in list(o.users_collection):
    col.objects.unlink(o)
bpy.context.scene.collection.objects.link(o)
o.hide_viewport = False
o.hide_set(False)
o.modifiers[0].levels = 1
bpy.context.view_layer.update()
m = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
v = np.array([o.matrix_world @ p.co for p in m.vertices])*1000
f = np.array([list(p.vertices) for p in m.polygons], dtype=int)
np.savez("raw1.npz",v=v,f=f)
