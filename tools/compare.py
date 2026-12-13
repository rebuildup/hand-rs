"""Render the three synchronized tissue layers. Requires NumPy, SciPy, ModernGL/EGL,
Pillow (PNG output), FFmpeg (movie). Call with the directory of study.bin & atlas.bin."""
import ast
import argparse
import subprocess
from pathlib import Path
import moderngl as gl
import numpy as np
import scipy.sparse as sp
from PIL import Image

parser=argparse.ArgumentParser()
parser.add_argument('cache',type=Path)
parser.add_argument('output')
parser.add_argument('--frame',type=int,default=12)
parser.add_argument('--roll',type=float,default=3.42)
parser.add_argument('--height',type=int,default=1080)
parser.add_argument('--scale',type=int,default=1)
parser.add_argument('--arm',action='store_true')
parser.add_argument('--span',type=float,default=309.)
args=parser.parse_args()
root=Path(__file__).resolve().parents[1]/'assets'
with open(root/'atlas.bin','rb') as stream:
    n,triangle_count,nb=np.fromfile(stream,'<u4',3).astype(int)
    mat=np.fromfile(stream,'<f4',16*n).reshape(-1,16)
    tri=np.fromfile(stream,'<u4').reshape(-1,3)
with open(root/'right.bin','rb') as stream:
    nv,nq=np.fromfile(stream,'<u4',2).astype(int)
    skin=np.fromfile(stream,'<f4',10*nv).reshape(-1,10)
    faces=np.fromfile(stream,'<u4').reshape(-1,4)
internal=np.memmap(args.cache/'atlas.bin','<f4','r').reshape(-1,n,3)
shell=np.memmap(args.cache/'study.bin','<f4','r').reshape(-1,nv,3)
assert len(shell)==len(internal)==144

# Catmull-Clark subdivision stencils for the closed quad mesh.
def subdivide(f,n):
    m=len(f)
    adj=sp.csr_matrix((np.ones(f.size),(f.ravel(),np.roll(f,-1,axis=1).ravel())),shape=(n,n))
    deg=np.asarray(adj.sum(axis=1)).ravel()
    center=sp.csr_matrix((np.full(f.size,.25),(np.repeat(np.arange(m),4),f.ravel())),shape=(m,n))
    old=sp.diags(1-2/deg)+sp.diags(1/deg**2)@(adj+4*center.T@center)
    pairs=np.stack([f.ravel(),np.roll(f,-1,axis=1).ravel()],axis=1)
    edges,idx=np.unique(np.sort(pairs,axis=1),axis=0,return_inverse=True)
    idx=idx.flatten()
    stencil=sp.csr_matrix((np.full(f.size,.25),(idx,np.repeat(np.arange(m),4))),shape=(len(edges),m))@center
    stencil+=sp.csr_matrix((np.full(edges.size,.25),(np.repeat(np.arange(len(edges)),2),edges.ravel())),shape=(len(edges),n))
    h=idx.reshape(-1,4)+n+m
    new=np.stack((f,h,np.tile((n+np.arange(m))[:,None],4),np.roll(h,1,axis=1)),axis=-1).reshape(-1,4)
    return sp.vstack([old,center,stencil]).tocsr().astype('f'),new
sub,quads=subdivide(faces,nv)
facets=quads[:,[0,1,2,2,3,0]].reshape(-1,3).astype('u4')
def normals(p,f):
    a,b,c=p[f].transpose(1,0,2)
    v=np.cross(b-a,c-a)
    return np.stack([sum(np.bincount(j,weights=w,minlength=len(p)) for j in f.T) for w in v.T],axis=1).astype('f')
rn=normals(skin[:,:3],faces[:,:3])
side=np.clip(.5+rn[:,2]*1.65/np.maximum(.00001,np.linalg.norm(rn,axis=1)),0,1)
skin_mat=sub@np.column_stack((skin[:,:3],np.full(nv,6.),side,skin[:,8]))
inside_mat=np.column_stack((mat[:,:3],mat[:,11:13],np.zeros(n)))

ctx=gl.create_standalone_context(backend='egl')
h=args.height;w=(h*16//18)*2
if args.arm:w=int(h*1.48)//2*2
S=args.scale
W,H=w*S,h*S
vs="""#version 330
in vec3 p,n,ref,kind;uniform float angle,span,xShift,aspect;out vec3 N,R,M;
vec3 rot(vec3 v){float c=cos(angle),s=sin(angle);return vec3(c*v.x+s*v.z,v.y,c*v.z-s*v.x);}
void main(){
 vec3 t=rot(p-vec3(7.,0.,5.));
 gl_Position=vec4((t.x*2./span)/aspect+xShift,(t.y-211.)*2./span+1.,-t.z/300.,1);
 N=rot(normalize(n));R=ref;M=kind;
}"""
fs="""#version 330
in vec3 N,R,M;
uniform sampler2D skin0,skin1;
layout(location=0) out vec4 surface;
layout(location=1) out vec4 normal;
float nail,edge,moon;
void plate(vec3 origin,vec3 u,vec3 w,vec2 rad){
 vec3 v=R-origin;u=normalize(u);vec3 h=normalize(cross(w,u));w=normalize(cross(u,h));
 if(dot(v,w)<2.7)return;
 float x=abs(dot(v,h))/rad.x,y=dot(v,u)/rad.y;
 float d=min(.94-x,min(.93-y-.38*pow(x,4.),.97+y-.47*x*x));
 float inside=smoothstep(-.065,.065,d);
 nail=max(nail,inside);edge=max(edge,inside*smoothstep(.74,.87,y+.35*pow(x,4.)));
 moon=max(moon,inside*(1.-smoothstep(-.92,-.54,y-.36*x*x)));
}
void main(){
 vec3 n=normalize(N); if(n.z<0.)n=-n;
 float grain=fract(sin(dot(floor(R*4.),vec3(17.3,19.7,51.8)))*41619.);
 float k=M.x;
 vec3 base=vec3(.73,.585,.405)*(.90+.1*grain);
 float rough=.36;
 if(k>5.5){
    vec2 uv=(R.xy+vec2(60.,270.))/vec2(160.,480.);
    vec4 skin=mix(texture(skin0,uv),texture(skin1,uv),M.y);
    nail=0.;edge=0.;moon=0.;
    if(R.y>74.){ PLATES_HERE }
    base=mix(skin.rgb,vec3(.49,.184,.161)+vec3(.08,.09,.07)*moon+vec3(.13,.22,.16)*edge,nail);
    n=normalize(n-vec3(dFdx(skin.a),dFdy(skin.a),0.)*1.35);
    rough=.19+.37*nail;
 }else if(k>.5){
    float fiber=.5+.5*sin(R.x*12.+R.z*8.+.8*sin(R.y*.6)+.55*grain);
    vec3 muscle=mix(vec3(.32,.042,.021),vec3(.58,.105,.053),.45+.34*fiber+.20*sin(R.x*1.3+R.z));
    if(k>3.5)muscle*=vec3(1.24,1.25,1.12);
    base=mix(muscle,vec3(.76,.70,.62)*(.87+.13*fiber),M.y);
    rough=.46;
 }
 surface=vec4(base,rough);
 normal=vec4(n,1.);
}"""
sites=ast.literal_eval(Path('tools/plates.py').read_text().split('site=')[1].split('def bind_plates')[0].strip())
fs=fs.replace('PLATES_HERE',' '.join(f'plate(vec3{a},vec3{b},vec3{c},vec2({width},{height}));' for a,b,c,width,height in sites))
if args.arm:
    args.span=310.
    vs=vs.replace('(t.x*2./span)/aspect+xShift,(t.y-211.)*2./span+1.', '(t.y+17.)*2./(span*aspect),-t.x*2./span+xShift')
prog=ctx.program(vertex_shader=vs,fragment_shader=fs)
texs=[]
charts=np.load(root/'skin.npz')
for i,key in enumerate(['back','palm']):
    im=charts[key]
    tex=ctx.texture((im.shape[1],im.shape[0]),4,im.astype('u1').tobytes())
    tex.build_mipmaps();tex.use(4+i);texs.append(tex)
    prog['skin'+str(i)]=4+i
def model(attrs,f):
    b=ctx.buffer(reserve=len(attrs)*6*4)
    m=ctx.buffer(attrs.astype('f').tobytes())
    return b,ctx.vertex_array(prog,[(b,'3f 3f','p','n'),(m,'3f 3f','ref','kind')],ctx.buffer(f.astype('u4').tobytes()))
a,inside=model(inside_mat,tri)
b,outside=model(skin_mat,facets)
textures=[ctx.texture((W,H),4,dtype='f1'),ctx.texture((W,H),4,dtype='f2'),ctx.depth_texture((W,H))]
textures[2].compare_func=''
for i,tex in enumerate(textures):
    tex.repeat_x=tex.repeat_y=False
    tex.filter=(gl.NEAREST,gl.NEAREST)
    tex.use(i)
target=ctx.framebuffer(textures[:2],textures[2])
post=ctx.program(vertex_shader="""#version 330
out vec2 uv;void main(){vec2 p=vec2(gl_VertexID==1?2:0,gl_VertexID==2?2:0);uv=p;gl_Position=vec4(p*2.-1.,0,1);}""",
fragment_shader="""#version 330
in vec2 uv;out vec4 color;
uniform sampler2D alb,nrm,dep;
uniform float span,aspect;
void main(){
 vec4 n4=texture(nrm,uv);vec3 n=n4.xyz;
 vec2 v=uv-.5;v.x*=aspect;
 if(n4.w<.5){color=vec4(vec3(.038,.052,.073)+vec3(.075,.085,.096)*exp(-dot(v,v)*2.85),1.);return;}
 float d=texture(dep,uv).r;
 vec4 a=texture(alb,uv);
 float occ=0.;
 const int count=32;
 vec2 dir=vec2(1,0);
 for(int i=0;i<count;i++){
   float r=.53+16.*pow(float(i)/float(count),1.58);
   vec2 delta=r*dir;
   dir=mat2(-.737369,.67549,-.67549,-.737369)*dir;
   float dz=(d-texture(dep,uv+delta/vec2(aspect,1.)/span).r)*600.;
   vec3 to=vec3(delta,dz);
   occ+=max(dot(n,normalize(to))-.12,0.)*smoothstep(0.,1.,1.-length(to)/38.);
 }
 float ao=exp(-4.35*occ/float(count));
 vec3 l=normalize(vec3(-.67,.75,.49)),r=normalize(vec3(1.,.54,.21));
 float wrap=max(.0,dot(l,n)*.82+.18);
 float edge=max(0.,dot(r,n));
 vec3 base=a.rgb*(vec3(.22,.236,.264)+vec3(1.14,1.06,.97)*wrap+vec3(.44,.55,.74)*edge);
 float spec=pow(max(0.,dot(n,normalize(l+vec3(0,0,1)))),29.);
 float rim=pow(1.-clamp(n.z,0.,1.),3.);
 vec3 outp=(base+spec*a.a*.48+rim*vec3(.17,.205,.22))*ao;
 color=vec4(pow(clamp(outp,0.,1.),vec3(.4545)),1.);
}""")
for i,k in enumerate(['alb','nrm','dep']):post[k]=i
quad=ctx.vertex_array(post,[])
screen=ctx.simple_framebuffer((W,H))
def draw(i,angle):
    target.use();target.clear();ctx.enable(gl.DEPTH_TEST)
    prog['angle']=angle
    for q in (prog,post):
        q['aspect']=W/H;q['span']=args.span
    v=internal[i]
    a.write(np.column_stack((v,normals(v,tri))).astype('f').tobytes())
    off=0.
    if args.arm:
        xx=np.cos(angle)*(shell[i,:,0]-7)+np.sin(angle)*(shell[i,:,2]-5)
        off=(xx.min()+xx.max())/args.span
    for j,total in enumerate([nb,triangle_count]):
        if args.arm and not j:continue
        prog['xShift']=.5+off if args.arm else (j-1)*2/3
        inside.render(vertices=int(total*3))
    p=sub@shell[i]
    b.write(np.column_stack((p,normals(p,facets))).astype('f').tobytes())
    prog['xShift']=-.5+off if args.arm else 2/3
    outside.render()
    screen.use();ctx.disable(gl.DEPTH_TEST);quad.render(vertices=3)
    return screen.read(components=3,alignment=1)
if args.output.endswith('.png'):
    im=Image.frombytes('RGB',(W,H),draw(args.frame,args.roll),'raw','RGB',0,-1)
    im.resize((w,h),Image.Resampling.LANCZOS).save(args.output)
else:
    with subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W}x{H}','-r','24','-i','-','-vf',f'vflip,scale={w}:{h}:flags=lanczos','-c:v','libx264','-threads','3','-crf','15','-pix_fmt','yuv420p','-movflags','+faststart',args.output],stdin=subprocess.PIPE) as pipe:
        for i in range(len(shell)):
            t=np.clip((i-72.)/67.,0.,1.)
            camera=args.roll-.22*np.sin(i/30.)+2.98*t*t*(3.-2.*t)
            if args.arm:
                t=np.clip((i-19.)/94.,0.,1.)
                camera=.19-.27*np.sin(i/29.)+3.15*t*t*(3.-2.*t)
            pipe.stdin.write(draw(i,camera))
        pipe.stdin.close()
        if pipe.wait():raise RuntimeError("FFmpeg error")
