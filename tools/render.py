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
s.world=bpy.data.worlds.new('Studio')
s.world.color=(.22,.23,.28)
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
nail=ramp(attribute('nail'),.34,.54)
flush=attribute('flush')
tone=mix(ramp(noise(13,5),.22,.78),(.43,.184,.114,1),(.54,.239,.147,1))
tone=mix(flush,tone,(.53,.173,.126,1))
tone=mix(nail,tone,(.64,.303,.246,1))
# Fine joint folds follow rest coordinates, including through pronation.
sep=new('SeparateXYZ',Vector=coord)
xx,yy,zz=sep.outputs[:3]
def mathnode(op,a,b):
    v=new('Math');v.operation=op
    plug(v.inputs[0],a);plug(v.inputs[1],b)
    return v.outputs[0]
add=lambda a,b:mathnode("ADD",a,b)
mul=lambda a,b:mathnode("MULTIPLY",a,b)
wave=add(mul(yy,352),mul(noise(14,3),11))
mask=np.zeros(len(v))
for d,pairs in enumerate([[58,83],[92,137,161],[96,145,171],[92,136,162],[84,119,140]]):
    for c in pairs:
        mask+=v[:,3+d]*np.exp(-((v[:,1]-c)/6)**2)
mask+=.62*np.exp(-((v[:,1]+3)/10)**2)
m.attributes.new('fold','FLOAT','POINT').data.foreach_set('value',mask.astype('f4'))
folds=mul(attribute('fold'),ramp(mathnode('SINE',wave,0),.14,.97))
tone=mix(mul(folds,.38),tone,(.26,.079,.047,1))
plug(p.inputs['Base Color'],tone)
plug(p.inputs['Roughness'],mix(nail,mix(noise(28,3),(.38,)*4,(.59,)*4),(.28,)*4))
plug(p.inputs['Subsurface Weight'],.15)
plug(p.inputs['Subsurface Scale'],.024)
plug(p.inputs['Specular IOR Level'],.34)
bump=new('Bump',Strength=.42,Distance=.0011,Height=add(noise(160,3),mul(-.80,folds)))
plug(p.inputs['Normal'],bump.outputs[0])
def point(o,target):
    o.rotation_euler=(Vector(target)-o.location).to_track_quat('-Z','Y').to_euler()
def light(location,power,size,color):
    d=bpy.data.lights.new('Softbox','AREA')
    d.energy=power;d.shape='DISK';d.size=size;d.color=color
    l=obj('Softbox',d);l.location=location;point(l,(0,.7,0))
light((-2,2,-3.8),200,3.6,(1,.84,.73))
light((2.4,.2,2.4),290,2.4,(1,.72,.54))
light((2,-3,-1),110,2.6,(.65,.78,1.))
cam=obj('Lens',bpy.data.cameras.new('Lens'));s.camera=cam
cam.data.type='ORTHO'
cam.data.ortho_scale=3.94
target=(0,.34,.08)
cam.location=(1.6,.62,-6)
point(cam,target)
cam.rotation_mode='QUATERNION'
from mathutils import Quaternion
cam.rotation_quaternion=cam.rotation_quaternion@Quaternion((0,0,1),math.radians(2))
# A marked pen uses the centre and axis integrated by the free-body solver.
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
    band(-67,12,5,orange)
    band(-73.4,1.2,4.4,silver)
    band(69.5,9.,5,silver,.84)
    band(57,17,5.03,carbon)
    for x in [45,48,64,-60,-58,-29,29]:
        band(x,1.25 if x in (45,-60) else .55,5.11,silver)
    for x in range(50,64,2):band(x,.5,5.1,carbon)
    light((-1.8,1.85,3.9),175,3.2,(.81,.89,1.))
    cam.data.ortho_scale=3.46
    cam.rotation_mode="XYZ"
    cam.location=(3.1,1.8,5.6)
    point(cam,(.08,.76,.42))
    cam.rotation_mode='QUATERNION'
    cam.rotation_quaternion=cam.rotation_quaternion@Quaternion((0,0,1),math.radians(-32))

def indices(value):
    for part in value.split(','):
        if ':' in part:yield from range(*map(int,part.split(':')))
        else:yield int(part)
for i in indices(selection):
    s.frame_set(i)
    if rodfile.exists():
        pivot.location=rodseq[i,:3]*.01
        pivot.rotation_quaternion=Vector((0,0,1)).rotation_difference(Vector(rodseq[i,3:]))
    m.vertices.foreach_set('co',np.ascontiguousarray(seq[i]*.01).ravel())
    m.update()
    s.render.filepath=str(dest/('%04d.png'%i))
    bpy.ops.render.render(write_still=True)
