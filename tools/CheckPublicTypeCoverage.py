#!/usr/bin/env python3
"""Exact source-qualified type reference/canonical declaration crosswalk, not runtime parity."""
from __future__ import annotations
import argparse,ast,collections,json,re,tarfile
from pathlib import Path
import AuditParity as audit
import GeneratePublicTypes as generate

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--regen",action="store_true");a=p.parse_args()
    if audit.Sha(a.upstream_archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Archive pin mismatch")
    def J(path):return json.loads(path.read_text(encoding="utf8"))
    docs=a.repo/"docs";inventory={row["upstream"] for row in J(docs/"TypeInventory.json")["types"]}
    ledger={row["upstream"]:row for row in J(docs/"TypeBindings.json")["rows"]}
    seen=set();cohorts=[];states=collections.Counter();trees={}
    with tarfile.open(a.upstream_archive) as tar:
        for contract in sorted(docs.glob("*Public*TypeContracts.json")):
            data=J(contract);name=data["cohort"]
            if data["pin"]!=audit.Pin or data["archiveSha256"]!=audit.ArchiveSha:raise ValueError("Contract pin drift")
            config=docs/(name+"Cohort.json");settings=J(config);refs=settings["references"];sourceFile=generate.SourceFile(settings)
            maps={row["upstream"]:row for row in data["publicTypeMappings"]}
            unresolved={row["upstream"]:row for row in data["unreconciled"]}
            if set(refs)!=set(maps)|set(unresolved) or set(maps)&set(unresolved) or len(refs)!=len(set(refs)):raise ValueError("Cohort set mismatch "+name)
            if seen & set(refs) or not set(refs)<=inventory:raise ValueError("Duplicate/unknown indexed refs "+name)
            seen|=set(refs)
            fixtures={f["upstream"]:f for f in data["fixtures"]}
            if set(fixtures)!=set(maps):raise ValueError("Fixture map mismatch")
            source=audit.ReadRepoSource(a.repo,sourceFile,"src",allowModelCrates=True)
            tests=(a.repo/"tests"/(name+"TypeTests.rs")).read_text(encoding="utf8")
            for ref,row in maps.items():
                canonical,symbol=row["canonical"].rsplit(":",1)
                if canonical not in trees:
                    member=tar.extractfile(audit.Prefix+canonical)
                    if member is None:raise ValueError("Missing source canonical "+canonical)
                    trees[canonical]=ast.parse(member.read().decode())
                names=set()
                for node in trees[canonical].body:
                    if isinstance(node,ast.ClassDef):names.add(node.name)
                    elif isinstance(node,ast.AnnAssign) and isinstance(node.target,ast.Name):names.add(node.target.id)
                    elif isinstance(node,ast.Assign):names|={target.id for target in node.targets if isinstance(target,ast.Name)}
                if symbol not in names:raise ValueError("Canonical declaration missing "+ref)
                native=row["rustType"];fixture=fixtures[ref]["test"]
                if not re.search(r"\bpub\s+(?:struct|enum|type)\s+"+re.escape(native)+r"\b",source):raise ValueError("Rust binding missing "+ref)
                if not re.search(r"\bfn\s+"+re.escape(fixture)+r"\s*\(",tests):raise ValueError("Native fixture missing "+ref)
                published=ledger.get(ref)
                if not published or any(published.get(k)!=row[k] for k in ("upstream","canonical","rustType","status")) or published["rustFile"]!=sourceFile:
                    raise ValueError("Published mapping drift "+ref)
                states[row["status"]]+=1
            for ref in unresolved:
                if ref in ledger:raise ValueError("Unresolved ref incorrectly credited "+ref)
            if a.regen:
                files,_=generate.Generate(a.repo,a.upstream_archive,config)
                for rel,text in files.items():
                    if (a.repo/rel).read_bytes()!=text.encode():raise ValueError("Cohort bytes drift "+rel)
            cohorts.append({"cohort":name,"indexedReferences":len(refs),"mapped":len(maps),"unresolved":len(unresolved),"records":data["recordCount"],"enums":data["enumCount"],"unions":data["unionCount"],"aliases":data["aliasCount"],"dynamicPaths":len(data["dynamicFallbacks"])})
    if not set(ledger)<=inventory:raise ValueError("Unknown ledger types")
    print(audit.Json(dict(pin=audit.Pin,inventory=len(inventory),publishedMapped=len(ledger),publishedMissing=sorted(inventory-set(ledger)),strictCohorts=cohorts,strictMapped=sum(states.values()),strictStatuses=dict(states),strictRegenChecked=a.regen,caveat="Source-qualified declaration mapping only; actual native fixture execution and semantic behavior are separate.")),end="")
if __name__=="__main__":Main()
