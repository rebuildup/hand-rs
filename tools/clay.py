"""Render untextured geometry and its exact projected coverage with EGL."""
import argparse
import subprocess
from pathlib import Path
import numpy as np
import moderngl as gl
from PIL import Image

parser=argparse.ArgumentParser()
parser.add_argument('path',type=Path)
parser.add_argument('output')
parser.add_argument('--size',type=int,default=800)
parser.add_argument('--span',type=float,default=233.)
parser.add_argument('--frame',type=int,default=0)
parser.add_argument('--fps',type=int,default=30)
parser.add_argument('--view',type=float,default=0.)
parser.add_argument('--mask',action='store_true')
parser.add_argument('--close',action='store_true')
args=parser.parse_args()
q=np.fromfile(args.path.with_suffix('.top'),'<u4').reshape(-1,4)
n=int(q.max())+1
p=np.memmap(args.path.with_suffix('.fine'),'<f4','r').reshape(-1,n,3)
pen=args.path.with_suffix('.csv')
rod=np.loadtxt(pen,delimiter=',') if pen.exists() else None
height=args.size
width=height if args.mask else 2*height
ctx=gl.create_standalone_context(backend='egl')
vs="""#version 330
in vec3 p,n;
uniform mat3 view;uniform vec3 center;uniform float span;
out vec3 N;
void main(){vec3 t=view*(p-center);gl_Position=vec4(t.xy*2./span,-t.z/300.,1.);N=view*normalize(n);}
"""
fs="""#version 330
in vec3 N;uniform float tone;
layout(location=0) out vec4 surface;
layout(location=1) out vec4 normal;
void main(){
 vec3 n=normalize(N);if(n.z<0.)n=-n;
 surface=vec4(vec3(tone),tone<.3?.62:.23);normal=vec4(n,1.);
}"""
prog=ctx.program(vertex_shader=vs,fragment_shader=fs)
def make(n,q):
    b=ctx.buffer(reserve=n*24)
    faces=q[:,[0,1,2,2,3,0]].astype('u4')
    vao=ctx.vertex_array(prog,[(b,'3f 3f','p','n')],ctx.buffer(faces.tobytes()))
    def draw(v,tone):
        a,c,d,e=v[q].transpose(1,0,2)
        normal=np.cross(d-a,e-c)
        z=np.stack([sum(np.bincount(i,weights=w,minlength=n) for i in q.T) for w in normal.T],axis=1)
        b.write(np.column_stack((v,z)).astype('f').tobytes())
        prog['tone']=tone
        if tone<.2:
            vao.render(vertices=24*N)
            prog["tone"]=.34
            vao.render(first=24*N,vertices=24*N)
        else:vao.render()
    return draw
hand=make(n,q)
rings=[(-74,.1),(-67,4.85),(-66,5),(0,5),(.1,4.96),(.3,5),(71,5),(73,4.6),(74,.05)]
N=48
ij=np.array([[i*N+j,i*N+(j+1)%N,(i+1)*N+(j+1)%N,(i+1)*N+j] for i in range(len(rings)-1) for j in range(N)])
barrel=make(N*len(rings),ij)
W=H=height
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
in vec2 uv;out vec4 color;uniform int mask;
uniform sampler2D alb,nrm,dep;
uniform float span,aspect;
void main(){
 vec4 n4=texture(nrm,uv);vec3 n=n4.xyz;
 if(mask>0){color=vec4(vec3(n4.w>.5?0.:1.),1.);return;}vec2 v=uv-.5;v.x*=aspect;
 if(n4.w<.5){color=vec4(vec3(.07)+vec3(.13)*exp(-dot(v,v)*2.85),1.);return;}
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
 color=vec4(vec3(pow(clamp(dot(outp,vec3(.21,.72,.07)),0.,1.),.4545)),1.);
}""")
for i,k in enumerate(['alb','nrm','dep']):post[k]=i
quad=ctx.vertex_array(post,[])
screen=ctx.simple_framebuffer((width,H))
def draw(i):
    target.use();ctx.viewport=(0,0,W,H);target.clear();ctx.enable(gl.DEPTH_TEST)
    if rod is not None:
        f=np.array([.68,-.51,.52]);f/=np.linalg.norm(f)
        u=np.cross(f,[1.,0.,0.]);u/=np.linalg.norm(u)
        a=np.cross(u,f)
        r=.68
        right=a*np.cos(r)-u*np.sin(r)
        up=a*np.sin(r)+u*np.cos(r)
        center=(22.,93.,41.)
    else:
        right=np.array([1.,0.,0.])
        up=np.array([0.,1.,0.])
        center=(11.,88.,10.)
    front=np.cross(right,up);front/=np.linalg.norm(front)
    right/=np.linalg.norm(right)
    rad=args.view
    right,front=right*np.cos(rad)-front*np.sin(rad),front*np.cos(rad)+right*np.sin(rad)
    view=np.stack([right,np.cross(front,right),front])
    if args.path.name=="thumb":center=(25.,57.,21.)
    if args.close:center=(14.,133.,23.)
    prog['center']=center;prog['view'].write(view.T.astype('f').tobytes())
    prog['span']=post['span']=args.span;post['aspect']=1.
    hand(p[i],.62)
    if rod is not None:
        x,u=rod[i,:3],rod[i,3:]
        v=np.cross(u,[0,0,1]);v/=np.linalg.norm(v)
        w=np.cross(u,v)
        a=np.arange(N)[:,None]*2*np.pi/N
        barrel(np.vstack([x+y*u+r*(np.cos(a)*v+np.sin(a)*w) for y,r in rings]),.085)
    screen.use();ctx.disable(gl.DEPTH_TEST)
    for j in range(width//W):
        ctx.viewport=(j*W,0,W,H)
        post['mask']=int(j>0 or args.mask)
        quad.render(vertices=3)
    return screen.read(components=3,alignment=1)
if args.output.endswith('.png'):
    Image.frombytes('RGB',(width,H),draw(args.frame),'raw','RGB',0,-1).save(args.output)
else:
    with subprocess.Popen(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{width}x{height}','-r',str(args.fps),'-i','-','-vf','vflip','-c:v','libx264','-crf','14','-threads','3','-pix_fmt','yuv420p','-movflags','+faststart',args.output],stdin=subprocess.PIPE) as pipe:
        for i in range(len(p)):pipe.stdin.write(draw(i))
        pipe.stdin.close()
        if pipe.wait():raise RuntimeError("FFmpeg")
