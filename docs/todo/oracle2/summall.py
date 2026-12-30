import json,collections,sys
cl=['MATCH','RESOLVED','WRONG','NK','ALARM','PANIC','HANG','PENDING','WAITVAL']
c=collections.Counter(); tot=collections.Counter(); allr=[]
for d in sys.argv[1:]:
    for l in open(d+'/results.jsonl'):
        r=json.loads(l); allr.append(r); c[(r['fam'],r['class'])]+=1
fams=sorted({r['fam'] for r in allr})
print('| fam |',' | '.join(cl),'| total |'); print('|'+'---|'*(len(cl)+2))
for f in fams:
    row=[c.get((f,k),0) for k in cl]; print('|',f,'|',' | '.join(map(str,row)),'|',sum(row),'|')
row=[sum(v for (f,k),v in c.items() if k==kk) for kk in cl]
print('| **all** |',' | '.join(map(str,row)),'|',len(allr),'|')
