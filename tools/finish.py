"""Denoise rendered sRGB plates with Open Image Denoise, composite with a slate background."""
import sys,subprocess,tempfile
from pathlib import Path
import numpy as np
from PIL import Image
src,dest,oidn=sys.argv[1:4]
dst=Path(dest)
for d in ['alpha','preview']:(dst/d).mkdir(parents=True,exist_ok=True)
for file in sorted(Path(src).glob('*.png')):
    done=True
    for channel in ('alpha','preview'):
        try:
            with Image.open(dst/channel/file.name) as frame:
                frame.verify()
        except (OSError, SyntaxError, ValueError):
            done=False
            break
    if done:continue
    data=np.array(Image.open(file).convert('RGBA'),dtype=np.float32)/255
    rgb=data[:,:,:3];a=data[:,:,3:4]
    h,w=a.shape[:2]
    y,x=np.mgrid[0:h,0:w]
    bg=np.array([.048,.062,.095])+np.exp(-((x/w-.43)**2+(y/h-.39)**2*.53)*3.5)[:,:,None]*[.097,.118,.136]
    with tempfile.TemporaryDirectory() as tmp:
        start,end=Path(tmp)/'start.pfm',Path(tmp)/'end.pfm'
        with start.open('wb') as stream:
            stream.write(('PF\n%d %d\n-1.0\n'%(w,h)).encode())
            (rgb*(a>0)).astype('<f4').tofile(stream)
        args=[]
        guide=file.parent/'albedo'/file.name
        if guide.is_file():
            path=Path(tmp)/'guide.pfm'
            field=np.array(Image.open(guide).convert('RGB'),dtype='f')/255
            with path.open('wb') as stream:
                stream.write(('PF\n%d %d\n-1.0\n'%(w,h)).encode())
                field.astype('<f4').tofile(stream)
            args=['--alb',str(path),'--clean_aux']
        subprocess.run([oidn,*args,'--ldr',str(start),'--srgb','--threads','6','--affinity','0','-o',str(end)],check=True,stdout=subprocess.DEVNULL)
        with end.open('rb') as stream:
            for _ in range(3):stream.readline()
            out=np.fromfile(stream,'<f4').reshape(h,w,3)
    def save(mode,values):
        target = dst/mode/file.name
        tmp_file = target.with_suffix('.tmp.png')
        Image.fromarray(np.uint8(np.clip(values*255+.5,0,255))).save(tmp_file,compress_level=2)
        tmp_file.replace(target)
    save('alpha',np.concatenate((out,a),2))
    save('preview',out*a+bg*(1-a))
