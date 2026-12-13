"""Measure the skin-to-barrel gap on the actual Blender subdivision stack."""
import bpy, numpy as np,sys
from pathlib import Path
path=Path(sys.argv[sys.argv.index('--')+1])
scene=bpy.context.scene
with open(Path(__file__).resolve().parents[1]/'assets/right.bin','rb') as h:
    n,k=np.fromfile(h,'<u4',2)
    v=np.fromfile(h,'<f4',n*10).reshape(-1,10)
    f=np.fromfile(h,'<u4',k*4).reshape(-1,4)
m=bpy.data.meshes.new('Skin')
m.from_pydata((v[:,:3]*.01).tolist(),[],f.tolist())
m.update()
o=bpy.data.objects.new('Hand',m);scene.collection.objects.link(o)
o.modifiers.new('Subdivision','SUBSURF').levels=2
attr=m.attributes.new('digit','FLOAT_VECTOR','POINT')
attr.data.foreach_set('vector',np.ascontiguousarray(v[:,3:6]).ravel())
seq=np.fromfile(path.with_suffix('.bin'),'<f4').reshape(-1,n,3)
track=np.loadtxt(path.with_suffix('.csv'),delimiter=',')
force=np.loadtxt(str(path)+'-trace.csv',delimiter=',',skiprows=1)[:,6:9]
records=[]
for j,(frame,rod) in enumerate(zip(seq,track)):
    m.vertices.foreach_set('co',np.ascontiguousarray(frame*.01).ravel());m.update()
    bpy.context.view_layer.update()
    evaluated=o.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    if j==0:
        xyz=np.empty(len(evaluated.vertices)*3,'f')
        evaluated.attributes['digit'].data.foreach_get('vector',xyz)
        groups=[np.where(field>.82)[0] for field in xyz.reshape(-1,3).T]
    evaluated.vertices.foreach_get('co',xyz)
    out=[]
    for group in groups:
        p=xyz.reshape(-1,3)[group]*100-rod[:3]
        projected=(p*rod[3:]).sum(1).clip(-68,68)
        d=np.linalg.norm(p-projected[:,None]*rod[3:],axis=1)-5
        out.append(d.min())
    records.append(out)
np.savetxt(str(path)+'-clearance.csv',records,delimiter=',',header='thumb_mm,index_mm,middle_mm')
for i in range(3):
    a=np.array(records)[:,i];mask=force[:,i]>0
    print(i,'active',mask.sum(),'min,max',a[mask].min(),a[mask].max(),'all min',a.min(),'at',a.argmin())
    print(' '.join('%.2f'%x for x in a[22:55]))
