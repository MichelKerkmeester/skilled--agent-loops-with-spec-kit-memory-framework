#!/usr/bin/env python3
"""Rename the CLI hub: paths (git mv, shallowest first), symlink targets, then text."""
import os, subprocess, sys
OLD='cli-external-orchestration'; NEW='system-cli-orchestration'
PROGRAM_OLD='specs/'+OLD+'/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename'
VARIANTS=[(OLD,NEW),('cli external orchestration','system cli orchestration'),
          ('CLI EXTERNAL ORCHESTRATION','SYSTEM CLI ORCHESTRATION'),
          ('CLI External Orchestration','System CLI Orchestration'),
          ('CLI external orchestration','System CLI orchestration')]
def git(*a, **k): return subprocess.run(['git',*a],check=True,capture_output=True,text=True,**k).stdout
mode=sys.argv[1]
if mode=='paths':
    while True:
        files=git('ls-files','-z').split('\0')
        best=None
        for f in files:
            parts=f.split('/')
            for i,p in enumerate(parts):
                if OLD in p:
                    cand='/'.join(parts[:i+1])
                    if best is None or cand.count('/')<best.count('/') or (cand.count('/')==best.count('/') and cand<best): best=cand
                    break
        if best is None: break
        parent,base=os.path.split(best)
        dest=os.path.join(parent,base.replace(OLD,NEW))
        if os.path.exists(dest): sys.exit(f'collision: {dest}')
        git('mv',best,dest); print('mv',best,'->',dest)
elif mode=='links':
    for line in git('ls-files','-s','-z').split('\0'):
        if not line.startswith('120000'): continue
        path=line.split('\t',1)[1]; t=os.readlink(path)
        if OLD in t:
            nt=t.replace(OLD,NEW); os.remove(path); os.symlink(nt,path); git('add',path); print('link',path,'->',nt)
elif mode=='text':
    # This program's own docs describe the rename, so they keep the old name.
    prog_new=PROGRAM_OLD.replace('specs/'+OLD,'specs/'+NEW)
    out=subprocess.run(['git','grep','-l','-I','-i','-E','cli[ -]external[ -]orchestration'],capture_output=True,text=True).stdout.split('\n')
    n=0
    for f in filter(None,out):
        if os.path.islink(f): continue
        if f.startswith(prog_new+'/') and (f.endswith('.md') or '/scratch/' in f): continue
        s=open(f,encoding='utf-8',errors='surrogateescape').read(); o=s
        for a,b in VARIANTS: s=s.replace(a,b)
        if s!=o: open(f,'w',encoding='utf-8',errors='surrogateescape').write(s); n+=1
    print('rewrote',n,'files')
