"""Fit the named BodyParts3D 4.3 right upper-limb objects to the Rust rest skeleton.
Run from the checkout with an OBJ directory argument; see notices/anatomy.md.
"""
import ast
import csv
from scipy.spatial import cKDTree
import hashlib
import sys
from pathlib import Path

import numpy as np
import trimesh


root = Path(sys.argv[1])
source = Path('src/skeleton.rs').read_text()
rest = np.array(ast.literal_eval(source.split('pub const REST:')[1].split('=')[1].split(';')[0]))
base = np.array(ast.literal_eval(Path('src/anatomy.rs').read_text().split('pub const BASE:')[1].split('=')[1].split(';')[0]))
chains = [s.split() for s in '3350 3327 3198|3352 3322 3303 3193|3354 3325 3306 3196|3356 3326 3292 3197|3358 3323 3304 3194'.split('|')]
carpals='3383 3374 3390 3382 3388 3389 3361 3367'.split()
bones=['3349','3391']+carpals+sum(chains,[])
soft='1466 1469M 1470 1472 1473 1474 1475 1481 1482 1483 1484 1487 1489 1490 1491 1492 1493 1494 1495 1496 1497 1498 1499 1501 1502 1503 1505 1509 1510 1511 1514 1515 1516 1517 1518'.split()

def unit(x): return x/np.linalg.norm(x)
def ease(a,b,t):
    u=np.clip((t-a)/(b-a),0,1)
    return u*u*(3-2*u)
def ends(v):
    c=v.mean(axis=0)
    u=np.linalg.svd(v-c,full_matrices=False)[2][0]
    d=(v-c)@(u if u[1]>0 else -u)
    w=max(1.2,np.ptp(d)*.09)
    return v[d<=d.min()+w].mean(axis=0), v[d>=d.max()-w].mean(axis=0)

geo={}; faces={}; names={}; sha={}
for k in bones+soft:
    p=root/('FJ'+k+'.obj')
    lines=p.read_text().splitlines()
    assert '4.3' in lines[1] and 'FJ'+k == lines[2].split()[-1]
    sha[k]=hashlib.sha256(p.read_bytes()).hexdigest()
    names[k]=lines[6].split(': ',1)[-1]
    vertices=np.array([x.split()[1:4] for x in lines if x.startswith('v ')],float)[:,[0,2,1]]*-1
    indices=np.array([[int(i.split('/')[0])-1 for i in x.split()[1:]] for x in lines if x.startswith('f ')])
    if k.endswith("M") and np.mean(vertices[:,0]) < 0:
        vertices[:,0]*=-1
        indices=indices[:,::-1]
    obj=trimesh.Trimesh(vertices, indices, process=True)
    geo[k]=np.array(obj.vertices)
    faces[k]=np.array(obj.faces)

# Map each phalanx in its own rigid frame, with a single rest-length calibration.
# The thumb starts with the metacarpal; the four fingers also use a CMC pivot.
def frame(axis,palm):
    y=unit(axis); x=unit(np.cross(y,palm))
    return np.stack((x,y,np.cross(x,y)),axis=1)
drivers=[]
for d,chain in enumerate(chains):
    pairs=[ends(geo[k]) for k in chain]
    src=[pairs[0][0]]+[(x[1]+y[0])/2 for x,y in zip(pairs,pairs[1:])]+[pairs[-1][1]]
    dst=np.vstack((base[d],rest[d])) if d else rest[d].copy()
    dst[-1]+=unit(dst[-1]-dst[-2])*2.0
    for j,k in enumerate(chain):
        a,b=src[j:j+2]; c,e=dst[j:j+2]
        u=frame(b-a,[0,0,1] if d else [-.82,.0,.57])
        w=frame(e-c,[0,0,1] if d else [-.76,.64,.1])
        affine=w@np.diag([.98,np.linalg.norm(e-c)/np.linalg.norm(b-a),.98])@u.T
        drivers.append((k,a,b,c,affine,2+4*d+j+int(d==0)))
# Relative to the carpus, the radius/ulna lie on an oblique axis.
wrist=np.array([253.,-810.,116.])
fore=frame(np.array([30.,222.,49.]),[0,0,1])
def arm(v):
    return (v-wrist)@fore*np.array([.96,1.065,.92])+[0,0,-1.7]
def fit(k,v):
    n=len(v);weights=np.zeros((n,22))
    if k in bones[:10]:
        weights[:,0]=1.
        return arm(v),weights
    spans=[];projections=[]
    for name,a,b,c,transform,bone in drivers:
        vec=unit(b-a)
        t=np.clip((v-a)@vec,0,np.linalg.norm(b-a))
        near=a+t[:,None]*vec
        spans.append(np.sum((v-near)**2,axis=1))
        projections.append((v-a)@transform.T+c)
        if k==name:
            weights[:,bone]=1
            return projections[-1],weights
    # Interpolate the transforms of nearby rays. Keep distal tendons on
    # their respective digit, even when fingers spread apart.
    dist=np.stack(spans,axis=1)
    sigma=4.4+5.1*ease(-705,-775,v[:,1])
    aff=np.exp(-(dist-dist.min(axis=1)[:,None])/(2*sigma[:,None]**2))
    if 'pollicis' in names[k]:
        aff[:,3:]*=.04
    aff/=aff.sum(1)[:,None]
    coverage=ease(-800,-760,v[:,1])
    aff*=coverage[:,None]
    weights[:,0]=1.-coverage
    points=arm(v)*weights[:,0,None]
    for j,driver in enumerate(drivers):
        weights[:,driver[-1]]=aff[:,j]
        points+=projections[j]*aff[:,j,None]
    return points,weights

def material(k,v):
    y=v[:,1]
    if k in bones:return np.zeros(len(v)),0
    intrinsic=k in '1466 1469M 1470 1481 1482 1483 1501 1509 1510 1511 1514 1515'.split()
    if intrinsic:
        return ease(48.,103.,y)*.82,4
    extensor='extensor' in names[k] or k=='1484'
    group=3 if extensor else (2 if k in ['1475','1499'] else 1)
    if k in ['1503','1505','1474','1516']:return np.zeros(len(v)),5
    junction=-104. if k in ['1502','1496','1490','1489','1475'] else -65.
    return ease(junction-28,junction+28,y),group

records=[]; triangles=[]; entries=[]; offset=0
for k in bones+soft:
    v,w=fit(k,geo[k])
    tendon,group=material(k,v)
    # Local muscle cross-section centre for activation-dependent thickening.
    axis=int(np.argmax(np.ptp(v,axis=0)))
    section=np.round(v[:,axis]/8).astype(int)
    centre=np.stack([np.average(v[np.abs(section-s)<=1],axis=0) for s in np.unique(section)])
    radial=v-centre[np.searchsorted(np.unique(section),section)]
    radial[:,axis]=0
    if not group:radial[:]=0
    ids=np.argsort(-w,axis=1)[:,:4]
    blend=np.take_along_axis(w,ids,axis=1)
    blend/=blend.sum(1)[:,None]
    # 16 floats: xyz, drivers[4], weights[4], group, tendon mix, radial.xyz.
    if k in bones[:10]:
        ids[:,0]=22+bones.index(k)
    records.append(np.column_stack((v,ids,blend,np.full(len(v),group),tendon,radial)))
    triangles.append(faces[k]+offset)
    entries.append(['FJ'+k,names[k],offset,len(v),len(faces[k]),sha[k]])
    offset+=len(v)
# Calibrate the envelope to the target skin in the bind pose. Reduce the
# forearm girth and centre it on the measured section centreline.
allpts=np.vstack(records)
points=allpts[:,:3]
gain=ease(-25.,-123.,points[:,1])
points[:,0]+=gain*(6.5-.145*points[:,0])
points[:,2]+=gain*(-6.4-.113*points[:,2])
with open('assets/right.bin','rb') as source_file:
    ns,nf=np.fromfile(source_file,'<u4',2).astype(int)
    skin=np.fromfile(source_file,'<f4',ns*10).reshape(-1,10)[:,:3]
    quad=np.fromfile(source_file,'<u4').reshape(-1,4)
a,b,c,d=skin[quad].transpose(1,0,2)
centres=(a+b+c+d)*.25
normals=np.cross(c-a,d-b)
normals/=np.linalg.norm(normals,axis=1)[:,None]
tree=cKDTree(centres)
for _ in range(4):
    distances,index=tree.query(points,k=4)
    weights=(1./(.8+distances**2))[:,:,None]
    normal=(normals[index]*weights).sum(1)
    normal/=np.linalg.norm(normal,axis=1)[:,None]
    centre=(centres[index]*weights).sum(1)/weights.sum(1)
    inset=np.where(allpts[:,11]==0.,1.45,1.75)
    depth=np.maximum(0.,((points-centre)*normal).sum(1)+inset)
    points-=normal*(depth*ease(-248.,-220.,points[:,1]))[:,None]*.72
# Cache the local influence of muscle bellies under each skin vertex.
# No force from the bony regions or tendon ends. This is a reduced coupling.
influence=np.zeros((ns,3))
for j,group in enumerate([[1,2],[3],[4]]):
    muscle=np.isin(allpts[:,11],group)&(allpts[:,12]<.44)
    distances,_=cKDTree(points[muscle]).query(skin,k=5)
    near=np.mean(distances,axis=1)
    influence[:,j]=np.exp(-(near/10.)**2)
influence.astype('<f4').tofile('assets/envelope.bin')
with open('assets/atlas.bin','wb') as f:
    np.array([offset,len(np.vstack(triangles)),sum(len(faces[k]) for k in bones)],'<u4').tofile(f)
    allpts.astype('<f4').tofile(f)
    np.vstack(triangles).astype('<u4').tofile(f)
with open('assets/atlas.csv','w') as f:
    writer=csv.writer(f,lineterminator='\n')
    writer.writerow(['object','name','start','vertices','triangles','sha256'])
    writer.writerows(entries)
