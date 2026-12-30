# Writes vst/installer/THIRD-PARTY-NOTICES.txt: every borrowed part inside Slimehedron.vst3 with its licence text, read
# from the parts themselves. Run after a dependency changes, from the repo root: python vst/tools/gen-notices.py
# Fails on a licence that would stop the plugin being sold (GPL, LGPL, AGPL, MPL...), so it is also the check for that.
import glob, hashlib, os, re, subprocess, sys
OK = {'MIT', 'Apache-2.0', 'Zlib', 'Unicode-3.0', 'CC0-1.0', 'MIT-0', 'BSD-3-Clause', 'BSD-2-Clause', 'ISC', '0BSD'}
tree = subprocess.check_output(['cargo', 'tree', '--manifest-path', 'vst/Cargo.toml', '-p', 'slimehedron-plugin', '--target',
    'x86_64-pc-windows-msvc', '-e', 'normal', '--prefix', 'none', '-f', '{p}|{l}'], text=True)
crates = sorted({l.replace(' (*)', '').replace(' (proc-macro)', '') for l in tree.splitlines() if l.strip()})
reg = glob.glob(os.path.expanduser('~/.cargo/registry/src/*'))
parts, bad = [], []
for l in crates:
    name, lic = l.split('|'); n, v = name.split(' ')[:2]
    if n.startswith('slimehedron'): continue
    if set(re.findall(r'[A-Za-z0-9][\w.\-]*', lic.replace('/', ' OR '))) - {'OR', 'AND'} - OK: bad.append(l)
    fs = [f for r in reg for f in sorted(glob.glob(f'{r}/{n}-{v[1:]}/*')) if re.match(r'(?i)(licen[sc]e|copying|notice)', os.path.basename(f)) and os.path.isfile(f)]
    parts.append((f'{n} {v[1:]}', lic, fs))
D = 'vst/target/vst3/_deps/'
parts += [('VST 3 SDK 3.8.0 (Steinberg)', 'MIT', [D + 'vst3sdk-src/LICENSE.txt']),
          ('clap-wrapper 0.9.1', 'MIT', [D + 'clap-wrapper-src/LICENSE']),
          ('CLAP', 'MIT', [D + 'clap-wrapper-build/cpm/clap/LICENSE']),
          ('MTS-ESP (ODDSound)', '0BSD', ['vst/installer/mts/LICENSE-MTS-ESP.txt']),
          ('Quicksand typeface', 'OFL-1.1', ['vst/installer/licenses/OFL-Quicksand.txt']),
          ('fmt (inside clap-wrapper)', 'MIT', ['vst/installer/licenses/fmt.txt']),
          ('WebView2 loader (Microsoft)', 'BSD-3-Clause', ['vst/installer/licenses/WebView2.txt'])]
if bad: sys.exit('NOT SELLABLE, or a licence nobody has looked at: ' + '; '.join(bad))
texts, out, none = {}, [], []
for name, lic, fs in parts:
    ids = []
    for f in fs:
        t = '\n'.join(x.rstrip() for x in open(f, encoding='utf-8', errors='replace').read().replace('\r\n', '\n').strip().split('\n'))
        ids.append(texts.setdefault(hashlib.sha1(t.encode()).hexdigest(), (len(texts) + 1, t))[0])
    if not ids: none.append(name)
    out.append(f'  {name:<38}{lic:<34}' + (('text ' + ', '.join(map(str, ids))) if ids else 'standard text of that licence'))
head = '''OTHER PEOPLE'S WORK INSIDE SLIMEHEDRON.VST3
==========================================
Slimehedron is (c) 2026 FlahMusic, all rights reserved. These parts of it belong to others and keep their own licences.
Where a part offers a choice ("MIT OR Apache-2.0"), Slimehedron takes the first one that is MIT.

'''
body = head + '\n'.join(out) + '\n' + ''.join(f'\n\n{"-" * 100}\ntext {i}\n{"-" * 100}\n{t}\n' for i, t in texts.values())
open('vst/installer/THIRD-PARTY-NOTICES.txt', 'w', encoding='utf-8', newline='\r\n').write(body)
print(len(parts), 'parts,', len(texts), 'texts; no text of their own:', none)
