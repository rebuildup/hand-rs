"""Inverse dynamics for a fingertip-driven ThumbAround. Units 10 mm, 10 ms, 1.2 N."""
import os
os.environ['OPENBLAS_NUM_THREADS']='1'
os.environ['OMP_NUM_THREADS']='1'
import casadi as ca,numpy as np
from math import pi
import sys
N=32
lift=7; land=N-7
g=ca.DM([0,0,-.0981])
I=18.6
o=ca.Opti()
dot=ca.dot
norm=ca.sumsqr
def xyz(x,y,z):return ca.vertcat(x,y,z)
def vec(a,b):
    u=xyz(ca.cos(a)*ca.cos(b),ca.sin(a)*ca.cos(b),ca.sin(b))
    e=xyz(-ca.sin(a),ca.cos(a),0)
    h=ca.cross(u,e)
    return u,e,h
def interval(x,lo,hi):
    o.subject_to(o.bounded(lo,x,hi))
def equals(a,b):
    o.subject_to(a==b)
cost=0
def variable(n,x):
    v=o.variable(n)
    o.set_initial(v,x)
    return v
states=[];controls=[];tracks=[];forces=[];slips=[]
def value(x,start,end):return start+(end-start)*x
for i in range(N+1):
    r=i/N
    th=(r-.09*ca.sin(2*pi*r))*2*pi
    c=variable(3,[-1.55+3.1*r,1.1*ca.cos(th),1.03])
    v=variable(3,[0,0,0])
    a=variable(1,th);b=variable(1,0)
    w=variable(1,.23);l=variable(1,0)
    states.append((c,v,a,b,w,l))
    if i in (0,N):
        equals(v,ca.DM.zeros(3));equals(a,0 if i==0 else 2*pi);equals(b,0)
        equals(w,0);equals(l,0)
    interval(b,-.38,.38);interval(w,-.005,.41)
    cost+=.15*(a-th)**2 + .02*b**2
for i in range(N):
    c,v,a,b,w,l=states[i]
    C,V,A,B,W,L=states[i+1]
    equals(C-c,(v+V)/2);equals(A-a,(w+W)/2);equals(B-b,(l+L)/2)
    u,e,h=vec((a+A)/2,(b+B)/2)
    turn=(a+A)/2
    u_dot=(w+W)/2*ca.cos((b+B)/2)*e+(l+L)/2*h
    net=g;moment=xyz(0,0,0)
    pads=[None]*3;row=[];loads=[]
    for d in range(3):
        active=d==0 or d==1 and (i<2 or i>=land) or d==2 and (i<lift or i>=N-2)
        if not active:
            row.append(ca.DM.zeros(4));loads.append(ca.DM(0));continue
        par=variable(4,[(1.6-3.2*i/N) if d==0 else (3.5 if d==1 and i<2 else (.8 if d==1 else -.8 if i<lift else -3.6)),.65 if d==0 else -2.5,.15,0])
        s,phi,f,fr=ca.vertsplit(par)
        if d==0:
            interval(s,-3.,3.);interval(phi,.19,2.85);interval(f,.012,2.)
            cost+=.08*norm(phi-1.52)+.12*norm(s-(1.65-3.3*i/N))
        else:
            interval(s,-5.,5.);interval(phi,-3.35,.05);interval(f,.002,2.)
        if i==0 or i==N-1:
            shift=1.82 if i==0 else -1.82
            equals(s,shift+[0,2.,-2.35][d])
            if d==0: equals(phi,.71)
            if d==0: equals(f,.51)
        o.subject_to(fr<=.52*f);o.subject_to(fr>=-.52*f)
        n=ca.cos(phi)*e+ca.sin(phi)*h
        force=f*n+fr*u
        net=net+force
        moment=moment+(s*f+.5*fr)*n
        pt=(c+C)/2+s*u
        pad=pt-((1.45 if d==0 else 1.34)-.095*f)*n
        pads[d]=pad
        row.append(par);loads.append(f)
        if d==0:
            cost+=3*norm(pad)
            if lift<=i<land:
                cost+=.85*norm(c[1]-pad[1]+.68)
                cost+=.4*norm(c[0]-pad[0]-1.3*ca.sin((i/N-.5)*3.14))
            interval(pad,-1.6,1.6)
            if i in (0,N-1): equals(pad,ca.DM.zeros(3))
        else:
            side=1 if d==1 else -1
            cost+=.4*norm(pad-xyz(2*side,2.,1.1))
            interval(side*pad[0],.50,4.35)
            interval(pad[1],-.55,4.45);interval(pad[2],-.5,2.4)
            o.subject_to(norm(pad-pads[0])>=1.87**2)
        cost+=.18*f**2+.9*fr**2
    if i==0 or i==N-1:
        equals(V-v,0);equals(W-w,0);equals(L-l,0)
    equals(V-v,net)
    beta=(B+b)/2
    equals(W-w,dot(moment,e)/(I*ca.cos(beta))+2*ca.tan(beta)*((w+W)/2)*((l+L)/2))
    equals(L-l,dot(moment,h)/I-ca.sin(beta)*ca.cos(beta)*((w+W)/2)**2)
    tracks.append(pads);controls.append(row);forces.append(loads)
    if i>0:
        for d in range(3):
            if pads[d] is None or tracks[i-1][d] is None:continue
            diff=pads[d]-tracks[i-1][d]
            cost+=(22 if d==0 else 1.)*norm(diff)
            cost+=.65*norm(row[d]-controls[i-1][d])
            if i>1 and tracks[i-2][d] is not None:
                cost+=(65 if d==0 else 3.)*norm(diff-tracks[i-1][d]+tracks[i-2][d])
            if d==0 and i>lift and i<land-1:
                slip=dot((v+V)/2-diff,u)+.5*dot(u_dot,ca.cos(row[d][1])*e+ca.sin(row[d][1])*h)
                cost+=100*norm(row[d][3]+.36*row[d][2]*ca.tanh(slip/.08))
                slips.append(slip)
o.minimize(cost)
o.solver('ipopt',{'print_time':False,'expand':True},{'max_iter':450,'print_level':4,'tol':1e-8,'acceptable_tol':1e-6})
try: sol=o.solve()
except RuntimeError:
    raise

val=lambda v: np.array(sol.value(v)).reshape(-1)
data=np.array([np.concatenate([val(x) for x in row]) for row in controls])
np.savetxt("assets/forces.csv",data,delimiter=',')
pts=np.array([[val(x) if x is not None else [np.nan]*3 for x in row]for row in tracks])

for i in range(N):
 print(i,' '.join('%4.1f'%v for v in (val(states[i][2])[0]*57.29578,val(states[i][3])[0]*57.29578)),(val(states[i][0])*10).round(1), (pts[i]*10).reshape(-1).round(1),data[i,2::4].round(3))
