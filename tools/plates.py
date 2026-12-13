"""Curved nail plates sampled against the same limit surface as the hand."""
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.geometry import barycentric_transform

# Local rest origin, longitudinal direction, dorsal direction and half extents.
site=[
 ((82.0,92.3,26.2),(.55,.83,.07),(.83,-.55,-.13),6.65,7.65),
 ((52.2,171.0,12.7),(.105,.913,.394),(-.02,.4,-.92),5.3,6.55),
 ((17.6,185.7,14.),(.04,.926,.38),(-.04,.4,-.92),5.55,7.0),
 ((-12.8,174.8,19.8),(.031,.90,.44),(-.12,.44,-.9),5.09,6.76),
 ((-49.6,149.,20.5),(-.106,.91,.4),(.18,.4,-.91),4.13,5.28)]
def bind_plates(arm,scene):
    arm.modifiers[0].levels=2
    bpy.context.view_layer.update()
    ref=arm.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    pos=[p.co.copy() for p in ref.vertices]
    tri=[tuple(t.vertices) for t in ref.loop_triangles]
    tree=BVHTree.FromPolygons(pos,tri,all_triangles=True)
    supports=[];coords=[];polys=[];colors=[];heights=[]
    for num,(origin,t,n,rx,ry) in enumerate(site):
        u=Vector(t).normalized()
        h=Vector(n).cross(u).normalized()
        w=u.cross(h).normalized()
        start=len(coords)
        nx,ny=20,24
        for j in range(ny+1):
            b=j/ny
            for i in range(nx+1):
                x=i*2/nx-1
                a=x*(.98-.085*(1-b)**3-.035*b**4)
                y=-.97+1.89*b+.50*x*x*(1-b)-.38*x**4*b
                base=Vector(origin)+h*(a*rx)+u*(ry*y)
                pt,_,index,_=tree.ray_cast((base+16*w)*.01,-w,.225)
                if pt is None:
                    pt,_,index,_=tree.find_nearest(base*.01)
                ids=tri[index]
                bc=barycentric_transform(pt,*[pos[idx] for idx in ids],Vector((1,0,0)),Vector((0,1,0)),Vector((0,0,1)))
                supports.append(ids);coords.append(tuple(bc))
                margin=min(1-abs(x),2*b)
                edge=np.clip(margin/.16,0.,1.)
                lift=(.075+.165*edge+.15*(1.-x*x)+.13*b**9)
                if margin<.001:lift=-.12
                heights.append(lift*.01)
                moon=np.clip(1.-(b+x*x*.15)*6,0,1)
                free=np.clip((b-.917+.049*x*x)*21,0.,1.)
                col=np.array([.52,.208,.177])+moon*np.array([.09,.10,.09])
                col=col*(1-free)+free*np.array([.64,.46,.356])
                col*=.86+.14*edge
                colors.append([*col,1.])
                if j and i:
                    k=start+j*(nx+1)+i
                    polys.append([k-nx-2,k-nx-1,k,k-1])
    mesh=bpy.data.meshes.new('Nails')
    mesh.from_pydata([(0,0,0)]*len(coords),[],polys)
    mesh.update()
    ob=bpy.data.objects.new('Nail plates',mesh);scene.collection.objects.link(ob)
    ob.modifiers.new('Edge softness','SUBSURF').render_levels=1
    for face in mesh.polygons: face.use_smooth=True
    c=mesh.color_attributes.new(name='plate',type='FLOAT_COLOR',domain='POINT')
    c.data.foreach_set('color',np.array(colors,'f').ravel())
    mat=bpy.data.materials.new('Keratin')
    mat.use_nodes=True
    bsdf=mat.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Roughness'].default_value=.345
    bsdf.inputs['Coat Weight'].default_value=.17
    vertex=mat.node_tree.nodes.new('ShaderNodeVertexColor')
    vertex.layer_name='plate'
    mat.node_tree.links.new(vertex.outputs[0],bsdf.inputs[0])
    mesh.materials.append(mat)
    ids=np.array(supports)
    weights=np.array(coords,'f')[:,:,None]
    offsets=np.array(heights,'f')[:,None]
    def update(rod=None):
        bpy.context.view_layer.update()
        src=arm.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        def interp(field):
            buf=np.empty(len(src.vertices)*3,'f')
            src.vertices.foreach_get(field,buf)
            return (buf.reshape(-1,3)[ids]*weights).sum(1)
        points = interp('co') + offsets*interp('normal')
        if rod is not None:
            # The skin solver knows the plate footprint but the raised keratin
            # surface only exists here. Limit that final relief at the barrel.
            axis = rod[3:]
            q = points * 100. - rod[:3]
            radius = q - np.sum(q*axis,axis=1).clip(-73.,68.)[:,None]*axis
            length = np.linalg.norm(radius,axis=1)[:,None]
            points += .01*radius*np.maximum(5.16/np.maximum(length,1e-6)-1.,0.)
        mesh.vertices.foreach_set('co',np.ascontiguousarray(points,'f').ravel())
        mesh.update()
    return update
