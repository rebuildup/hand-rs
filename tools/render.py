"""blender -b -t 8 -P tools/render.py -- study.bin out 960 6 0:144"""
import bpy,sys,math,time
from pathlib import Path
import numpy as np
from mathutils import Vector
bpy.ops.wm.read_factory_settings(use_empty=True)
s=bpy.context.scene
args=sys.argv[sys.argv.index('--')+1:]
cache,dest,width,samples,selection=args[:5]
dest=Path(dest).resolve()
dest.mkdir(parents=True,exist_ok=True)
asset=Path(__file__).resolve().parents[1]/'assets/right.bin'
with open(asset,'rb') as h:
    n,k=np.fromfile(h,'<u4',2)
    v=np.fromfile(h,'<f4',n*10).reshape(-1,10)
    f=np.fromfile(h,'<u4',k*4).reshape(-1,4)
seq=np.memmap(cache,dtype='<f4',mode='r').reshape(-1,n,3)
s.render.engine='CYCLES'
s.cycles.samples=int(samples)
s.render.use_persistent_data=True
s.cycles.use_denoising=False
s.cycles.max_bounces=3
s.cycles.diffuse_bounces=1
s.cycles.glossy_bounces=1
s.cycles.sample_clamp_indirect=2.5
s.render.film_transparent=True
s.render.resolution_x=int(width)
s.render.resolution_y=int(width)*9//16
s.render.resolution_percentage=100
s.render.image_settings.color_mode='RGBA'
s.render.image_settings.file_format='PNG'
s.view_settings.view_transform='AgX'
s.view_settings.look='AgX - Medium High Contrast'
# Supply the actual, co-registered diffuse field to the external denoiser.
s.view_layers[0].use_pass_diffuse_color=True
s.use_nodes=True
tree=s.node_tree
source=next(n for n in tree.nodes if n.type=='R_LAYERS')
aux=tree.nodes.new('CompositorNodeOutputFile')
aux.format.file_format='PNG'
aux.format.color_mode='RGB'
aux.base_path=str(dest/'albedo')
aux.file_slots[0].path='####'
tree.links.new(source.outputs['DiffCol'],aux.inputs[0])
s.world=bpy.data.worlds.new('Studio')
s.world.color=(.139,.145,.18)
def obj(name,data):
    o=bpy.data.objects.new(name,data)
    s.collection.objects.link(o)
    return o
m=bpy.data.meshes.new('Skin')
m.from_pydata((v[:,:3]*.01).tolist(),[],f.tolist())
m.update()
o=obj('Forearm',m)
o.modifiers.new('Limit surface','SUBSURF').render_levels=2
for p in m.polygons: p.use_smooth=True
for name,a in [('nail',v[:,8]),('flush',v[:,9])]:
    attr=m.attributes.new(name,'FLOAT','POINT')
    attr.data.foreach_set('value',np.array(a,order='C'))
attr=m.attributes.new('bind','FLOAT_VECTOR','POINT')
attr.data.foreach_set('vector',np.ascontiguousarray(v[:,:3]*.01).ravel())
mat=bpy.data.materials.new('Living skin')
m.materials.append(mat)
mat.use_nodes=True
N=mat.node_tree.nodes
L=mat.node_tree.links
p=N.get('Principled BSDF')
def plug(socket,value):
    if isinstance(value,bpy.types.NodeSocket): L.new(value,socket)
    else: socket.default_value=value
def new(name,**kw):
    a=N.new('ShaderNode'+name)
    for k,i in kw.items():plug(a.inputs[k],i)
    return a
def attribute(name,idx=2):
    a=new('Attribute');a.attribute_name=name
    return a.outputs[idx]
def mix(fac,a,b):
    x=new('MixRGB')
    for i,key in enumerate([fac,a,b]):plug(x.inputs[i],key)
    return x.outputs[0]
def ramp(v,a,b):
    r=new('MapRange',Value=v)
    r.inputs[1].default_value=a;r.inputs[2].default_value=b
    return r.outputs[0]
coord=attribute('bind',1)
def noise(size,detail):
    return new('TexNoise',Vector=coord,Scale=size,Detail=detail,Roughness=.62).outputs[0]
# Paired material charts. Normals in the rest pose select a chart even after
# the wrist and forearm have rotated through to the opposite side.
raw=np.load(asset.parent/'skin.npz')
side=np.array([a.normal.z for a in m.vertices])
attr=m.attributes.new('side','FLOAT','POINT')
attr.data.foreach_set('value',np.clip(side*1.65+.5,0,1).astype('f'))
side=attribute('side')
uv=new('VectorMath');uv.operation='MULTIPLY_ADD'
plug(uv.inputs[0],coord);plug(uv.inputs[1],(.625,1/4.8,0));plug(uv.inputs[2],(.375,2.70/4.8,0))
def layer(name):
    pixels=raw[name]
    im=bpy.data.images.new(name,width=pixels.shape[1],height=pixels.shape[0],alpha=True,float_buffer=False)
    im.colorspace_settings.name='Non-Color'
    im.alpha_mode='CHANNEL_PACKED'
    im.pixels.foreach_set((pixels.astype('f')/255).ravel())
    im.update()
    node=new('TexImage',Vector=uv.outputs[0]);node.image=im;node.extension='EXTEND'
    return node.outputs
back=layer('back');palm=layer('palm')
color=mix(side,back[0],palm[0])
height=mix(side,back[1],palm[1])
tone=mix(.075,color,mix(noise(25,3),(.41,.245,.144,1),(.53,.153,.086,1)))
plug(p.inputs['Base Color'],tone)
plug(p.inputs['Roughness'],mix(noise(46,3),(.285,)*4,(.63,)*4))
plug(p.inputs['Subsurface Weight'],.24)
plug(p.inputs['Subsurface Scale'],.013)
plug(p.inputs['Specular IOR Level'],.31)
detail=new('Bump',Strength=.47,Distance=.0018,Height=noise(193,3))
bump=new('Bump',Strength=.78,Distance=.029,Height=height,Normal=detail.outputs[0])
plug(p.inputs['Normal'],bump.outputs[0])
sys.path.insert(0,str(Path(__file__).resolve().parent))
from plates import bind_plates
update_plates=bind_plates(o,s)
def point(o,target):
    o.rotation_euler=(Vector(target)-o.location).to_track_quat('-Z','Y').to_euler()
def light(location,power,size,color):
    d=bpy.data.lights.new('Softbox','AREA')
    d.energy=power;d.shape='DISK';d.size=size;d.color=color
    l=obj('Softbox',d);l.location=location;point(l,(0,.7,0))
light((-3.4,1.1,-1.44),268,1.68,(1,.86,.78))
light((2.4,.2,2.4),151,2.5,(1,.83,.70))
light((2,-3,-1),58,3.6,(.69,.84,1.))
light((1.7,3.6,-3.7),61,2.25,(.91,.94,1.))
cam=obj('Lens',bpy.data.cameras.new('Lens'));s.camera=cam
cam.data.type='ORTHO'
reference='--reference' in args[5:]
cam.data.ortho_scale=3.94 if reference else 3.86
target=(0,.34,.08)
cam.location=(1.6,.62,-6) if reference else (1.47,1.52,-6)
point(cam,target)
cam.rotation_mode='QUATERNION'
from mathutils import Quaternion
cam.rotation_quaternion=cam.rotation_quaternion@Quaternion((0,0,1),math.radians(2 if reference else 20))
# CSV contains barrel centre after COM offset, and the simulated axis.
rodfile=Path(cache).with_suffix('.csv')
if rodfile.exists():
    rodseq=np.loadtxt(rodfile,delimiter=',')
    pivot=obj('Free rod',None)
    pivot.rotation_mode='QUATERNION'
    def metal(name,color,metalness,rough):
        a=bpy.data.materials.new(name)
        a.use_nodes=True
        p=a.node_tree.nodes.get('Principled BSDF')
        p.inputs['Base Color'].default_value=(*color,1.)
        p.inputs['Metallic'].default_value=metalness
        p.inputs['Roughness'].default_value=rough
        return a
    carbon=metal('Graphite',(.018,.033,.053),.58,.28)
    silver=metal('Steel',(.63,.71,.77),.92,.21)
    orange=metal('Persimmon',(.91,.105,.013),.28,.22)
    def band(z,h,r,mat,top=None):
        bpy.ops.mesh.primitive_cone_add(vertices=48,radius1=r*.01,radius2=(top if top is not None else r)*.01,depth=h*.01,location=(0,0,z*.01))
        o=bpy.context.object;o.parent=pivot;o.data.materials.append(mat)
        mod=o.modifiers.new('Machined edge','BEVEL');mod.width=.0017;mod.segments=3
        for p in o.data.polygons:p.use_smooth=len(p.vertices)==4
    band(0,137,5,carbon)
    band(4,1.15,5.09,orange)
    band(1.6,.35,5.09,silver)
    band(6.4,.35,5.09,silver)
    band(-67,12,5,orange)
    band(-73.4,1.2,4.4,silver)
    band(69.5,9.,5,silver,.84)
    band(57,17,5.03,carbon)
    for x in [45,48,64,-60,-58,-29,29]:
        band(x,1.25 if x in (45,-60) else .55,5.11,silver)
    for x in range(50,64,2):band(x,.5,5.1,carbon)
    light((-1.8,1.85,3.9),156,3.2,(.81,.89,1.))
    cam.data.ortho_scale=3.69
    cam.rotation_mode="XYZ"
    cam.location=(3.1,2.46,5.35)
    point(cam,(.08,.76,.42))
    cam.rotation_mode='QUATERNION'
    cam.rotation_quaternion=cam.rotation_quaternion@Quaternion((0,0,1),math.radians(-40))

def exposure(vector,roll):
    from mathutils import Matrix
    e=Vector(vector).normalized()
    x=Vector((0.,1.,0.))
    x=(x-e*e.dot(x)).normalized()
    y=e.cross(x)
    cam.rotation_quaternion=Matrix((x,y,e)).transposed().to_quaternion() @ Quaternion((0,0,1),math.radians(roll))
    cam.location=e*6+Vector((.15,.70,.25))
    cam.data.ortho_scale=3.29
if rodfile.exists():
    exposure((.47,-.34,1.),-17)
    cam.data.ortho_scale=3.89
    cam.location+=Vector((.06,.10,.16))

def indices(value):
    for part in value.split(','):
        if ':' in part:yield from range(*map(int,part.split(':')))
        else:yield int(part)
save_scene=('--blend' in args[5:])
if save_scene:
    actors=[bpy.data.objects['Forearm'], bpy.data.objects['Nail plates']]
    samples_by_actor=[[],[]]
    shots=list(indices(selection))
    if shots!=list(range(len(seq))):
        raise ValueError('The scene archive requires the complete shot.')
for i in indices(selection):
    s.frame_set(i)
    if '--angles' in args:
        exposure([(.79,-.34,.95),(-.55,.11,1),(.26,-.79,.87),(.22,.89,.93),(.06,-.15,1)][i%5],-9)
    if rodfile.exists():
        pivot.location=rodseq[i,:3]*.01
        pivot.rotation_quaternion=Vector((0,0,1)).rotation_difference(Vector(rodseq[i,3:]))
    m.vertices.foreach_set('co',np.ascontiguousarray(seq[i]*.01).ravel())
    m.update()
    update_plates(rodseq[i] if rodfile.exists() else None)
    if save_scene:
        for actor,tracks in zip(actors,samples_by_actor):
            xyz=np.empty(len(actor.data.vertices)*3,'f')
            actor.data.vertices.foreach_get('co',xyz)
            tracks.append(xyz)
        if rodfile.exists():
            if i:
                if pivot.rotation_quaternion.dot(previous)<0:
                    pivot.rotation_quaternion.negate()
            previous=pivot.rotation_quaternion.copy()
            for channel in ['location','rotation_quaternion']:
                pivot.keyframe_insert(data_path=channel,frame=i+1)
    else:
        s.render.filepath=str(dest/('%04d.png'%i))
        bpy.ops.render.render(write_still=True)

if save_scene:
    def linear(datablock):
        for curve in datablock.animation_data.action.fcurves:
            for point in curve.keyframe_points:point.interpolation='LINEAR'
    for actor,tracks in zip(actors,samples_by_actor):
        actor.data.vertices.foreach_set('co',tracks[0])
        actor.shape_key_add(name='Basis',from_mix=False)
        keys=actor.data.shape_keys
        keys.use_relative=True
        for i,xyz in enumerate(tracks[1:],1):
            key=actor.shape_key_add(name=f'Sample {i+1:03d}',from_mix=False)
            key.interpolation='KEY_LINEAR'
            key.data.foreach_set('co',xyz)
            # Cardinal hat functions reproduce exact samples at integer frames.
            for frame,value in [(i,0.),(i+1,1.),(i+2,0.)]:
                key.value=value
                key.keyframe_insert(data_path='value',frame=frame)
        linear(keys)
    if rodfile.exists():linear(pivot)
    for name in ['back','palm']:
        im=bpy.data.images[name]
        im.pack()
        assert im.packed_file is not None
    s.frame_start=1
    s.frame_end=len(seq)
    s.render.fps=24
    s.frame_set(1)
    s.render.filepath='//renders/'
    aux.base_path='//renders/albedo/'
    aux.mute=True
    s.cycles.samples=64
    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type=='VIEW_3D':
                space=area.spaces.active
                space.overlay.show_overlays=False
                space.region_3d.view_perspective='CAMERA'
                space.shading.color_type='SINGLE'
                space.shading.single_color=(.69,.48,.36)
    bpy.ops.wm.save_as_mainfile(filepath=str(dest/(Path(cache).stem+'.blend')),compress=True)
