#!/usr/bin/env python3
"""Exact remaining generated resource source literal inventory, no upstream execution."""
from pathlib import Path
import argparse,ast,base64,collections,hashlib,json,sys,tarfile
import AuditParity as audit
import GeneratePinnedPathCases as paths
import GeneratePinnedOrdinaryCases as ordinary
import GenerateIndexedResources as g

def Normalize(value):
    if isinstance(value,bytes):return {"$sourceBytesBase64":base64.b64encode(value).decode()}
    if isinstance(value,(tuple,list)):return [Normalize(x) for x in value]
    if isinstance(value,dict):
        if not all(isinstance(k,str) for k in value):raise ValueError("Non-string literal mapping key")
        return {k:Normalize(v) for k,v in value.items()}
    if value is None or isinstance(value,(str,int,float,bool)):return value
    raise ValueError("Unsupported literal AST value")

def Generate(repo,archive,selection):
    if hashlib.sha256(archive.read_bytes()).hexdigest()!=audit.ArchiveSha:raise ValueError("Archive pin mismatch")
    api=json.loads((repo/"docs/ApiInventory.json").read_text(encoding="utf8"))
    inventory=json.loads((repo/"docs/BehaviorInventory.json").read_text(encoding="utf8"))["tests"]
    selected=set(selection["definitions"])
    if len(selected)!=179 or selection["pin"]!=audit.Pin or selection["archiveSha256"]!=audit.ArchiveSha:raise ValueError("Frozen source selection drift")
    routes={r["upstream"]:r for r in api["routes"]}
    candidates=[r for r in inventory if r["scope"]=="generated-resource" and r["upstream"] in selected]
    if {r["upstream"] for r in candidates}!=selected:raise ValueError("Frozen source IDs no longer match pinned generated scope")
    rows=[];cases={};unrendered=[]
    with tarfile.open(archive) as tar:
        graph=g.Graph(tar,1);trees={};signatures={}
        for item in sorted(candidates,key=lambda r:r["upstream"]):
            key=item["upstream"];parts=key.split("::");file=parts[0];name=parts[-1]
            if file not in trees:trees[file]=ast.parse(tar.extractfile(audit.Prefix+file).read().decode())
            if len(parts)==3:
                cls=parts[1];node=next(n for c in trees[file].body if isinstance(c,ast.ClassDef) and c.name==cls for n in c.body if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) and n.name==name)
            elif len(parts)==2:
                node=next(n for n in trees[file].body if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) and n.name==name)
            else:raise ValueError("Unexpected source test ID")
            calls=[c for c in ast.walk(node) if isinstance(c,ast.Call) and paths.Chain(c.func) in routes]
            if not calls:
                unrendered.append(dict(upstream=key,reason="No indexed literal route call (helper/signature/other assertion)",source=ast.unparse(node)));continue
            ids=[];error=None
            for call in calls:
                op=paths.Chain(call.func)
                try:
                    if op not in signatures:signatures[op]=paths.Signature(graph,routes[op])
                    sig=signatures[op]
                    if len(call.args)>len(sig):raise ValueError("Unmapped positional arguments")
                    params={k:Normalize(ast.literal_eval(v)) for k,v in zip(sig,call.args)}
                    for kw in call.keywords:
                        if kw.arg is None or kw.arg in params:raise ValueError("Unmapped expanded or duplicate arguments")
                        params[kw.arg]=Normalize(ast.literal_eval(kw.value))
                    variant="path" if "test_path_params_" in name else "positive"
                    identity=dict(route=op,params=params,variant=variant)
                    cid=hashlib.sha256(audit.Json(identity).encode()).hexdigest()[:16]
                    if cid in cases and cases[cid]!=identity:raise ValueError("Case collision")
                    cases[cid]=identity;ids.append(cid)
                except (ValueError,TypeError,SyntaxError,KeyError) as exc:
                    error=str(exc);break
            if error:
                unrendered.append(dict(upstream=key,reason=error,source=ast.unparse(node)));continue
            observed,unmapped=ordinary.Assertions(node)
            rows.append(dict(upstream=key,cases=ids,observed=observed,unmapped=unmapped,mode=ordinary.Mode(calls[0]),
                source=ast.unparse(node)))
    used={cid for r in rows for cid in r["cases"]}
    filtered=[dict(case=cid,**cases[cid]) for cid in sorted(used)]
    return dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,caveat="Literal source-only candidates; no native fixture or behavior verification yet.",remaining=len(candidates),cases=filtered,rows=rows,unrendered=unrendered)
