"""Material rings cut from the rest mesh, carried by the same triangles.
Report the magnitude of the vector area relative to the undeformed section.
This is a projected area, not an estimate of total enclosed volume."""
import sys
import numpy as np


def read(asset):
    with open(asset,'rb') as h:
        n,k=np.fromfile(h,'<u4',2)
        v=np.fromfile(h,'<f4',n*10).reshape(-1,10)[:,:3].astype(float)
        f=np.fromfile(h,'<u4',k*4).reshape(-1,4)
    tri=np.concatenate((f[:,[0,1,2]],f[:,[0,2,3]]))
    return v,f,tri


def section(v,tri,cut,frames):
    a=v[tri,1]<cut
    cross=tri[a.any(1)&~a.all(1)]
    mask=v[cross,1]<cut
    def sample(which):
        i,j=np.nonzero(which&~np.roll(which,-1,axis=1))
        assert len(i)==len(cross)
        lo,hi=cross[i,j],cross[i,(j+1)%3]
        t=(cut-v[lo,1])/(v[hi,1]-v[lo,1])
        return frames[:,lo]*(1-t[:,None])+frames[:,hi]*t[:,None]
    start,end=sample(mask),sample(~mask)
    return np.linalg.norm(np.cross(start,end).sum(axis=1),axis=1)*.5


def areas(x):
    return np.linalg.norm(np.cross(x[...,2,:]-x[...,0,:],x[...,3,:]-x[...,1,:]),axis=-1)*.5


if __name__=='__main__':
    rest,faces,tri=read(sys.argv[1])
    data=np.fromfile(sys.argv[2],'<f4').reshape(-1,len(rest),3)
    all_frames=np.concatenate((rest[None],data))
    for mm in [-15,-10,-5,0,5,10,15]:
        a=section(rest,tri,mm,all_frames)
        q=a[1:]/a[0]
        print(f'{mm:+d} mm   {a[0]:.1f} mm²   {q.min():.4f} .. {q.max():.4f}   min @ {q.argmin()}')
    for name,mask in [('wrist',abs(rest[faces,1].mean(1))<25),('overall',rest[faces,1].mean(1)>-200)]:
        f=faces[mask]
        ref=areas(rest[f])
        ratios=np.stack([areas(p[f])/ref for p in data])
        print(f'{name} faces {ratios.min():.4f} .. {ratios.max():.4f}')
