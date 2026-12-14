"""Plot two calibrated orthographic views and measured contact loads from a turn bake.
python tools/diagnostic.py output/turn output/diagnostic.mp4
"""
from pathlib import Path
import sys, subprocess
import numpy as np
import matplotlib as mpl
mpl.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.font_manager import FontProperties

prefix, output = sys.argv[1:]
read = lambda suffix, skip=0: np.loadtxt(prefix + suffix + '.csv', delimiter=',', skiprows=skip)
path = read('-trace', 1)
shaft = read('')
joints = read('-bones').reshape(-1, 5, 4, 3)
contacts = read('-loads', 1).reshape(-1, 3, 17)
assert len(path) == len(shaft) == len(joints) == len(contacts)
bg,ink,muted,accent = '#101720','#f9f4eb','#a5b6c7','#ffab56'
palette = ['#6be1bb','#84aeff','#ff8689','#576878','#576878']
font = FontProperties(fname='/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc')
mpl.rcParams.update({'text.color':ink,'lines.solid_capstyle':'round','axes.facecolor':bg,
                     'font.family':'DejaVu Sans','font.size':13})
fig = plt.figure(figsize=(12.8,7.2),dpi=100,facecolor=bg)
def label(x,y,s,size=13,c=ink,align='left',jp=False):
    fig.text(x,y,s,fontsize=size,color=c,ha=align,va='center',
             fontproperties=font if jp else None)
def view(frame, bounds, axes, center, halfwidth):
    ax = fig.add_axes(bounds)
    ax.axis('off')
    a,b=axes
    w,h = bounds[2]*1280,bounds[3]*720
    halfheight=halfwidth*h/w
    ax.set(xlim=(center[0]-halfwidth,center[0]+halfwidth),
           ylim=(center[1]-halfheight,center[1]+halfheight))
    def line(data, color, width,alpha=1):
        ax.plot(data[:,a], data[:,b], lw=width, color=color, alpha=alpha)
    for i in range(4,-1,-1):
        chain=joints[frame,i]
        line(chain, palette[i], 6 if i<3 else 3,.42 if i<3 else .22)
        ax.scatter(chain[:,a],chain[:,b],s=48 if i<3 else 26,
                   edgecolors=palette[i],facecolors=bg,zorder=2,alpha=.84 if i<3 else .44)
    r=shaft[frame]
    line(r[:3]+np.array([[-74],[74]])*r[3:],'#e6ecf1',.72*10*w/(2*halfwidth),.65)
    line(r[:3]+np.array([[-74],[-64]])*r[3:],accent,.72*10*w/(2*halfwidth))
    line(path[:frame+1,3:6],accent,2.2)
    for j,contact in enumerate(contacts[frame]):
        if path[frame,6+j] > 0:
            ax.scatter(contact[a+2],contact[b+2],s=70+path[frame,6+j]*54,c=palette[j],
                       edgecolors=bg,lw=1,zorder=3)
    ax.scatter(path[frame,a+3],path[frame,b+3],s=88,c=accent,edgecolors=bg,lw=1,zorder=4)
def chart(frame):
    ax=fig.add_axes((.527,.115,.427,.196))
    ax.axis('off')
    ax.set(xlim=(0,path[-1,0]),ylim=(0,1.8))
    ax.axvspan(.29,.47,facecolor=palette[0],alpha=.075)
    for y in (0,.8,1.6):
        ax.axhline(y,lw=.6,color=muted,alpha=.28)
        ax.text(-.012,y,('%g'%y),ha='right',va='center',color=muted,size=10)
    for i in range(3):
        ax.plot(path[:,0],path[:,6+i],color=palette[i],lw=1.9)
        ax.scatter(path[frame,0],path[frame,6+i],s=46,color=palette[i],zorder=3)
    ax.axvline(path[frame,0],lw=1,color=ink)
    for t in [0,.2,.4,.6,.8]:
        ax.text(t,-.22,'%d'%round(t*1000),ha='center',va='center',color=muted,size=10)
def draw(frame):
    fig.clear()
    label(.042,.924,'ThumbAround',25)
    label(.31,.921,'12 g     /     148 mm',13,muted)
    label(.957,.922,'%03d ms     %5.1f°     %+5.1f°'%(frame*10,*np.degrees(path[frame,1:3])),18,ink,'right')
    label(.957,.867,'経過時間　　　  回転角　　   軸の傾き',11,muted,'right',True)
    label(.043,.81,'掌側から見た指骨とペン   /   XY',14,ink,jp=True)
    label(.51,.81,'指先側から見た高さ   /   XZ',14,ink,jp=True)
    view(frame,(.028,.103,.444,.675),(0,1),(34,105),110)
    view(frame,(.495,.498,.483,.277),(0,2),(34,60),110)
    label(.044,.065,'●  重心と軌跡',12,accent,jp=True)
    label(.201,.065,'色付きの丸は各指の接点',12,muted,jp=True)
    label(.51,.439,'接触力   /   N',14,ink,jp=True)
    label(.957,.439,'網掛けは親指だけで支える区間',11,muted,'right',True)
    for j,name in enumerate(['親指','人差し指','中指']):
        label(.512+j*.164,.371,'%s   %.2f'%(name,path[frame,6+j]),13,palette[j],jp=True)
    chart(frame)
    label(.957,.044,'ms',10,muted,'right')
    fig.canvas.draw()
    return fig.canvas.buffer_rgba()
if output.endswith('.png'):
    draw(27)
    fig.savefig(output)
else:
    with subprocess.Popen(['ffmpeg','-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgba',
            '-s','1280x720','-r','24','-i','-','-c:v','libx264','-crf','16','-threads','2',
            '-pix_fmt','yuv420p','-movflags','+faststart',output],stdin=subprocess.PIPE) as enc:
        for i in range(len(path)):
            enc.stdin.write(draw(i))
        enc.stdin.close()
        if enc.wait(): raise RuntimeError('ffmpeg encoding failed')
