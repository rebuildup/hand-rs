"""Render the paired Rust bake using an orthographic camera and a soft shadow map."""
import sys, subprocess, math
import numpy as np
from PIL import Image,ImageFont,ImageDraw
import moderngl as gl

stem,output=sys.argv[1:3]
matte='--matte' in sys.argv
keys=np.loadtxt(stem+'-keys.csv',delimiter=',')
trace=np.loadtxt(stem+'-trace.csv',delimiter=',',skiprows=1)
faces=np.fromfile(stem+'.top','<u4').reshape(-1,4)
mesh=np.memmap(stem+'.fine','<f4','r').reshape(len(trace),2,int(faces.max())+1,3)
multiview='--views' in sys.argv
if multiview and matte:
    raise ValueError('Use a single view for matte export')
W,H=(1440,720) if multiview else (1440,900)
ctx=gl.create_standalone_context(backend="egl")
ctx.enable(gl.DEPTH_TEST)
vs="""#version 330
uniform mat3 rot; uniform vec3 center; uniform vec2 size;
uniform int light;
in vec3 p,n;
in vec2 uv;
in float kind;
out vec3 pos,normal;
out vec2 coord;
out float value;
out vec3 shadow;
void main(){
pos=p;normal=normalize(n);coord=uv;value=kind;
vec3 v=rot*(p-center);
vec3 s=vec3((p.xy+vec2(.45,-.37)*p.z+vec2(0,60))/190.,-p.z/200.);
shadow=.5+.5*s;
gl_Position=vec4(light==1?s:vec3(v.xy*2./size,-v.z/500.),1.);
}"""
fs="""#version 330
uniform sampler2D letters,depth;
uniform int light,mask;
in vec3 pos,normal,shadow;
in vec2 coord;
in float value;
out vec4 color;
void main(){
if(light==1){color=vec4(0.);return;}
if(mask==1){color=vec4(vec3(value<.5?0.:1.),1.);return;}
vec3 n=normalize(normal);
if(!gl_FrontFacing && value<.5)n=-n;
float lit=0.;
vec2 v=vec2(.00031,0.);
for(int i=0;i<16;i++){
 vec2 xy=shadow.xy+v*(1.+float(i)*1.8);
 float z=texture(depth,xy).r;
 lit+=smoothstep(-.0018,.002,z-shadow.z+.002);
 v=mat2(-.7374,.6755,-.6755,-.7374)*v;
}
lit/=16.;
vec3 base=vec3(.70,.67,.60);
if(value>.5){
 base=value>3.5?vec3(.041,.046,.054):value>2.5?vec3(.075,.085,.099):value>1.5?vec3(.92,.265,.07):vec3(.195,.216,.24);
 if(value<2.5)base=mix(base,vec3(.89,.88,.84),texture(letters,coord).r);
}
float diffuse=max(dot(n,normalize(vec3(-.45,.37,1.))),0.);
float side=max(0.,dot(n,normalize(vec3(1.,.35,.15))));
float front=max(0.,dot(n,normalize(vec3(.2,-1.,.2))));
float sky=.135+.09*n.z;
vec3 col=base*(sky+(.23+.69*lit)*diffuse+vec3(.22,.26,.32)*side+.12*front);
float glint=pow(max(0.,dot(n,normalize(vec3(-.32,-.15,1.)))),28.);
col+=glint*.041*lit;
if(value>3.5)col*=.64+.35*exp(-dot(pos.xy,pos.xy)/29000.);
color=vec4(pow(col,vec3(.455)),1.);
}"""
prog=ctx.program(vertex_shader=vs,fragment_shader=fs)
shadow=ctx.depth_texture((2048,2048));shadow.compare_func='';shadow.repeat_x=False;shadow.repeat_y=False
light=ctx.framebuffer(depth_attachment=shadow)
screen=ctx.simple_framebuffer((W,H),samples=4)
out=ctx.simple_framebuffer((W,H))
chars={1:'~',2:'delete',3:'tab',4:'\\',5:'caps',6:'return',7:'shift',8:'ctrl',9:'fn',10:'alt',11:'cmd',32:''}
label=lambda c:chars.get(int(c),chr(int(c))).upper()
atlas=Image.new('L',(2048,8*128))
fontfile='/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
def rounded(x,y,w,h,z,r):
    return [(x+sx*(w*.5-r)+r*math.cos(a),y+sy*(h*.5-r)+r*math.sin(a),z)
            for i,(sx,sy) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)])
            for a in np.linspace(i*math.pi/2,(i+1)*math.pi/2,6)]
vertices=[];tri=[];indices=[]
def cap(x,y,w,h,z0,z1,kind,j=-1):
    start=len(vertices)
    for i,(z,attr,shrink) in enumerate([(z0,0.,0.),(z1-1.2,.15,.65),(z1-.25,.8,1.2),(z1,1.,2.)]):
        ring=rounded(x,y,w-shrink,h-shrink,z,1.85 if j>=0 else 3.5)
        for k,(a,b,c) in enumerate(ring):
            u=np.array(ring[(k+1)%24])-ring[k-1]
            d=np.array([u[1],-u[0]])/np.linalg.norm(u[:2])
            uv=((j%8+.5+(a-x)/w*.93)/8,(j//8+.5-(b-y)/h*.93)/8)
            vertices.append((a,b,c,*((1.-attr)*d),attr,*uv,kind))
            if i:
                p=start+i*24+k;q=start+i*24+(k+1)%24
                tri.extend([p-24,q-24,q,p-24,q,p])
    for k in range(1,23):tri.extend([start+72,start+72+k,start+73+k])
    if j>=0:indices.append(slice(start,len(vertices)))
cap(0,0,1100,1000,-24,-20,4)
cap(8,-137.5,324,69,-19.95,13.45,3)
cap(17,0,301,106,-19.95,-7.,3)
for j,(code,x,y,w) in enumerate(keys):
    cap(x,y,w,17,-9.,0.,1,j)
    tile=Image.new('L',(round(w*8),136))
    text=label(code)
    ImageDraw.Draw(tile).text((tile.width/2,65),text,font=ImageFont.truetype(fontfile,40 if len(text)<2 else 24),anchor='mm',fill=245)
    atlas.paste(tile.resize((256,128)),(256*(j%8),128*(j//8)))
tex=ctx.texture(atlas.size,1,atlas.tobytes());tex.build_mipmaps();tex.use(0)
prog['letters']=0;prog['depth']=1
def geometry(v,idx):
    buf=ctx.buffer(v.tobytes())
    return buf,ctx.vertex_array(prog,[(buf,'3f 3f 2f 1f','p','n','uv','kind')],ctx.buffer(idx.astype('u4').tobytes()))
board=np.array(vertices,'f')
kb=geometry(board,np.array(tri))
buffer=np.zeros((mesh.shape[2],9),'f')
parts=[geometry(buffer,faces[:,order]) for order in [(0,2,1,2,0,3),(0,1,2,2,3,0)]]
def frame(i):
    t,num,side,d,key,depth,force=trace[i]
    copy=board.copy()
    if depth>0:
        copy[indices[int(key)],2]-=depth
        if depth>=1. and '--clean' not in sys.argv:copy[indices[int(key)],8]=2
    kb[0].write(copy.tobytes())
    for p,(buf,vao) in zip(mesh[i],parts):
        a,b,c,d=p[faces].transpose(1,0,2)
        n=np.cross(c-a,d-b)
        buffer[:,:3]=p
        for k in range(3):buffer[:,3+k]=sum(np.bincount(ix,n[:,k],minlength=len(p)) for ix in faces.T)
        if buf is parts[0][0]:buffer[:,3:6]*=-1
        buf.write(buffer.tobytes())
    def camera(angle,tilt,center,span,rect):
        right=np.array([math.cos(angle),math.sin(angle),0.])
        up=np.array([-math.sin(angle)*math.cos(tilt),math.cos(angle)*math.cos(tilt),math.sin(tilt)])
        matrix=np.stack((right,up,np.cross(right,up)))
        prog['rot'].write(matrix.T.astype('f').tobytes())
        prog['center']=center
        prog['size']=(span,span*rect[3]/rect[2])
        ctx.viewport=rect

    # The light pass uses world space and can be shared across cameras.
    if not matte:
        light.use();light.clear()
        prog['light']=1
        tex.use(1)
        for _,vao in [kb,*parts]:vao.render()
    screen.use();screen.clear(.056,.066,.077)
    prog['mask']=int(matte)
    prog['light']=0
    shadow.use(1)
    cameras=[
        (-.14,.46,(9,-52,18),358,(0,0,910,H)),
        (2.43,1.01,(66,-13,25),157,(914,362,526,358)),
        (3.02,1.4,(-47,-33,16),166,(914,0,526,358))
    ] if multiview else [(-.11,.5,(12,-51,20),376,(0,0,W,H))]
    for view in cameras:
        camera(*view)
        for _,vao in (parts if matte else [kb,*parts]):vao.render()
    ctx.copy_framebuffer(out,screen)
    if matte:
        return Image.frombytes('RGBA',(W,H),out.read(components=4),'raw','RGBA',0,-1)
    image=Image.frombytes('RGB',(W,H),out.read(components=3),'raw','RGB',0,-1)
    if "--clean" in sys.argv:return image
    draw=ImageDraw.Draw(image)
    typed=''.join(chr(int(keys[int(row[4]),0])) for row in trace[1:i+1][np.diff(trace[:i+1,1])>0])
    font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf',31)
    draw.text((52,52),typed,fill='#f0eae1',font=font,anchor='lm')
    x=55+draw.textlength(typed,font=font)
    if t<4.65 or int(t*4)%2==0:draw.rectangle((x,37,x+3,68),fill='#ffa574')
    return image
if output.endswith('png'):
    frame(int(sys.argv[3])).save(output)
else:
    codec=(['-c:v','prores_ks','-profile:v','4','-pix_fmt','yuva444p10le'] if matte else
           ['-c:v','libx264','-crf','15','-pix_fmt','yuv420p','-movflags','+faststart'])
    command=['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgba' if matte else 'rgb24',
             '-s',f'{W}x{H}','-r','40','-i','-',*codec,'-threads','3',output]
    with subprocess.Popen(command,stdin=subprocess.PIPE) as pipe:
        for i in range(len(trace)):pipe.stdin.write(frame(i).tobytes())
        pipe.stdin.close()
        if pipe.wait():raise RuntimeError('encoder')
