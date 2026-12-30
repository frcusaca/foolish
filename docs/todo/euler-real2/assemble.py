import re
h=open("results.md").read().split("## L. Raw")[0]
rows=[l.rstrip('\n').split('\t') for l in open('scaling/ladder.tsv')]+[l.rstrip('\n').split('\t') for l in open('ladders2.log') if l.count('\t')>5]
t='## L. Raw ladder rows (this binary)\n\nproblem, bound, expected, got, seconds, peak KB, steps, slots, climb_branes, pattern_matches (TIMEOUT rows: box in seconds)\n\n| '+' | '.join(['problem','bound','expected','got','seconds','peak KB','steps','slots','climb_branes','pattern_matches'])+' |\n|'+'---|'*10+'\n'
for r in rows: t+='| '+' | '.join(r+['']*(10-len(r)))+' |\n'
t+='''
## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: second real-bound Euler measurement with the climb, search-cost and self-mention fixes; finding that the nested-call fix is not in this branch; ranking of next engine work.
'''
open('results.md','w').write(h+'\n'+t)
