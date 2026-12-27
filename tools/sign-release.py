#!/usr/bin/env python3
"""Sign a DivineCord installer so the in-app updater accepts it.

    pip install cryptography
    python tools/sign-release.py DivineCordSetup-0.9.0.exe 0.9.0 path/to/update-private.key

Writes DivineCordSetup-0.9.0.exe.sha256 and DivineCordSetup-0.9.0.exe.sig next to it.
Upload all three files to the GitHub release.
"""
import hashlib
import pathlib
import sys

from cryptography.hazmat.primitives.asymmetric import ed25519

if len(sys.argv) != 4:
    sys.exit(__doc__)
exe, version, keyfile = sys.argv[1:4]
data = pathlib.Path(exe).read_bytes()
sha = hashlib.sha256(data).hexdigest()
seed = bytes.fromhex(pathlib.Path(keyfile).read_text().split()[0])
key = ed25519.Ed25519PrivateKey.from_private_bytes(seed)
sig = key.sign(f"DivineCordSetup {version} {sha}".encode()).hex()
name = pathlib.Path(exe).name
pathlib.Path(exe + ".sha256").write_text(f"{sha}  {name}\n")
pathlib.Path(exe + ".sig").write_text(sig + "\n")
print("sha256", sha)
print("signed", name)
