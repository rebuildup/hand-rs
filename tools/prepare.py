"""Fit a forearm and smooth the digit influence fields. Coordinates are mm."""
import numpy as np
from pathlib import Path
from scipy.sparse import coo_matrix,diags
from scipy.sparse.linalg import spsolve
from scipy.interpolate import CubicSpline
a=np.load("raw1.npz",allow_pickle=False)
v=a['v'][:,[0,2,1]]-[1405,345,10]
v[:,1]*=-1
f=a['f'].astype(int)
assert f.shape==(3298,4)
f=f[v[f,1].mean(1)>-60]
used,f=np.unique(f.flatten(),return_inverse=True)
v=v[used];f=f.reshape(-1,4)
e=np.stack((f,np.roll(f,-1,1)),axis=2).reshape(-1,2)
_,inv,cnt=np.unique(np.sort(e,axis=1),axis=0,return_inverse=True,return_counts=True)
link=dict(e[cnt[inv]==1])
rim=[min(link)]
for _ in range(len(link)-1): rim.append(link[rim[-1]])
assert len(rim)==44
# Interpolate section radii, brachioradialis and flexor mass up to the elbow.
r=v[rim]
a=np.arctan2((r[:,2]+3)/23,(r[:,0]-2)/30)
spline=CubicSpline([60,90,130,172,208,238,253,258],
 [[30,23,2,-3],[31.8,26,2.6,-4],[36,31,3,-5],[40,35.5,3,-6],[41,36,2,-6],[37,33,1,-6],[34,31,0,-6],[31,27,0,-6]])
rim=np.array(rim)
for y in list(range(68,253,8))+[257,259]:
    u=np.clip((y-60)/70,0,1)
    rx,rz,cx,cz=spline(y)
    amp=np.sin((y-60)/200*np.pi)
    bump=amp*(.041*np.cos(3*a+.4+y*.008)+.018*np.cos(5*a-y*.01))
    ring=np.stack((cx+rx*np.cos(a)*(1+bump),np.full_like(a,-y),cz+rz*np.sin(a)*(1+bump)),1)
    ring+=(1-u)*(r-np.stack((2+30*np.cos(a),np.full_like(a,-60),-3+23*np.sin(a)),1))
    new=np.arange(len(v),len(v)+len(rim))
    f=np.vstack((f,np.stack((np.roll(rim,-1),rim,new,np.roll(new,-1)),1)))
    v=np.vstack((v,ring));rim=new
# Closed proximal end, kept out of the camera gate.
v=np.vstack((v,[0,-260,-6]))
for k in range(0,len(rim),2):
    f=np.vstack((f,[rim[(k+2)%44],rim[k+1],rim[k],len(v)-1]))
x,y,z=v.T
# Harmonic weights cross the interdigital web without jumping between fingers.
i=f.flatten();j=np.roll(f,1,1).flatten()
M=coo_matrix((np.ones(len(i)),(i,j)),shape=(len(v),)*2).tocsr()
assert (M-M.T).nnz==0
label=np.full(len(v),-1)
label[(y<64)&(x<23) | (y<11) | ((x<28)&(y<73)) | ((x<0)&(y<77))]=5
label[(x>51)&(y<111)&(y>25)&(z>8) | ((x>58)&(y>38))]=0
for k,(xx,yy,zz) in enumerate([(38,114,0),(12,118,0),(-10,116,2),(-40,109,10)]):
    east=[.275,.07,-.04,-.25][k]*(y-yy)+xx
    label[(y>=yy)&(np.abs(x-east)<[12,11,10,10][k])]=k+1
label[(y>151)&(x<-32)]=4
label[(x>33)&(y>93)&(y<111)&(z<3)]=1
label[(x>60)&(y>55)&(y<111)]=0
L=diags(M.sum(1).A.ravel())-M
w=np.eye(6)[label]
free=label<0
w[free]=spsolve(L[free][:,free],-L[free][:,~free]@w[~free])
from sculpt import relief,smooth
# Diffuse the abrupt seed boundaries without leaking through the gaps.
B=diags(1/M.sum(1).A.ravel())@M
factor=(smooth(0,18,y)*smooth(124,101,y))[:,None]*.64
for _ in range(5):
    w+=(B@w-w)*factor
w[:,0]*=smooth(6,31,y)
v=relief(v,w)
# Tint at distal sites and nail plates, in the reference pose.
nail=np.zeros(len(v));blush=nail.copy()
for d,(center,t,n,radius,length) in enumerate([
 ((84,94,25),(.45,.88,0),(.88,-.45,-.2),7,8),
 ((53,172,12),(.10,.90,.41),(0,.42,-.91),5.6,7.6),
 ((17,187,13),(.07,.91,.4),(0,.41,-.91),5.8,7.8),
 ((-12,173,18),(.04,.90,.42),(0,.42,-.91),5.2,7.6),
 ((-51,151,20),(-.16,.94,.3),(0,.3,-.94),4.4,6.3)]):
    p=v-center
    nail=np.maximum(nail, np.clip(2-1.55*((p@np.cross(t,n)/radius)**2+(p@t/length)**2),0,1)*np.clip((p@n-3)/2,0,1))
    blush+=w[:,d]*np.exp(-((p@t)/21)**2)
out=Path(__file__).resolve().parents[1]/'assets'/'right.bin'
with out.open('wb') as h:
    np.array([len(v),len(f)],'<u4').tofile(h)
    np.column_stack((v,w[:,:5],nail,blush)).astype('<f4').tofile(h)
    f.astype('<u4').tofile(h)
print(out,v.shape,f.shape, np.sum(nail>.5))
