import os,sys,random
d,n=sys.argv[1],int(sys.argv[2]); random.seed(1)
y=os.path.join(d,'b','yaks'); os.makedirs(y,exist_ok=True)
open(os.path.join(d,'config.yaml'),'w').write('herd: b\n')
open(os.path.join(d,'schema'),'w').write('10\n')
st=['hairy','shaving','shorn','dead']
for i in range(n):
    id=f'b-{i:05x}'
    par=f'b-{random.randrange(i):05x}' if i>10 and random.random()<.6 else None
    f=['---',f'id: {id}',f"title: 'Yak number {i}: do a thing'",f'status: {random.choice(st)}','type: task',f'priority: {random.randint(1,4)}',
       "created: '2026-01-01T00:00:00Z'","updated: '2026-01-02T00:00:00Z'"]
    if par: f.append(f'parent: {par}')
    f+=['tags:','- cli','- tui']
    if i%7==0: f.append('due: 2026-03-01')
    f+=['---','',f'Description of yak {i}, with [a link](/b/yaks/b-00001.md).','','#### 2026-01-02T00:00:00Z','','*gen*','','A note.']
    open(os.path.join(y,id+'.md'),'w').write('\n'.join(f)+'\n')
