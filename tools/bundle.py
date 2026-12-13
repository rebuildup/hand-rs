"""Build a self-contained offline viewer from the CDylib and rest-space material charts."""
from pathlib import Path
from io import BytesIO
import base64, shutil, ast, csv, json
import numpy as np
from PIL import Image


def encode(data):
    return base64.b64encode(data).decode("ascii")


def field(pixels):
    h,w,c=pixels.shape
    pixels=pixels.reshape(h//2,2,w//2,2,c).mean((1,3)).astype('u1')
    buf=BytesIO()
    Image.fromarray(pixels).save(buf,format='PNG')
    return encode(buf.getvalue())


out=Path('dist')
out.mkdir(exist_ok=True)
wasm=Path('target/wasm32-unknown-unknown/release/hand_motion.wasm')
shutil.copy(wasm,out)
html=Path('tools/viewer.html').read_text()
html=html.replace('WASM_HERE',encode(wasm.read_bytes()))
with open("assets/right.bin",'rb') as h:
    n,k=np.fromfile(h,'<u4',2)
    v=np.fromfile(h,'<f4',n*10).reshape(-1,10)[:,:3]
    f=np.fromfile(h,'<u4',k*4).reshape(-1,4)
cross=np.cross(v[f[:,2]]-v[f[:,0]],v[f[:,3]]-v[f[:,1]])
normal=np.zeros_like(v)
for i in range(4): np.add.at(normal,f[:,i],cross)
side=np.clip(.5+1.65*normal[:,2]/np.linalg.norm(normal,axis=1),0,1)
attrs=np.column_stack((v,side)).astype('<f4')
html=html.replace('BIND_HERE',encode(attrs.tobytes()))
charts=np.load('assets/skin.npz')
for name in ['back','palm']:
    html=html.replace(name.upper()+'_HERE',field(charts[name]))
plates=ast.literal_eval(Path('tools/plates.py').read_text().split('site=')[1].split('def bind_plates')[0].strip())
html=html.replace('PLATES_HERE','\n'.join(f'plate(vec3{a},vec3{b},vec3{c},vec2({w},{h}));' for a,b,c,w,h in plates))
labels="小指外転筋 短母指屈筋 短小指屈筋 尺側手根伸筋 尺側手根屈筋・上腕頭 円回内筋・上腕頭 浅指屈筋 母指内転筋・斜頭 小指対立筋 短母指外転筋 長母指外転筋 腕橈骨筋 短橈側手根伸筋 長橈側手根伸筋 小指伸筋 総指伸筋 示指伸筋 短母指伸筋 長母指伸筋 橈側手根屈筋 深指屈筋 長母指屈筋 浅指屈筋・別区画 母指対立筋 長掌筋 方形回内筋 回外筋 背側骨間筋群 虫様筋群 掌側骨間筋群 短母指屈筋・浅頭 母指内転筋・横頭 円回内筋・尺骨頭 尺側手根伸筋・別区画 尺側手根屈筋・尺骨頭".split()
parts=[]
offset=0
for i,row in enumerate(csv.DictReader(Path('assets/atlas.csv').read_text().splitlines())):
    count=int(row['triangles'])
    parts.append([labels[i-29] if i>=29 else row['name'],offset,count,row['name']])
    offset+=count
assert len(parts)==29+len(labels)
html=html.replace('ATLAS_PARTS',json.dumps(parts,ensure_ascii=False))
(out/'hand-motion.html').write_text(html)
