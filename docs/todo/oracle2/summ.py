import json,collections,sys
rs=[json.loads(l) for l in open(sys.argv[1]+'/results.jsonl')]
c=collections.Counter((r['fam'],r['class']) for r in rs)
fams=sorted({r['fam'] for r in rs}); cl=['MATCH','RESOLVED','WRONG','NK','ALARM','PANIC','HANG','PENDING','WAITVAL']
print('fam',*cl,'total')
for f in fams: print(f,*[c.get((f,k),0) for k in cl],sum(c.get((f,k),0) for k in cl))
print('ALL',*[sum(v for (f,k),v in c.items() if k==kk) for kk in cl],len(rs))
if len(sys.argv)>2:
    for r in rs:
        if r['class']==sys.argv[2]: print(r['id'],r['got'],r['exp'])
