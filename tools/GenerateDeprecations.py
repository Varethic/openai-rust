#!/usr/bin/env python3
"""Exact pinned public deprecation notices; source AST only."""
from pathlib import Path
import argparse,ast,hashlib,json,tarfile,collections,subprocess
import AuditParity as audit
import GenerateIndexedResources as g

def Generate(repo,archive):
    if hashlib.sha256(archive.read_bytes()).hexdigest()!=audit.ArchiveSha:raise ValueError("Archive pin mismatch")
    api=json.loads((repo/"docs/ApiInventory.json").read_text(encoding="utf8"))
    rows={};trees={}
    with tarfile.open(archive) as tar:
        for group in ("routes","helpers"):
            for item in api[group]:
                operation=item["upstream"];file=item.get("source")
                if not file:continue
                if file not in trees:trees[file]=ast.parse(tar.extractfile(audit.Prefix+file).read().decode(),filename=file)
                method=operation.rsplit(".",1)[-1]
                for cls in trees[file].body:
                    if not isinstance(cls,ast.ClassDef) or cls.name.startswith("Async") or "WithRawResponse" in cls.name or "WithStreamingResponse" in cls.name:continue
                    for fn in cls.body:
                        if not isinstance(fn,ast.FunctionDef) or fn.name!=method:continue
                        for decorator in fn.decorator_list:
                            if not isinstance(decorator,ast.Call) or g.Last(decorator.func)!="deprecated":continue
                            # PEP 702-only overload decorators category=None do not emit runtime warnings.
                            kw={x.arg:x.value for x in decorator.keywords}
                            category=kw.get("category")
                            if isinstance(category,ast.Constant) and category.value is None:continue
                            if category is not None and g.Last(category)!="DeprecationWarning":raise ValueError("Unmapped runtime warning category "+operation)
                            if not decorator.args:raise ValueError("Missing notice message "+operation)
                            message=ast.literal_eval(decorator.args[0])
                            if not isinstance(message,str):raise ValueError("Notice not literal "+operation)
                            row=rows.setdefault(operation,dict(operation=operation,kind=group.removesuffix("s"),source=file,message=message,lines=[]))
                            if row["message"]!=message or row["source"]!=file:raise ValueError("Conflicting notices "+operation)
                            if fn.lineno not in row["lines"]:row["lines"].append(fn.lineno)
    notices=[rows[k] for k in sorted(rows)]
    manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,rows=notices,
        caveat="Source runtime deprecation messages only; not an assertion about current hosted endpoint availability or automatic Rust runtime diagnostics.")
    lines=["// Exact pinned public source runtime deprecations.",
      "#[derive(Clone, Copy, Debug, PartialEq, Eq)]","pub struct DeprecationNotice {","    pub operation: &'static str,","    pub message: &'static str,","}",
      "pub static Notices: &[DeprecationNotice] = &["]
    for r in notices:
        lines.append(f"DeprecationNotice {{operation:{g.RustString(r['operation'])},message:{g.RustString(r['message'])}}},")
    lines+=["];","pub fn OperationDeprecation(operation:&str)->Option<&'static DeprecationNotice>{",
      "Notices.binary_search_by(|n|n.operation.cmp(operation)).ok().and_then(|idx|Notices.get(idx))","}","pub type DeprecationObserver = std::sync::Arc<dyn Fn(DeprecationNotice) + Send + Sync + 'static>;"]
    return manifest,"\n".join(lines)+"\n"
if __name__=="__main__":
 p=argparse.ArgumentParser();p.add_argument("--repo",type=Path,required=True);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--out",type=Path,required=True);p.add_argument("--check",action="store_true");args=p.parse_args()
 manifest,source=Generate(args.repo,args.upstream_archive)
 formatted=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],input=source.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
 files={"docs/DeprecationNotices.json":audit.Json(manifest),"src/Deprecation.rs":formatted}
 for rel,text in files.items():
    path=args.out/rel
    if args.check:
      if path.read_bytes()!=text.encode():raise ValueError("Notice regeneration drift: "+rel)
    else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
 print("Exact notice names",len(manifest["rows"]),dict(collections.Counter(r["kind"] for r in manifest["rows"])))
