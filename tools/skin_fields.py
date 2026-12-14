"""Generate paired palmar/dorsal appearance fields on the material coordinate grid.
Coordinates and lengths below are millimetres in the unposed mesh."""
from pathlib import Path
import numpy as np
from scipy.ndimage import gaussian_filter,zoom
from scipy.interpolate import CubicSpline
from sculpt import digits,smooth,bell
W,H=1120,3360
U=7
rng=np.random.default_rng(6187)
X=(np.arange(W,dtype='f')/U-60)[None,:]
Y=(np.arange(H,dtype='f')/U-270)[:,None]
def noise(width):
    a=rng.standard_normal((max(4,round(480/width)),max(4,round(160/width))),dtype=np.float32)
    return zoom(a,(H/len(a),W/a.shape[1]),order=3)
def generate(front):
    red=np.zeros((H,W),'f')
    deep=red.copy()
    vein=red.copy()
    detail=noise(.39)
    marbling=noise(11)*.47+noise(4)*.36+noise(1.3)*.26+detail*.2
    # fine branching surface veins, broad diffuse blue-green shadows
    paths=[
      [(-183,7),(-116,17),(-79,19),(-41,12),(-13,16),(10,13),(31,18),(59,18),(75,23),(83,22)],
      [(-152,-14),(-85,-16),(-54,-13),(-21,-14),(2,-19),(26,-20),(48,-22),(69,-29),(81,-26)],
      [(-33,-14),(-11,-7),(13,-11),(28,-5),(42,8),(56,18)],
      [(12,14),(23,10),(37,4),(45,1),(61,-1),(72,-6),(84,-2)],
      [(19,-21),(43,-14),(53,-15),(68,-11),(74,-12),(86,-16)],
      [(-136,32),(-101,26),(-79,19)],[(31,-5),(37,-11),(52,-15)],
      [(-119,20),(-65,26),(-32,24),(-5,27),(34,29),(61,34)]]
    shift=noise(6)*.38+noise(2.5)*.12
    for i,path in enumerate(paths):
        yy,xx=np.array(path).T
        u=(Y[:,0]>yy[0])&(Y[:,0]<yy[-1])
        y=Y[u]
        dx=X-CubicSpline(yy,xx)(y).astype('f')+shift[u]
        r=(1.45 if i<2 else .95)*(.83+.16*np.sin(y*.12+i))
        taper=smooth(yy[0],yy[0]+17,y)*smooth(yy[-1],yy[-1]-17,y)
        a=bell(dx,0,1.62*r)*taper
        if front:a*=.25*smooth(4,-15,y)
        vein[u]=np.maximum(vein[u],a)
    deep+=vein*.235
    wobble=noise(4)*.21+noise(1.1)*.05
    def crease(cx,cy,radius,depth,sign,bend,slope,thickness):
        lo,hi=max(0,int((cy+258)*U)),min(H,int((cy+282)*U))
        a,b=max(0,int((cx+60-radius*1.2)*U)),min(W,int((cx+60+radius*1.2)*U))
        if a>=b:return
        dx=(X[:,a:b]-cx)/radius
        dy=Y[lo:hi]-cy+sign*bend*dx*dx+slope*dx+wobble[lo:hi,a:b]
        taper=smooth(1.,.55,abs(dx))
        mark=taper*bell(dy,0,thickness)
        red[lo:hi,a:b]+=mark*depth*.34
        deep[lo:hi,a:b]-=depth*(mark-.22*taper*bell(dy,.42,thickness*1.35))
    for d,seg in enumerate(digits):
        yy,cx,cz=np.array(seg).T
        for j,(y,x,z) in enumerate(seg[:3]):
            breadth=([9.8,8.,6.][j])*(1 if d!=3 else .82)
            pos=y+([13,-2,-1][j] if front else 0)
            zone=bell(X,x,breadth*1.04)*bell(Y,pos,7.2)
            red+=zone*(.56 if front else .84)
            deep+=zone*.1
            if front:
                crease(x,pos,breadth,.40,-1,1.1,.22,.29)
                crease(x,pos+1.35,breadth*.82,.19,-1,.68,-.18,.155)
            else:
                for row in range(-3,4):
                    amplitude=rng.uniform(.10,.29) if abs(row)<2 else rng.uniform(.042,.16)
                    crease(x+rng.uniform(-1,1),pos+row*rng.uniform(.78,1.4),breadth*rng.uniform(.63,1.06),amplitude,1 if row<0 else -1,rng.uniform(.45,1.63),rng.uniform(-.62,.62),rng.uniform(.12,.26))
                for _ in range(13):
                    crease(x+rng.uniform(-4,4),pos+rng.uniform(-4.8,4.8),rng.uniform(1.4,4),.066,-1,.26,rng.uniform(-1.4,1.4),.102)
        red+=.85*bell(X,cx[-1],10)*bell(Y,yy[-1]-6,10)
    for y,x in [(60,59),(83,77)]:
        red+=.63*bell(X,x,9)*bell(Y,y,8)
        for row in range(-2,3):
            crease(x,y+row,8,.15,1,.8,4,.25)
    if front:
        red+=.44*(bell(X,24,16)*bell(Y,42,35)+bell(X,-25,17)*bell(Y,49,39))
        for x,y,r,t,b,slope in [(0,-8,26,.27,2.2,-1.2),(-2,-4,29,.41,1.3,-1.6),(1,-15,22,.14,-.6,1.2),(-10,81,32,.39,-5,-6),(3,70,35,.32,6,-11),(11,51,25,.27,8,-12),(22,38,21,.22,-8,-13)]:
            crease(x,y,r,t,1,b,slope,.31)
        for x,y,r in [(3,60,46),(-15,65,56)]:
            dx=X-x+shift
            deep-=bell(dx,0,.34)*.32*bell(Y,y,r)
    else:
        for offset in [-11,-7,-1,2]:
            crease(-5,offset,23,.085,-1,1.7,-2,.19)
    # Freckles / follicles with a variety of depths and diameters.
    seeds=(rng.random((H,W),dtype='f')>.99945).astype('f')
    fleck=gaussian_filter(seeds,1.5)*11+gaussian_filter(seeds,3.7)*5
    warm=(.084*noise(24)+.117*marbling)
    base=[.49,.242,.157] if front else [.412,.19,.119]
    channels=[]
    for i in range(3):
        c=base[i]*(1+warm*[.51,.79,.89][i]-fleck*.31)
        c+=red*[.045,-.048,-.027][i]+vein*[-.078,-.009,.002][i]+.011*detail
        c-=np.maximum(0,-deep)*[.34,.205,.132][i]
        channels.append(c)
    deep+=marbling*.045+detail*.019
    return np.clip(np.stack(channels+[.5+deep*.68],2)*255,0,255).astype('u1')
if __name__=='__main__':
    np.savez(Path(__file__).resolve().parents[1]/'assets/skin.npz',back=generate(False),palm=generate(True))
