"""Packs the extension (CRX3) and writes the browser's rules that install it: pack-extension.py <extension> <out> <allowed address…>

The key that signs it is made here and forgotten, so nobody can sign another one under its name.
"""

import hashlib
import json
import pathlib
import struct
import subprocess
import sys
import zipfile

source, out, *allowed = sys.argv[1:]
out = pathlib.Path(out)
out.mkdir()


def openssl(*arguments, stdin=b""):
    return subprocess.run(["openssl", *arguments], input=stdin, stdout=subprocess.PIPE, check=True).stdout


def field(number, content):
    """A field of bytes in a protocol buffer."""

    def varint(value):
        low = []
        while value > 127:
            low.append(value & 127 | 128)
            value >>= 7
        return bytes([*low, value])

    return varint(number << 3 | 2) + varint(len(content)) + content


key = pathlib.Path("key.pem")
key.write_bytes(openssl("genpkey", "-algorithm", "RSA", "-pkeyopt", "rsa_keygen_bits:2048"))
public = openssl("pkey", "-in", str(key), "-pubout", "-outform", "DER")
digest = hashlib.sha256(public).digest()[:16]
name = "".join(chr(ord("a") + int(digit, 16)) for digit in digest.hex())

with zipfile.ZipFile("extension.zip", "w") as archive:
    for file in sorted(pathlib.Path(source).iterdir()):
        archive.writestr(zipfile.ZipInfo(file.name), file.read_bytes())
content = pathlib.Path("extension.zip").read_bytes()

signed = field(1, digest)
signature = openssl(
    "dgst", "-sha256", "-sign", str(key), stdin=b"CRX3 SignedData\0" + struct.pack("<I", len(signed)) + signed + content
)
header = field(2, field(1, public) + field(2, signature)) + field(10000, signed)
(out / "way-back.crx").write_bytes(b"Cr24" + struct.pack("<II", 3, len(header)) + header + content)

version = json.loads((pathlib.Path(source) / "manifest.json").read_text())["version"]
(out / "updates.xml").write_text(
    f"""<?xml version="1.0" encoding="UTF-8"?>
<gupdate xmlns="http://www.google.com/update2/response" protocol="2.0">
  <app appid="{name}"><updatecheck codebase="file://{out}/way-back.crx" version="{version}"/></app>
</gupdate>
"""
)
rules = {
    "ExtensionSettings": {
        "*": {"installation_mode": "blocked"},
        name: {"installation_mode": "force_installed", "update_url": f"file://{out}/updates.xml"},
    },
    "URLBlocklist": ["*"],
    "URLAllowlist": [*allowed, f"chrome-extension://{name}"],
}
(out / "rules.json").write_text(json.dumps(rules, indent=2))
