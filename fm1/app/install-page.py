#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-FlahMusic
"""The page that puts a build on an FM-1, on this pc only: fm1-base's own installer (web/installer.html, MPL-2.0) around
one of our packages.   python3 install-page.py FILE.fwsc [--no-serve]   then http://localhost:8767/install/ in Chrome or
Edge. downloads/FM-1's .bat files run it. Everything it makes goes in ~/fm1w/slimehedron/install."""
import functools, hashlib, http.server, json, os, re, shutil, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
BASE = Path(os.environ.get("FM1BASE", HERE.parents[2] / "FM1 LYRA/vendor/fm1-base"))
OUT = Path.home() / "fm1w/slimehedron/install"
sys.path.insert(0, str(BASE / "tools")); sys.dont_write_bytecode = True
from make_site import MBOOT_VERSION, product_of, strip_module

pkg = Path(sys.argv[1]); raw = pkg.read_bytes(); product = product_of(raw)
wild = product.startswith("FM-1_52")
if not re.fullmatch(r"FM-1_5[12]\d{6}", product) or b"FELUCCA-LOADER-1" not in raw:
    sys.exit(f"{pkg} is not a Slimehedron build for this page ({product})")
if OUT.exists():
    shutil.rmtree(OUT)
(OUT / "install").mkdir(parents=True); (OUT / "firmware").mkdir()
shutil.copy(pkg, OUT / "firmware" / "slimehedron.fwsc")
boot = BASE / "web/m-bootloader" / f"fm1-uboot-{MBOOT_VERSION}.fwsc"
shutil.copy(boot, OUT / "firmware"); shutil.copy(BASE / "web/m-bootloader/LICENSE", OUT / "firmware/m-bootloader-LICENSE.txt")
lib = "\n".join(strip_module((BASE / "web" / f).read_text(encoding="utf-8")) for f in ("fm1ports.js", "fm1pkg.js", "fm1ota.js"))
meta = json.dumps({"version": f"{int(product[7:9])}.{int(product[9:11])}", "product": product, "pkg": "../firmware/slimehedron.fwsc", "backup": False, "res": None,
                   "boot": {"pkg": "../firmware/" + boot.name, "version": MBOOT_VERSION, "sha256": hashlib.sha256(boot.read_bytes()).hexdigest()}})
html = (BASE / "web/installer.html").read_text(encoding="utf-8")
name = "Slimehedron WILD" if wild else "Slimehedron"
for k, v in (("RES", ""), ("RES_JA", ""), ("NAME", name), ("REPO", "https://slimehedron.invalid/"), ("REPO_SHORT", "slimehedron"),
             ("LICENSE", "all rights reserved"), ("CREDITS", "")):
    html = html.replace("{{" + k + "}}", v)
html = html.replace("/*LIB*/", lib).replace("/*META*/", meta).replace("/*APP*/", "null")
left = re.findall(r"\{\{[A-Z_]+\}\}", html)
if left:
    sys.exit("the installer page has places this script does not know: " + " ".join(sorted(set(left))))
(OUT / "install/index.html").write_text(html, encoding="utf-8")
print(f"{name} {product}: http://localhost:8767/install/")
if "--no-serve" not in sys.argv:
    http.server.ThreadingHTTPServer(("127.0.0.1", 8767), functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(OUT))).serve_forever()
