"""Render a simultaneous comparison from three clay videos and load exports."""
from pathlib import Path
import subprocess as sp
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

root = Path(sys.argv[1])
out = sys.argv[2]
names = ["standard", "slick", "heavy"]
titles = ["標準", "摩擦を下げる", "重くする"]
conditions = ["12 g     μ 0.52", "12 g     μ 0.20", "16 g     μ 0.52"]
sources = []
loads = []
traces = []
for name in names:
    src = sp.Popen(["ffmpeg", "-loglevel", "error", "-threads", "1", "-i", str(root/(name+".mp4")),
                    "-frames:v","81","-vf", "crop=iw/2:ih:0:0,scale=560:560", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"],stdout=sp.PIPE)
    sources.append(src)
    loads.append(np.loadtxt(root/(name+"-loads.csv"),delimiter=",",skiprows=1,
                            usecols=(2,3,4,6)).reshape(-1,3,4))
    traces.append(np.loadtxt(root/(name+"-trace.csv"),delimiter=",",skiprows=1))
enc = sp.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24",
                "-s", "1680x984", "-r", "20", "-i", "-", "-c:v", "libx264", "-threads", "3",
                "-crf", "16", "-pix_fmt", "yuv420p", "-movflags", "+faststart", out],stdin=sp.PIPE)
fonts = {}
for size in [18,20,24,30,34]:
    fonts[size] = ImageFont.truetype("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",size)
mono = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",21)
ink, dim, warm = "#f3f1ed", "#b7b9bb", "#ffb377"
colors = [warm, "#82d7ca", "#aac0ff"]
for i in range(81):
    im = Image.new("RGB",(1680,984),"#151619")
    draw = ImageDraw.Draw(im)
    def label(x,y,text,font=20,color=ink,align="lm"):
        draw.text((x,y),text,fill=color,font=fonts.get(font,font),anchor=align)
    label(30,38,"同じ指の動きで、ペンはどう動くか",30)
    label(1650,38,f"0.2 ×     /     {i*10:03d} ms",mono,warm,"rm")
    for j,src in enumerate(sources):
        x = 560*j
        im.paste(Image.frombytes("RGB",(560,560),src.stdout.read(560*560*3)),(x,80))
        label(x+26,115,titles[j],24)
        label(x+534,115,conditions[j],mono,dim,"rm")
        a = loads[j][i*24]
        count = (a[:,0]>0).sum()
        draw.rectangle((x,581,x+559,639),fill="#202125")
        support = traces[j][i,12]
        caption = f"指先   {count} 指" if count else "指先なし"
        if support>0:
            caption+=f"    その他の接触   {support:.2f} N"
        label(x+26,609,caption,20,warm if count or support>0 else dim)
        label(x+534,609,f"{traces[j][i,1]:.1f}°",mono,ink,"rm")
        for k,key in enumerate(["垂直抗力 N","摩擦力 N","爪の寄与 N","平均 kPa"]):
            label(x+205+k*109,673,key,18,dim,"rm")
        for d,name in enumerate(["親指","人差指","中指"]):
            y = 713+38*d
            label(x+26,y,name,20,colors[d])
            for k,val in enumerate(a[d]):
                label(x+205+k*109,y,f"{val:.1f}" if k==3 else f"{val:.3f}",mono,ink,"rm")
        for y in [824,904]:
            draw.line((x+26,y,x+534,y),fill="#3b4043")
        for d in [2,1,0]:
            load = loads[j][:i*24+1:4,d,0]
            if i:
                draw.line([(x+26+n*508/480,904-40*min(2,v)) for n,v in enumerate(load)],fill=colors[d],width=3)
        cursor=x+26+i*508/80
        draw.line((cursor,818,cursor,910),fill=ink,width=2)
    label(26,947,"垂直抗力の推移   0–2 N     /     爪の寄与は垂直抗力の内数。圧力・荷重はモデル推定値。",18,dim)
    label(1650,947,"HAND-RS     /     07",mono,dim,"rm")
    enc.stdin.write(im.tobytes())
enc.stdin.close()
assert enc.wait()==0
for src in sources:

    src.stdout.close()
    assert src.wait()==0
