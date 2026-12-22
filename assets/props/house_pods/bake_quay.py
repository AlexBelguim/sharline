"""Bake the local reflection probe in Blender after the quay_light.ron capture.
Run blender -b --factory-startup -P assets/props/house_pods/bake_quay.py.
"""
from pathlib import Path
import math
import struct
import numpy as np
import bpy

game = Path(__file__).resolve().parents[3] / 'game'
out = game/'assets/models/house'
src = game/'target/lisle-probe'

def read(face):
    image=bpy.data.images.load(str(src/(face+'.png')))
    n=image.size[0]
    px=np.empty(n*n*4,dtype=np.float32)
    image.pixels.foreach_get(px)
    # From a Bevy upright camera with north up at both poles to cube sampler axes.
    rgb=px.reshape(n,n,4)[:,:,:3]
    return rgb if face=='ny' else rgb[::-1,::-1]

env=np.stack([read(f) for f in ('px','nx','py','ny','pz','nz')])
# Recover headroom for the white disk, without counting the sun as a second key light.
env[2]+=np.maximum(0,env[2].min(axis=-1,keepdims=True)-.74)*8

def normalise(x):
    return x/np.linalg.norm(x,axis=-1,keepdims=True)

def directions(n):
    v,u=(np.mgrid[:n,:n]+.5)*2/n-1
    a=np.ones_like(u)
    return normalise(np.array([[a,-v,-u],[-a,-v,u],[u,a,v],[u,-a,-v],[u,-v,a],[-u,-v,-a]])
                     .transpose(0,2,3,1).reshape(-1,3))

def sample(vec):
    d=np.argmax(np.abs(vec),axis=1)
    x,y,z=vec.T
    sign=np.sign(np.choose(d,[x,y,z]))
    f=d*2+(sign<0)
    uv=np.array([np.choose(d,[-z*sign,x,x*sign]),np.choose(d,[-y,z*sign,-y])])
    n=env.shape[1]
    u,v=np.clip(((uv/np.max(np.abs(vec),axis=1)+1)*.5*n).astype(int),0,n-1)
    return env[f,v,u]

def filter_level(n,rough,diffuse=False):
    normals=directions(n)
    axis=np.where(np.abs(normals[:,1:2])>.999, [1.,0.,0.], [0.,1.,0.])
    tangent=normalise(np.cross(normals,axis))
    bitangent=np.cross(normals,tangent)
    acc=np.zeros_like(normals)
    total=0.
    count=1 if rough==0 else (24 if n>=32 else 144)
    for i in range(count):
        u=(i+.5)/count
        phi=i*2.39996323
        # Cosine-weighted diffuse or GGX half vectors with N == V.
        z=math.sqrt(1-u) if diffuse else 2*(1-u)/(1+(rough**4-1)*u)-1
        if z<=0: continue
        v=normals*z+math.sqrt(max(0,1-z*z))*(tangent*math.cos(phi)+bitangent*math.sin(phi))
        weight=1 if diffuse else z
        acc+=sample(v)*weight
        total+=weight
    rgb=acc/total*(.125 if diffuse else 1.12*(1-.82*rough))
    return np.column_stack((rgb,np.ones(len(rgb)))).astype('<f2').tobytes()

def cube(name,n,layers):
    # KTX 2.0, VK_FORMAT_R16G16B16A16_SFLOAT, one cube. Smallest mip stored first.
    dfd=struct.pack('<IIHH4B4B8B',92,0,2,88,1,1,1,0,0,0,0,0,8,0,0,0,0,0,0,0)
    for i,channel in enumerate((0,1,2,15)):
        dfd+=struct.pack('<HBBIff',16*i,15,0xc0|channel,0,-1.,1.)
    off=80+24*len(layers)
    head=struct.pack('<12s13I2Q',b'\xabKTX 20\xbb\r\n\x1a\n',97,2,n,n,0,0,6,len(layers),0,off,len(dfd),0,0,0,0)
    body=dfd+b'\0'*4
    idx=b''
    for level in reversed(layers):
        idx=struct.pack('<3Q',off+len(body),len(level),len(level))+idx
        body+=level
    (out/('quay_'+name+'.ktx2')).write_bytes(head+idx+body)

cube('specular',128,[filter_level(128>>i,i/7) for i in range(8)])
cube('diffuse',16,[filter_level(16,1,True)])
