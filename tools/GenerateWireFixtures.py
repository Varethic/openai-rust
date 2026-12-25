#!/usr/bin/env python3
"""Deterministic runtime fixture inputs derived from the pinned annotation graph."""
import argparse,json,collections,functools
from pathlib import Path
MISSING=object()

def MakeSampler(nodes):
    def sample(idx,seen=frozenset(),rich=False):
        n=nodes[idx];k=n["kind"]
        if idx in seen or len(seen)>64:return MISSING
        branch=seen|{idx}
        if k=="ref":return sample(n["target"],branch,rich)
        if k in ("unsupported","never"):return MISSING
        if k=="null":return None
        if k=="boolean":return True
        if k=="integer":return 1
        if k=="number":return 0.5
        if k=="string":return "fixture"
        if k=="open":return {"fixture":True}
        if k=="literal":return next((v for v in n["values"] if v is not None),n["values"][0])
        if k=="union":
            results=[sample(a,branch,rich) for a in n["arms"]]
            return next((r for r in results if r is not MISSING and r is not None),next((r for r in results if r is not MISSING),MISSING))
        if k=="array":
            child=sample(n["item"],branch,False) if rich else MISSING
            return [child] if child is not MISSING else []
        if k=="tuple":
            result=[sample(a,branch,False) for a in n["items"]]
            return MISSING if any(v is MISSING for v in result) else result
        if k=="map":
            key=sample(n["key"],branch,False) if rich else MISSING
            value=sample(n["value"],branch,False) if rich else MISSING
            return {key:value} if isinstance(key,str) and value is not MISSING else {}
        if k=="record":
            result={}
            for f in n["fields"]:
                if not f["required"] and not rich:continue
                v=sample(f["rule"],branch,False)
                if v is MISSING:
                    if f["required"]:return MISSING
                    continue
                result[f["name"]]=v
            return result
        raise ValueError(k)
    return sample

def Generate(catalog):
    nodes=catalog["nodes"]
    sample=MakeSampler(nodes)
    @functools.lru_cache(maxsize=None)
    def accepts_null(idx,seen=frozenset()):
        if idx in seen:return False
        n=nodes[idx];k=n["kind"]
        if k in ("null","open"):return True
        if k=="literal":return any(v is None for v in n["values"])
        if k=="ref":return accepts_null(n["target"],seen|{idx})
        if k=="union":return any(accepts_null(i,seen|{idx}) for i in n["arms"])
        return False
    def record_examples(idx,n):
        minimum=sample(idx);rich=sample(idx,rich=True)
        if minimum is MISSING or rich is MISSING:return None
        # Limit fixture size; avoid unrolling large optional recursive subtrees.
        if len(json.dumps(rich,separators=(",",":")))>200_000:rich=minimum.copy()
        required=[f["name"] for f in n["fields"] if f["required"]]
        nullable=[f["name"] for f in n["fields"] if accepts_null(f["rule"])]
        nonnull=[f["name"] for f in n["fields"] if not accepts_null(f["rule"])]
        return dict(rule=idx,canonical=n.get("canonical"),minimum=minimum,rich=rich,
            required=required,nullable=nullable,nonnull=nonnull,extra=n["extra"])
    roots=[];unmade=[]
    for root in catalog["roots"]:
        value=sample(root["rule"],rich=True)
        if value is MISSING:value=sample(root["rule"])
        if value is MISSING:unmade.append(root["reference"]);continue
        if len(json.dumps(value,separators=(",",":")))>200_000:value=sample(root["rule"])
        roots.append(dict(reference=root["reference"],canonical=root["canonical"],value=value))
    records=[];unmade_records=[]
    for i,n in enumerate(nodes):
        if n["kind"]!="record":continue
        result=record_examples(i,n)
        if result is None:unmade_records.append((i,n.get("canonical")));continue
        records.append(result)
    summary=dict(pin=catalog["pin"],rootSamples=len(roots),recordSamples=len(records),requiredNegatives=sum(len(r["required"]) for r in records),
        nullablePositives=sum(len(r["nullable"]) for r in records),nonnullNegatives=sum(len(r["nonnull"]) for r in records),
        rootFailures=unmade,recordFailures=unmade_records,
        caveat="Generated tests exercise strict wire annotations from the pinned source graph, not Pydantic default/coercion semantics or expanded upstream pytest assertions.")
    return dict(**summary,roots=roots,records=records),summary

if __name__=="__main__":
 p=argparse.ArgumentParser();p.add_argument("catalog",type=Path);p.add_argument("output",type=Path);p.add_argument("--check",action="store_true");a=p.parse_args()
 catalog=json.loads(a.catalog.read_text(encoding="utf8"))
 fixtures,summary=Generate(catalog)
 generated=(json.dumps(fixtures,ensure_ascii=False,separators=(",",":"))+"\n").encode("utf8")
 if a.check:
    if not a.output.is_file() or a.output.read_bytes()!=generated:raise ValueError("Wire fixtures regeneration mismatch")
 else:
    a.output.parent.mkdir(parents=True,exist_ok=True)
    a.output.write_bytes(generated)
 print(json.dumps(summary,indent=2,ensure_ascii=False))
