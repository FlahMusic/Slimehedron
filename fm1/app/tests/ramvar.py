#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-FlahMusic
# ramvar.py ELF RAMDUMP SYMBOL [WORDS]: a symbol's words from fm1-emu's FM1_DUMPRAM (1 MiB from 0x1C00000)
import sys, subprocess, struct, os
elf, dump, sym = sys.argv[1:4]; n = int(sys.argv[4]) if len(sys.argv) > 4 else 1
for ln in subprocess.run([os.path.expanduser("~/.jieli/toolchain/common/bin/objdump"), "-t", elf], capture_output=True, text=True).stdout.splitlines():
    p = ln.split()
    if p and p[-1] == sym: a = int(p[0], 16); break
else: sys.exit("no symbol " + sym)
d = open(dump, "rb").read(); off = a - 0x1C00000
print(" ".join(str(x) for x in struct.unpack("<%dI" % n, d[off:off + 4 * n])))
