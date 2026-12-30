"""Collect notices for icons and Rust dependencies in the Windows builds."""
import json, subprocess
from pathlib import Path
def cargo(*args):
    return subprocess.check_output(['cargo',*args],text=True)
deps=set()
for target in ('x86_64-pc-windows-gnu',):
    for line in cargo('tree','--locked','--prefix','none','--target',target,'-e','normal').splitlines():
        deps.add(tuple(line.split()[:2]))
index=[]
texts={}
for pkg in json.loads(cargo('metadata','--locked','--format-version','1','--filter-platform','x86_64-pc-windows-gnu'))['packages']:
    key=pkg['name']+' '+pkg['version']
    if (pkg['name'],'v'+pkg['version']) not in deps or not pkg['source']:continue
    root=Path(pkg['manifest_path']).parent
    index.append(f"{key}   {pkg['license'] or ''}   {pkg['repository'] or ''}")
    for path in sorted(root.iterdir()):
        if path.is_file() and path.name.upper().startswith(('LICENSE','LICENCE','NOTICE','COPYING','UNLICENSE','COPYRIGHT')):
            text=path.read_text(errors='replace').strip()
            if text:texts.setdefault(text,[]).append(key)
Path('NOTICE.txt').write_text('FontCrate · GPUI Kit · Windows x64\nSQLite · public domain\n'+'\n'.join(index)+'\n\n'+'\n\n'.join(', '.join(names)+'\n'+text for text,names in texts.items()))
