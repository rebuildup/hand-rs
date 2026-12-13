"""Check load points against actual subdivided skin and cap/trim against nails.
Run on the archived turn.blend, passing the prefix of the turn cache."""
import sys
from pathlib import Path
import bpy
import numpy as np
from mathutils.bvhtree import BVHTree

path = Path(sys.argv[sys.argv.index('--') + 1])
scene = bpy.context.scene
loads = np.loadtxt(str(path)+'-loads.csv', delimiter=',', skiprows=1).reshape(-1,3,17)
skin = bpy.data.objects['Forearm']
plates = bpy.data.objects['Nail plates']
pivot = bpy.data.objects['Free rod']
for obj in (skin,plates):
    obj.modifiers[0].levels = obj.modifiers[0].render_levels
rows = []
for frame, contacts in enumerate(loads):
    scene.frame_set(frame+1)
    graph = bpy.context.evaluated_depsgraph_get()
    surface = BVHTree.FromObject(skin,graph)
    nails = BVHTree.FromObject(plates,graph)
    errs = []
    for record in contacts:
        if np.linalg.norm(record[5:8]) == 0:
            errs.append(np.nan)
            continue
        _,_,_,dist = surface.find_nearest(record[2:5]*.01)
        errs.append(100*dist)
    # Include the rendered taper, metal bands and bevels in this overlap check.
    count = 0
    for piece in pivot.children:
        mesh = piece.evaluated_get(graph).data
        barrel = BVHTree.FromPolygons([piece.matrix_world @ vert.co for vert in mesh.vertices],
                                       [tuple(p.vertices) for p in mesh.polygons])
        count += len(nails.overlap(barrel))
    rows.append([frame,*errs,count])
np.savetxt(str(path)+'-patch.csv',rows,delimiter=',',header='frame,thumb_mm,index_mm,middle_mm,nail_overlaps')
print('worst contact point to surface distance (mm), max nail overlaps',np.nanmax(rows,axis=0)[1:])
