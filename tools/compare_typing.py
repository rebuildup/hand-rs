"""Locked overhead camera, identical projection for two paired typing bakes."""
import sys,subprocess
import moderngl as gl
import numpy as np
from PIL import Image,ImageDraw,ImageFont
old,new,dest=sys.argv[1:4]
keys=np.loadtxt(new+'-keys.csv',delimiter=',')
faces=np.fromfile(new+'.top','<u4').reshape(-1,4)
n=int(faces.max())+1
pairs=[np.memmap(path+'.fine','<f4','r').reshape(-1,2,n,3) for path in [old,new]]
assert len(pairs[0])==len(pairs[1])==201
traces=[np.loadtxt(path+'-trace.csv',skiprows=1,delimiter=',') for path in [old,new]]
ctx=gl.create_standalone_context(backend='egl')
ctx.enable(gl.DEPTH_TEST)
program=ctx.program(vertex_shader="""#version 330
in vec3 p;
out vec3 pos;
void main(){pos=p;gl_Position=vec4((p.x-16.)/180.,(p.y+71.)/142.,-p.z/400.,1.);}
""",fragment_shader="""#version 330
in vec3 pos;
out vec4 color;
void main(){
 vec3 n=normalize(cross(dFdx(pos),dFdy(pos)));
 float k=max(dot(n,normalize(vec3(-.7,.46,.72))),0.);
 color=vec4(vec3(.84,.82,.79)*sqrt(.32+k),1.);
}""")
W,H=720,568
target=ctx.simple_framebuffer((W,H),samples=4)
out=ctx.simple_framebuffer((W,H))
buf=ctx.buffer(reserve=n*12,dynamic=True)
vao=ctx.vertex_array(program,[(buf,'3f','p')],ctx.buffer(faces[:,[0,1,2,2,3,0]].tobytes()))
def xy(p):
    return (int(W/2+2*(p[0]-16)),int(H/2-2*(p[1]+71)))
bg=Image.new('RGB',(W,H),'#24282f')
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
title=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',23)
draw=ImageDraw.Draw(bg)
for x in range(20,W,38):draw.line((x,0,x,H),'#30353e')
for y in range(8,H,38):draw.line((0,y,W,y),'#30353e')
draw.rounded_rectangle((23,31,673,253),8,'#171a20')
def key(draw,k,active=False):
    code,x,y,w=k
    u,v=xy((x,y))
    draw.rounded_rectangle((u-w,v-17,u+w,v+17),3,'#c65e32' if active else '#414854')
    if code>32:draw.text((u,v),chr(int(code)).upper(),'#c4cbd6',font=font,anchor='mm')
for k in keys:key(draw,k)
anchors=[]
for pair in pairs:
    # Track the same material point over each dorsal wrist.
    points=pair[0]
    ids=[]
    for h in points:
        d=np.abs(h[:,1]+135.)
        close=np.flatnonzero(d<3)
        ids.append(close[h[close,2].argmax()])
    anchors.append(np.array([[xy(h[i]) for h,i in zip(frame,ids)] for frame in pair]))
cmd=['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W*2}x{H+62}','-r','25','-i','-','-c:v','libx264','-crf','15','-threads','2','-pix_fmt','yuv420p','-movflags','+faststart',dest]
with subprocess.Popen(cmd,stdin=subprocess.PIPE) as proc:
  for i in range(201):
    frame=Image.new('RGB',(W*2,H+62),'#12171d')
    for slot,(pair,trace,pts) in enumerate(zip(pairs,traces,anchors)):
        target.use();target.clear()
        for h in pair[i]:
            buf.write(h.tobytes());vao.render()
        ctx.copy_framebuffer(out,target)
        matte=Image.frombytes('RGBA',(W,H),out.read(components=4),'raw','RGBA',0,-1)
        part=bg.copy();d=ImageDraw.Draw(part)
        if trace[i,5]>1.7:key(d,keys[int(trace[i,4])],True)
        part.paste(matte,(0,0),matte)
        color=['#cf642a','#087571'][slot]
        for side in range(2):
            path=list(map(tuple,pts[:i+1,side]))
            if i:d.line(path,color,width=3)
            u,v=path[-1]
            d.ellipse((u-5,v-5,u+5,v+5),color,outline='white',width=1)
        frame.paste(part,(W*slot,62))
        ImageDraw.Draw(frame).text((W*slot+28,30),['0.8    /    Previous','0.9    /    Wrist support'][slot],'#f6f3ee',font=title,anchor='lm')
    ImageDraw.Draw(frame).line((W,0,W,H+62),'#101318',width=2)
    proc.stdin.write(frame.tobytes())
  proc.stdin.close()
  if proc.wait():raise RuntimeError('encoder')
