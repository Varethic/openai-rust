#!/usr/bin/env python3
"""Reproduce the frozen exact complement of v0.14 generated literal cases."""
from pathlib import Path
import argparse,json,subprocess
import AuditParity as Audit
import InventoryRemainingGenerated as Inventory
import RenderSpecialMultipartCases as Special
import RenderManualMediaCases as Manual

def Generate(repo,archive,noticeCatalog=None):
    source=noticeCatalog or repo/"docs/DeprecationNotices.json"
    notices={row["operation"]:row["message"] for row in json.loads(source.read_text(encoding="utf8"))["rows"]}
    selection=json.loads((repo/"docs/PinnedRemainingLiteralSelection.json").read_text(encoding="utf8"))
    doc=json.loads(Audit.Json(Inventory.Generate(repo,archive,selection)))
    if (doc["remaining"],len(doc["rows"]),len(doc["cases"]),len(doc["unrendered"]))!=(179,178,46,1):
        raise ValueError("Remaining exact source matrix drift")
    files={};mapped=set()
    for name,renderer in (("PinnedSpecialMultipartCases",Special),("PinnedManualMediaCases",Manual)):
        source,manifest=renderer.Generate(doc,notices)
        current={row["upstream"] for row in manifest["rows"]}
        if mapped & current:raise ValueError("Duplicate native mapping")
        mapped|=current
        formatted=subprocess.run(["rustfmt","--emit","stdout","--edition","2024","--config","skip_children=true"],input=source.encode(),stdout=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
        files["tests/"+name+".rs"]=formatted
        files["docs/"+name+".json"]=Audit.Json(manifest)
    if mapped!={row["upstream"] for row in doc["rows"]}:raise ValueError("Literal source complement mismatch")
    return files,doc

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--output",type=Path);p.add_argument("--check",action="store_true");p.add_argument("--notice-catalog",type=Path);a=p.parse_args()
    files,doc=Generate(a.repo,a.upstream_archive,a.notice_catalog)
    target=a.output or a.repo
    for rel,text in files.items():
        path=target/rel
        if a.check:
            if path.read_bytes()!=text.encode():raise ValueError("Remaining literal fixture drift "+rel)
        else:
            path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
    print("Exact source groups",len(doc["cases"]),"source definitions",len(doc["rows"]),"nonliteral",len(doc["unrendered"]))
if __name__=="__main__":Main()
