#!/usr/bin/env python3
"""Deterministic positive/negative candidate fixtures for exact route locations."""
import argparse, collections, json
from pathlib import Path
from GenerateWireFixtures import MakeSampler, MISSING


def Locations(op):
    for stage in ("body","query","result","events"):
        shape=op[stage]
        if shape is None:continue
        if stage=="body" and shape.get("variants"):
            for branch in shape["variants"]:
                yield ("StreamingBody" if branch["mode"]=="stream" else "Body"),branch
        elif shape.get("variants"):
            for branch in shape["variants"]:yield stage.capitalize(),branch
        else:yield ("Event" if stage=="events" else stage.capitalize()),shape



def MakeDeepResultSampler(nodes):
    """Bounded deep representative samples, including nonempty collections.
    Keep the existing shallow sampler for required recursive base cases and
    non-JSON branches. Never invent a value for an uninhabitable rule.
    """
    shallow=MakeSampler(nodes)
    def Result(rule,levels):
        work=0
        def Walk(idx,seen,depth):
            nonlocal work
            work+=1
            if idx in seen or len(seen)>64 or work>50000:return MISSING
            if depth<=0:return shallow(idx,seen,False)
            n=nodes[idx];kind=n["kind"];branch=seen|{idx}
            if kind=="ref":return Walk(n["target"],branch,depth)
            if kind=="union":
                nullable=MISSING
                for arm in n["arms"]:
                    v=Walk(arm,branch,depth)
                    if v is not MISSING and v is not None:return v
                    if v is None:nullable=None
                return nullable
            if kind=="array":
                v=Walk(n["item"],branch,depth-1)
                if v is MISSING:v=shallow(n["item"],branch,False)
                return [] if v is MISSING else [v]
            if kind=="tuple":
                values=[Walk(a,branch,depth-1) for a in n["items"]]
                if any(v is MISSING for v in values):return shallow(idx,seen,False)
                return values
            if kind=="map":
                key=shallow(n["key"],branch,False)
                value=Walk(n["value"],branch,depth-1)
                if value is MISSING:value=shallow(n["value"],branch,False)
                return {key:value} if isinstance(key,str) and value is not MISSING else {}
            if kind=="record":
                result={}
                # Satisfy required fields first even if optional branches reach
                # the bounded work limit.
                for f in sorted(n["fields"],key=lambda field:not field["required"]):
                    value=Walk(f["rule"],branch,depth-1)
                    if value is MISSING and f["required"]:value=shallow(f["rule"],branch,False)
                    if value is MISSING:
                        if f["required"]:return MISSING
                        continue
                    result[f["name"]]=value
                return result
            return shallow(idx,seen,False)
        return Walk(rule,frozenset(),levels)
    return Result

def Generate(catalog):
    sample=MakeSampler(catalog["nodes"]);deepResult=MakeDeepResultSampler(catalog["nodes"]);rows=[];skipped=[];counts=collections.Counter()
    for op in catalog["operations"]:
        for location,shape in Locations(op):
            rule=shape.get("rule");name=op["upstream"]
            if rule is None or shape["reachableUnsupportedRules"] or shape.get("unmapped"):
                skipped.append(dict(operation=name,location=location,mode=shape["mode"],unsupported=shape["reachableUnsupportedRules"]));continue
            minimum=sample(rule);rich=sample(rule,rich=True)
            if minimum is MISSING or rich is MISSING:raise ValueError((name,location,"Uninhabited source shape"))
            if location=="Result":
                for depth in (4,3,2):
                    candidate=deepResult(rule,depth)
                    if candidate is not MISSING and len(json.dumps(candidate,separators=(",",":")) if candidate is not MISSING else "")<=200_000:
                        rich=candidate
                        break
            if len(json.dumps(rich,separators=(",",":")))>200_000:rich=minimum
            rows.append(dict(operation=name,location=location,mode=shape["mode"],minimum=minimum,rich=rich));counts[location]+=1
    if len({(r["operation"],r["location"]) for r in rows})!=len(rows):raise ValueError("Duplicate route fixture")
    return dict(pin=catalog["pin"],counts=dict(sorted(counts.items())),rows=rows,skipped=skipped,caveat="Source annotation exemplars with bounded deep representative JSON result shapes (nonempty collections where inhabitable); not exhaustive union cases, Python defaults/coercion or transport. Explicit non-JSON and unsupported locations skipped.")


if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("catalog",type=Path);p.add_argument("output",type=Path);p.add_argument("--check",action="store_true");a=p.parse_args()
    data=Generate(json.loads(a.catalog.read_text(encoding="utf8")))
    rendered=(json.dumps(data,ensure_ascii=False,separators=(",",":"))+"\n").encode("utf8")
    if a.check:
        if not a.output.is_file() or a.output.read_bytes()!=rendered:raise ValueError("Route wire fixture regeneration mismatch")
    else:a.output.write_bytes(rendered)
    print(json.dumps(dict(counts=data["counts"],rows=len(data["rows"]),skipped=len(data["skipped"]))))
