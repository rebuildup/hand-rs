"""Right hand art direction in rest space, dimensions in millimetres."""
import numpy as np
def smooth(lo,hi,x):
    t=np.clip((x-lo)/(hi-lo),0,1)
    return t*t*(3-2*t)
def bell(x,center,width):
    return np.exp(-((x-center)/width)**2)
# MCP, PIP, DIP, tip. Each triplet is longitudinal position, x and z.
digits=[
    [(92,31,1),(137,45,1),(161,51,9),(181,53,14)],
    [(96,10,0),(145,14,0),(171,16,7),(196,18,15)],
    [(92,-12,2),(136,-13.5,4),(162,-12,14),(185,-12,21)],
    [(84,-33,8),(119,-46,13),(140,-49,18),(158,-50,21)]]
def relief(v,w):
    x,y,z=v.T.copy()
    dorsal=smooth(1,-10,z)
    palm=smooth(4,18,z)
    # Styloids and the distal radius, two sides at different heights.
    v[:,0]+=-2.35*bell(y,-11,10)*smooth(-20,-30,x)+1.0*bell(y,2,13)*smooth(21,32,x)
    v[:,2]-=dorsal*(1.8*bell(x,-22,6)*bell(y,-10,10)+1.4*bell(x,21,10)*bell(y,3,14))
    # Distinct forearm masses and subcutaneous ulnar border.
    a=np.arctan2(z+4,x)
    masses=bell(y,-154,70)*(2.4*np.cos(2.9*a-.5+y*.008)+1.3*np.cos(5*a-y*.009))
    v[:,0]+=np.cos(a)*masses*smooth(-16,-80,y)
    v[:,2]+=np.sin(a)*masses*smooth(-16,-80,y)
    v[:,2]+=palm*(2.4*bell(x,24,16)*bell(y,37,20)+1.9*bell(x,-23,11)*bell(y,46,34)-1.6*bell(x,0,16)*bell(y,51,26))
    v[:,2]-=dorsal*(2.8*bell(x,30,13)*bell(y,51,25)+1.6*bell(x,-26,10)*bell(y,42,24))
    for i,seg in enumerate(digits):
        yy,cx,cz=np.array(seg).T
        c=np.interp(y,yy,cx)
        depth=np.interp(y,yy,cz)
        k=yy[0]
        lateral=x-c
        # Dorsal knuckle, groove immediately proximal to it, tendon sheath.
        center=cx[0]*(.39+.61*(y/k))
        v[:,2]-=dorsal*(3.45*bell(lateral,0,8.3)*bell(y,k,8.0)
                     -0.73*bell(lateral,0,6)*bell(y,k-10,4)
                     +1.22*bell(x,center,3.5)*bell(y,k-28,36))
        # Taper phalanges while keeping the bony ends and fleshy pad.
        u=smooth(k+4,k+23,y)*w[:,i+1]
        size=1+u*(-.109+.145*bell(y,yy[1],5.5)+.092*bell(y,yy[2],4.4)+.053*bell(y,yy[3]-8,6))
        v[:,0]+=lateral*(size-1)
        v[:,2]+=(z-depth)*(size-1)*.68
        v[:,2]+=u*(smooth(depth+1,depth+6,z)*(1.05*bell(y,yy[1]-12,10)+.85*bell(y,yy[3]-8,6)-.86*bell(y,yy[1],2.3)-.67*bell(y,yy[2],1.9))-
                  smooth(depth-1,depth-6,z)*(1.3*bell(y,yy[1],5)+.68*bell(y,yy[2],3.5)))
    return v
