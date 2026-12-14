"""Blender 4.3. Import the exact fine mesh and a rigid monochrome pen."""
from pathlib import Path
import sys
import math
import bpy
import numpy as np
from mathutils import Matrix,Vector

prefix,destination=sys.argv[sys.argv.index('--')+1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
s=bpy.context.scene
s.render.engine='CYCLES'
s.render.film_transparent=True
s.cycles.samples=8
s.render.resolution_x=s.render.resolution_y=1080
s.render.resolution_percentage=100
s.render.fps=100
s.unit_settings.system='METRIC'
s.unit_settings.scale_length=.1
s.world=bpy.data.worlds.new('Studio')
s.world.color=(.33,.33,.33)
q=np.fromfile(prefix+'.top','<u4').reshape(-1,4)
p=np.memmap(prefix+'.fine','<f4','r').reshape(-1,int(q.max())+1,3)
rods=np.loadtxt(prefix+'.csv',delimiter=',')
s.frame_end=len(p)
def obj(name,data):
    o=bpy.data.objects.new(name,data)
    s.collection.objects.link(o)
    return o
def mesh(name,v,faces,luma):
    m=bpy.data.meshes.new(name)
    m.from_pydata(v.tolist(),[],list(faces))
    m.update()
    for f in m.polygons:f.use_smooth=True
    mat=bpy.data.materials.new(name)
    mat.diffuse_color=(luma,luma,luma,1.)
    m.materials.append(mat)
    return obj(name,m)
skin=mesh('Skin • geometric folds',p[0]*.01,q,.63)
base=skin.shape_key_add(name='Rest',from_mix=False)
keys=skin.data.shape_keys
keys.use_relative=False
base.interpolation='KEY_LINEAR'
for i,v in enumerate(p[1:],1):
    k=skin.shape_key_add(name=f'{10*i} ms',from_mix=False)
    k.interpolation='KEY_LINEAR'
    k.data.foreach_set('co',np.ascontiguousarray(.01*v).ravel())
keys.eval_time=0.
keys.keyframe_insert('eval_time',frame=1)
keys.eval_time=(len(p)-1)*10.
keys.keyframe_insert('eval_time',frame=len(p))
for curve in keys.animation_data.action.fcurves:
    for point in curve.keyframe_points:point.interpolation='LINEAR'
profile=[(-74,.1),(-67,4.85),(-66,5),(0,5),(.1,4.96),(.3,5),(71,5),(73,4.6),(74,.05)]
m=48
vertices=np.array([[r*math.cos(i*math.tau/m),r*math.sin(i*math.tau/m),z] for z,r in profile for i in range(m)])
quads=np.array([[m*j+i,m*j+(i+1)%m,m*j+m+(i+1)%m,m*j+m+i] for j in range(len(profile)-1) for i in range(m)])
pen=mesh('Pen',vertices*.01,quads.tolist()+[list(reversed(range(m))),list(range(len(vertices)-m,len(vertices)))],.08)
pen.data.materials.append(bpy.data.materials.new('Barrel'))
pen.data.materials[1].diffuse_color=(.34,.34,.34,1.)
for f in list(pen.data.polygons)[4*m:]:f.material_index=1
pen.rotation_mode='QUATERNION'
prior=None
for i,v in enumerate(rods,1):
    pen.location=v[:3]*.01
    rot=Vector(v[3:]).to_track_quat('Z','Y')
    if prior is not None:rot.make_compatible(prior)
    prior=rot
    pen.rotation_quaternion=rot
    for prop in ('location','rotation_quaternion'):pen.keyframe_insert(prop,frame=i)
f=Vector((.68,-.51,.52)).normalized()
u=f.cross(Vector((1,0,0))).normalized()
a=u.cross(f)
c=math.cos(.68);d=math.sin(.68)
cam=obj('Reference',bpy.data.cameras.new('Ortho'))
cam.data.type='ORTHO'
cam.data.ortho_scale=2.18
cam.rotation_euler=Matrix((a*c-u*d,a*d+u*c,f)).transposed().to_euler()
cam.location=Vector((.22,.93,.41))+f*4
s.camera=cam
for i,(v,power) in enumerate([((1,-1,4),220),((2,3,-1),85)]):
    o=obj('Softbox',bpy.data.lights.new(str(i),'AREA'))
    o.data.energy=power
    o.data.size=2.8
    o.location=v
    o.rotation_euler=(Vector((0,1,0))-o.location).to_track_quat('-Z','Y').to_euler()
for name,i in [('Impulse',23),('Catch',66),('Regrip',107),('Settle',170)]:s.timeline_markers.new(name,frame=i)
for area in bpy.context.screen.areas:
    if area.type=='VIEW_3D':
        area.spaces.active.region_3d.view_perspective='CAMERA'
        area.spaces.active.overlay.show_overlays=False
s.frame_set(55)
bpy.ops.wm.save_as_mainfile(filepath=str(Path(destination).resolve()),compress=True)
bpy.ops.wm.open_mainfile(filepath=str(Path(destination).resolve()))
s=bpy.context.scene
o=bpy.data.objects['Skin • geometric folds']
err=0.
for i in range(len(p)):
    s.frame_set(i+1)
    dep=bpy.context.evaluated_depsgraph_get()
    v=np.empty(p[i].size,'f')
    o.evaluated_get(dep).data.vertices.foreach_get('co',v)
    err=max(err,np.abs(v.reshape(-1,3)*100-p[i]).max())
    pen=bpy.data.objects['Pen']
    assert np.linalg.norm(np.array(pen.location)*100-rods[i,:3])<.001
    assert np.linalg.norm(np.array(pen.rotation_quaternion@Vector((0,0,1)))-rods[i,3:])<.001
print('max vertex error mm',err)
assert err<.001
