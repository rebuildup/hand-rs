"""Offline rendering for the Rust fingertip studies. Requires EGL and FFmpeg."""
import sys, math, subprocess
from pathlib import Path
import numpy as np
from PIL import Image
import moderngl as gl

folder=Path(sys.argv[1])
dest=Path(sys.argv[2])
names=sys.argv[3:]
draft=dest.suffix=='.jpg'
W,H=((480,300) if draft else (1152,720))
ctx=gl.create_standalone_context(backend='egl')
ctx.enable(gl.DEPTH_TEST)
vs="""#version 330
uniform mat3 rot;
uniform vec3 center;
uniform vec2 span;
uniform int passId;
in vec3 p,n;
in float tint;
out vec3 normal,shadow,pos;
flat out vec3 albedo;
void main(){
    int c=int(tint);
    albedo=tint<0.?vec3(.86,.827,.756):vec3((c>>16)&255,(c>>8)&255,c&255)/255.;
    pos=p;
    normal=n;
    vec3 u=p-center;
    vec3 screen=rot*u;
    vec3 s=vec3((u.xy+vec2(.49,-.38)*u.z)/span.x*1.38,-u.z/350.);
    shadow=.5+.5*s;
    gl_Position=vec4(passId==1?s:vec3(screen.xy*2./span,-screen.z/550.),1.);
}"""
fs="""#version 330
in vec3 normal,shadow,pos;
flat in vec3 albedo;
uniform sampler2D depth;
uniform int passId;
uniform mat3 rot;
out vec4 color;
void main(){
    if(passId==1){color=vec4(0.);return;}
    vec3 norm=length(normal)<.001?normalize(cross(dFdx(pos),dFdy(pos))):normalize(normal);
    vec3 eye=transpose(rot)*vec3(0.,0.,1.);
    if(dot(norm,eye)<0.)norm=-norm;
    vec3 key=normalize(vec3(-.49,.38,1.));
    vec2 offset=vec2(.00062,0.);
    float vis=0.;
    for(int i=0;i<12;i++){
        vec2 ray=shadow.xy+offset*(.6+.91*float(i));
        vis+=smoothstep(-.002,.002,texture(depth,ray).r-shadow.z+.0016);
        offset=mat2(-.7374,.6755,-.6755,-.7374)*offset;
    }
    vis/=12.;
    float diffuse=max(dot(norm,key),0.);
    float side=max(0.,dot(norm,normalize(vec3(1.,.4,.2))));
    float front=max(0.,dot(norm,normalize(vec3(.25,-1.,.22))));
    vec3 col=albedo*albedo*(.14+.08*norm.z+(.12+.77*vis)*diffuse+vec3(.23,.27,.34)*side+.15*front);
    col+=.038*pow(max(0.,dot(norm,normalize(key+eye))),33.)*vis;
    color=vec4(sqrt(max(col,vec3(0.))),1.);
}"""
prog=ctx.program(vertex_shader=vs,fragment_shader=fs)
depth=ctx.depth_texture((1536,1536));depth.compare_func='';depth.repeat_x=False;depth.repeat_y=False
light=ctx.framebuffer(depth_attachment=depth)
screen=ctx.simple_framebuffer((W,H),samples=2 if draft else 4)
out=ctx.simple_framebuffer((W,H))
dummy=ctx.texture((1,1),1)
def geo(count,index=None):
    buf=ctx.buffer(reserve=count*28,dynamic=True)
    return buf,ctx.vertex_array(prog,[(buf,'3f 3f 1f','p','n','tint')],index)
def render(stem,slot):
    name=str(folder/stem)
    q=np.fromfile(name+'.top','<u4').reshape(-1,4)
    points=np.memmap(name+'.fine','<f4','r').reshape(-1,int(q.max())+1,3)
    props=np.fromfile(name+'.props','<f4')
    idx=ctx.buffer(q[:,[0,1,2,2,3,0]].tobytes())
    skin,hand=geo(points.shape[1],idx)
    stuff,objects=geo(150000)
    vertices=np.zeros((points.shape[1],7),'f');vertices[:,6]=-1
    ground=np.array([[x,y,-21.,0,0,1,0x34383c] for x,y in [(-600,-600),(600,-600),(600,600),(-600,-600),(600,600),(-600,600)]],'f')
    if not draft:
        pipe=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-s',f'{W}x{H}','-pix_fmt','rgb24','-r',str((len(points)-1)/4),'-i','-','-c:v','libx264','-crf','15','-pix_fmt','yuv420p','-threads','3','-movflags','+faststart',str(dest/(stem+'-v9.mp4'))],stdin=subprocess.PIPE)
    cur=0
    show=[round((len(points)-1)*f) for f in [.18,.375,.78]]
    for i,p in enumerate(points):
        x,y,z,size,angle,tilt=map(float,props[cur:cur+6])
        count=int(props[cur+11])
        cur+=12
        tri=props[cur:cur+4*count].reshape(-1,4)
        cur+=4*count
        if draft and i not in show:continue
        a,b,c,d=p[q].transpose(1,0,2)
        normals=np.cross(c-a,d-b)
        vertices[:,:3]=p
        for k in range(3):
            vertices[:,3+k]=sum(np.bincount(col,normals[:,k],minlength=len(p)) for col in q.T)
        skin.write(vertices.tobytes())
        aux=np.zeros((count+6,7),'f')
        aux[:6]=ground
        if stem=='wave':aux[:6,2]=-120.
        if stem=='phone':aux[:6,2]=-9.5
        aux[6:,:3]=tri[:,:3];aux[6:,6]=tri[:,3]
        stuff.write(aux.tobytes())
        right=np.array([math.cos(angle),math.sin(angle),0])
        up=np.array([-math.sin(angle)*math.cos(tilt),math.cos(angle)*math.cos(tilt),math.sin(tilt)])
        prog['rot'].write(np.stack((right,up,np.cross(right,up))).T.astype('f').tobytes())
        prog['center']=(x,y,z);prog['span']=(size,size*H/W)
        for target in [light,screen]:
            target.use();target.clear(.13,.14,.16)
            prog['passId']=int(target==light)
            (dummy if target==light else depth).use(0)
            objects.render(vertices=len(aux))
            hand.render()
        ctx.copy_framebuffer(out,screen)
        image=Image.frombytes('RGB',(W,H),out.read(components=3),'raw','RGB',0,-1)
        if draft:sheet.paste(image,(W*show.index(i),H*slot))
        else:pipe.stdin.write(image.tobytes())
    if not draft:
        pipe.stdin.close()
        if pipe.wait():raise RuntimeError('encoder')
    for item in [skin,hand,idx,stuff,objects]:item.release()
    print(stem,flush=True)
if draft:sheet=Image.new('RGB',(W*3,H*len(names)))
for slot,stem in enumerate(names):render(stem,slot)
if draft:sheet.save(dest,quality=94)
