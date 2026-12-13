"""Open the baked study.blend and add separate animated anatomical objects.
blender -b output/scene/study.blend -P tools/blender_atlas.py -- output/atlas.bin output/hand.blend
"""
import bpy
from pathlib import Path
import csv
import numpy as np
import sys

cache,destination=sys.argv[sys.argv.index('--')+1:]
root=Path(__file__).resolve().parents[1]/'assets'
s=bpy.context.scene
with open(root/'atlas.bin','rb') as f:
    n,t,nb=np.fromfile(f,'<u4',3).astype(int)
    bind=np.fromfile(f,'<f4',16*n).reshape(n,16)
    faces=np.fromfile(f,'<u4').reshape(-1,3)
frames=np.memmap(cache,'<f4','r').reshape(-1,n,3)
assert s.frame_end==len(frames)

def group(name):
    c=bpy.data.collections.new(name)
    s.collection.children.link(c)
    return c
bones=group('01   Skeleton')
muscles=group('02   Forearm muscles')
intrinsic=group('03   Hand muscles')
shell=group('04   Skin and nails')
for name in ['Forearm','Nail plates']:
    o=bpy.data.objects[name]
    for c in list(o.users_collection):c.objects.unlink(o)
    shell.objects.link(o)
shell.hide_render=True
shell.hide_viewport=True
s.frame_set(1)
action=bpy.data.objects['Forearm'].data.shape_keys.animation_data.action
def material(name,color,roughness):
    m=bpy.data.materials.new(name)
    m.use_nodes=True
    m.diffuse_color=(*color,1.)
    bs=m.node_tree.nodes['Principled BSDF']
    bs.inputs['Base Color'].default_value=m.diffuse_color
    bs.inputs['Roughness'].default_value=roughness
    bs.inputs['Specular IOR Level'].default_value=.31
    if name!='Bone':
        attr=m.node_tree.nodes.new('ShaderNodeVertexColor')
        attr.layer_name='Fascia'
        m.node_tree.links.new(attr.outputs[0],bs.inputs['Base Color'])
    return m
bone=material('Bone',(.71,.548,.375),.47)
tissue=material('Muscle with tendinous ends',(.43,.06,.039),.39)
idx=0
with open(root/'atlas.csv') as table:
    for part in csv.DictReader(table):
        start,count,num=[int(part[k]) for k in ['start','vertices','triangles']]
        verts=slice(start,start+count)
        tag=int(bind[start,11])
        collection=bones if tag==0 else intrinsic if tag==4 else muscles
        label=part['object']+'   '+part['name']
        mesh=bpy.data.meshes.new(label)
        loops=faces[idx:idx+num]-start
        assert loops.max()<count
        mesh.from_pydata((frames[0,verts]*.01).tolist(),[],loops.tolist())
        idx+=num
        mesh.update()
        for poly in mesh.polygons:poly.use_smooth=True
        obj=bpy.data.objects.new(label,mesh)
        collection.objects.link(obj)
        obj['BodyParts3D']=part['object']
        obj['name_en']=part['name']
        mesh.materials.append(bone if not tag else tissue)
        if tag:
            xyz=bind[verts,:3]
            v=bind[verts,12:13]
            red=np.array([.48,.059,.032]) if tag!=4 else np.array([.54,.072,.035])
            tint=red*(1-v)+np.array([.78,.725,.635])*v
            tint*=.93+.105*np.sin(.94*xyz[:,0:1]+.38*xyz[:,2:3])
            ca=mesh.color_attributes.new('Fascia','FLOAT_COLOR','POINT')
            ca.data.foreach_set('color',np.column_stack((tint,np.ones(count))).astype('f').ravel())
        obj.shape_key_add(name='Basis',from_mix=False)
        for i in range(1,len(frames)):
            key=obj.shape_key_add(name=f'Sample {i+1:03d}',from_mix=False)
            key.data.foreach_set('co',np.ascontiguousarray(frames[i,verts]*.01).ravel())
        keys=mesh.shape_keys
        keys.animation_data_create()
        keys.animation_data.action=action
        sub=obj.modifiers.new('Surface smoothing','SUBSURF')
        sub.levels=0
        sub.render_levels=1
assert idx==len(faces)
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type=='VIEW_3D':
            space=area.spaces.active
            space.shading.color_type='VERTEX'
            space.shading.show_cavity=True
            space.shading.cavity_type='WORLD'
s.frame_set(63)
s.camera.data.ortho_scale=4.07
s['attribution']='BodyParts3D © Database Center for Life Science, adapted; CC BY-SA 2.1 JP. Human Base Meshes 1.4.1 CC0.'
readme=bpy.data.texts.new('README')
readme.write(Path(__file__).resolve().parents[1].joinpath('notices/anatomy.md').read_text())
bpy.ops.wm.save_as_mainfile(filepath=str(Path(destination).resolve()),compress=True)
