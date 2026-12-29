import numpy as np,json
rng=np.random.default_rng(42)
# Fit a readout on a small recurrent reservoir. Training input consists only
# of random band-limited noise and synthetic test oscillators.
h=12
w=rng.normal(0,.15,(4*h,1+h))
b=np.zeros(4*h)
b[:h]=2.
b[h:2*h]=np.linspace(-4,3,h)
b[2*h:3*h]=rng.uniform(-.22,.22,h)
b[3*h:]=2.
w[2*h:3*h,0]=np.array([.3,1,2,4,8,12,.5,2,5,10,3,7])
w[:h,0]*=3
N=192
prev=np.zeros((N,h));cell=prev.copy()
osc=rng.uniform(.005,.5,N)
amp=rng.uniform(.04,.9,N)**2
signal=np.zeros(N);dc=signal.copy();heat=dc.copy();lo=dc.copy()
Xs=[];Ys=[]
for i in range(700):
 signal=.83*signal+.25*rng.normal(size=N)
 x=amp*(np.sin(i*osc)+signal)
 dc+=.045*(x-dc)
 z=4.2*(x-.35*dc)
 heat+=.056*(np.abs(z)-heat)
 v=np.tanh(z/(1+.24*heat)+.12)-np.tanh(.12)
 lo+=.68*(v-lo)
 target=.42*lo
 def step(inp,hidden,state):
  gates=np.c_[inp,hidden]@w.T+b
  I,F,G,O=np.split(gates,4,axis=1)
  cell=state/(1+np.exp(-F))+np.tanh(G)/(1+np.exp(-I))
  return np.tanh(cell)/(1+np.exp(-O)),cell
 prev,cell=step(x,prev,cell)
 if i>60:
  Xs.append(np.c_[prev,np.ones(N)]);Ys.append(target)
X=np.vstack(Xs);Y=np.concatenate(Ys)
head=np.linalg.solve(X.T@X+np.eye(h+1)*.001,X.T@Y)
for i in range(500):prev,cell=step(np.zeros(N),prev,cell)
head[-1]=-prev[0]@head[:-1]
print('fit residual',np.sqrt(np.mean((X@head-Y)**2)),head)
model=dict(version='0.5.4',architecture='LSTM',sample_rate=48000,metadata=dict(name='Copper Bloom'),config=dict(input_size=1,hidden_size=h,num_layers=1),weights=np.r_[w.flatten(),b,prev[0],cell[0],head].astype('f').tolist())
open('src/copper.nam','w').write(json.dumps(model,separators=(',',':')))
