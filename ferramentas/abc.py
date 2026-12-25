import sys,zlib,struct,re,collections
b=zlib.decompress(open(sys.argv[1],'rb').read()[8:]); n=b[0]>>3; p=(5+4*n+7)//8+4
while 1:
    h=struct.unpack('<H',b[p:p+2])[0];p+=2;t,l=h>>6,h&63
    if l==63:l=struct.unpack('<I',b[p:p+4])[0];p+=4
    if t==82:x=b[p:p+l];break
    p+=l
q=x.index(b'\0',4)+1+4
def u():
    global q
    r=s=0
    while 1:
        c=x[q];q+=1;r|=(c&127)<<s;s+=7
        if c<128 or s>=35:return r&0xffffffff
def sk(k):
    global q
    q+=k
def pool(f):
    c=u();return [None]+[f() for _ in range(c-1)]
ints=pool(u);uints=pool(u)
def D():
    v=struct.unpack('<d',x[q:q+8])[0];sk(8);return v
dbl=pool(D)
def Sx():
    l=u();s=x[q:q+l].decode('utf8','replace');sk(l);return s
st=pool(Sx)
def N():
    k=x[q];sk(1);return (k,u())
ns=pool(N);nss=pool(lambda:[u() for _ in range(u())])
def M():
    k=x[q];sk(1)
    if k in(7,13):a=u();return (st[u()],)
    if k in(15,16):return (st[u()],)
    if k in(17,18):return ('?',)
    if k in(9,14):a=st[u()];u();return (a,)
    if k in(27,28):u();return ('?',)
    if k==29:u();[u() for _ in range(u())];return ('Vector',)
    raise Exception(k)
mn=[('*',)]+pool(M)[1:]
def meth():
    pc=u();u();[u() for _ in range(pc)];nm=u();f=x[q];sk(1)
    if f&8:
        OPT[len(OPT)]=0;o=[]
        for _ in range(u()):o.append((u(),x[q]));sk(1)
        DEF[CUR[0]]=o
    if f&128:[u() for _ in range(pc)]
    return st[nm] if nm else ''
OPT={};DEF={};CUR=[0];nm=u();ms=[]
for z in range(nm):CUR[0]=z;ms.append(meth())
for _ in range(u()):
    u();c=u();[u() for _ in range(2*c)]
own={}
def traits(o):
    for _ in range(u()):
        a=mn[u()][0];k=x[q];sk(1);kk=k&15
        if kk in(0,6):
            u();u()
            if u():sk(1)
        else:
            u();v=u()
            if kk!=4:own[v]=f'{o}.{a}'
        if k&64:[u() for _ in range(u())]
nc=u();cn=[]
for _ in range(nc):
    a=mn[u()][0];u();f=x[q];sk(1)
    if f&8:u()
    [u() for _ in range(u())];own[u()]=a+'.<init>';traits(a);cn.append(a)
for a in cn:own[u()]=a+'.<static>';traits(a)
for _ in range(u()):own[u()]='script';traits('script')
A1={4,5,6,8,0x40,0x41,0x42,0x49,0x53,0x55,0x56,0x58,0x59,0x5a,0x5d,0x5e,0x5f,0x60,0x61,0x62,0x63,0x65,0x66,0x68,0x6a,0x6c,0x6d,0x6e,0x6f,0x80,0x86,0x92,0x94,0xb2,0xc2,0xc3,0xf0,0xf1,0x25,0x2c,0x2d,0x2e,0x2f,0x31}
A2={0x32,0x43,0x44,0x45,0x46,0x4a,0x4c,0x4e,0x4f}
bodies={}
for _ in range(u()):
    m=u();[u() for _ in range(4)];L=u();e=q+L;ins=[]
    while q<e:
        o=x[q];sk(1);a=()
        if o in A1:a=(u(),)
        elif o in A2:a=(u(),u())
        elif o==0x24:a=(struct.unpack('b',x[q:q+1])[0],);sk(1)
        elif 0x0c<=o<=0x1a:a=(int.from_bytes(x[q:q+3],'little',signed=True),);sk(3)
        elif o==0x1b:sk(3);a=(u(),);sk(3*(a[0]+1))
        elif o==0xef:sk(1);u();sk(1);u()
        ins.append((o,a))
    q=e
    for _ in range(u()):[u() for _ in range(5)]
    traits('act');bodies[m]=ins
names=[own.get(m,f'anon{m}') for m in bodies]
MN={0x46,0x4a,0x4c,0x4f,0x4e,0x45,0x5d,0x60,0x61,0x66,0x68,0x5e}
def uses(rx):
    r={}
    for m,ins in bodies.items():
        h=[mn[a[0]][0] for o,a in ins if o in MN and mn[a[0]][0] and re.fullmatch(rx,mn[a[0]][0])]
        if h:r[own.get(m,f'anon{m}')]=dict(collections.Counter(h))
    return r
def dis(name):
    for m,ins in bodies.items():
        if own.get(m)==name:
            out=[]
            for o,a in ins:
                if o in MN:out.append(f'{o:02x}:{mn[a[0]][0]}'+(f'/{a[1]}' if len(a)>1 else ''))
                elif o==0x2f:out.append(str(dbl[a[0]]))
                elif o==0x2c:out.append(repr(st[a[0]]))
                elif o==0x2d:out.append(str(ints[a[0]]))
                elif o in(0x24,0x25):out.append(str(a[0]))
                else:out.append(f'{o:02x}'+(str(list(a)) if a else ''))
            print('\n==',name,' '.join(out)[:2600])
if __name__=='__main__':
    print('classes',len(cn),'metodos',len(bodies));print([c for c in cn if len(c)<30][:260])
    for r in ['random','getTimer','Timer','Step','domain|url|loaderInfo']:print('\nUSA',r,uses(r))
    for c in dict.fromkeys(own.get(m,'').split('.')[0] for m in bodies if any(o in MN and mn[a[0]][0]=='Step' for o,a in bodies[m])):
        print('\nCLASSE',c,[n for n in names if n.startswith(c+'.')])
    for n in uses('Step'):dis(n)
