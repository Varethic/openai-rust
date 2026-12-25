#!/usr/bin/env python3
"""Replay exact pure pre-network pinned path-validation test assertions.

Only source tests whose complete material assertions are literal, single
required-field-empty guards are admitted. Native test code exercises both
typed route and raw prepared-plan preflight on a literal loopback endpoint.
No upstream code execution, provider requests or credentials.
"""
from __future__ import annotations
import argparse,ast,hashlib,json,re,subprocess,tarfile
from pathlib import Path
import AuditParity as audit
import GenerateIndexedResources as g

def Chain(node):
    parts=[]
    while isinstance(node,ast.Attribute):
        parts.append(node.attr);node=node.value
    if not isinstance(node,ast.Name) or node.id not in ("client","async_client"):return None
    return "client."+".".join(p for p in reversed(parts) if p not in ("with_raw_response","with_streaming_response"))

def Signature(graph,op):
    _,name=op["upstream"].rsplit(".",1)
    matches=[]
    for cls in graph.Read(op["source"]).body:
        if not isinstance(cls,ast.ClassDef) or cls.name.startswith("Async") or "WithRawResponse" in cls.name or "WithStreamingResponse" in cls.name:continue
        for n in cls.body:
            if not isinstance(n,ast.FunctionDef) or n.name!=name:continue
            if any(isinstance(c,ast.Call) and isinstance(c.func,ast.Attribute) and c.func.attr in ("_get","_post","_delete","_patch","_put","_get_api_list") and isinstance(c.func.value,ast.Name) and c.func.value.id=="self" for c in ast.walk(n)):
                matches.append([x.arg for x in n.args.posonlyargs+n.args.args if x.arg!="self"])
    if len(matches)!=1:raise ValueError("Ambiguous source signature "+op["upstream"])
    return matches[0]

def CallsFor(node):
    # A source function may check multiple path identifiers in separate
    # pytest.raises contexts. No blanket credit if another assertion or call
    # pattern exists outside the admitted pure validation constructs.
    rows=[]
    for statement in node.body:
        if not isinstance(statement,(ast.With,ast.AsyncWith)) or len(statement.items)!=1:return None
        expression=statement.items[0].context_expr
        if not isinstance(expression,ast.Call) or ast.unparse(expression.func)!="pytest.raises" or not expression.args or ast.unparse(expression.args[0])!="ValueError":return None
        match=next((keyword.value for keyword in expression.keywords if keyword.arg=="match"),None)
        if not isinstance(match,ast.Constant) or not isinstance(match.value,str):return None
        pattern=re.fullmatch(r"Expected a non-empty value for `(\w+)` but received ''",match.value)
        if not pattern or len(statement.body)!=1 or not isinstance(statement.body[0],ast.Expr):return None
        call=statement.body[0].value
        if isinstance(call,ast.Await):call=call.value
        if not isinstance(call,ast.Call):return None
        name=Chain(call.func)
        if not name:return None
        rows.append((pattern.group(1),match.value,name,call))
    return rows or None

def Generate(repo,archive,*,strictStable=False,strictContracts=None,warningPaths=False):
    if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Pin mismatch")
    routes={}
    if warningPaths and strictStable:raise ValueError("Choose one path matrix")
    prefixes=("Indexed","Admin","Extra","StrictStable") if warningPaths else ("StrictStable",) if strictStable else ("Indexed","Admin","Extra")
    for prefix in prefixes:
        contract=strictContracts if strictStable and strictContracts else repo/f"docs/{prefix}RouteContracts.json"
        for op in json.loads(contract.read_text(encoding="utf8"))["operations"]:
            routes[op["upstream"]]=dict(op,module=prefix+"Resources")
    behavior=json.loads((repo/"docs/BehaviorInventory.json").read_text())["tests"]
    candidates={r["upstream"]:r for r in behavior if r["scope"]=="generated-resource" and "::test_path_params_" in r["upstream"]}
    if strictStable:
        prior={row["upstream"] for row in json.loads((repo/"docs/PinnedEmptyPathCases.json").read_text(encoding="utf8"))["unrendered"]}
        candidates={key:row for key,row in candidates.items() if key in prior}
    if warningPaths:
        prior={row["upstream"] for row in json.loads((repo/"docs/PinnedStrictStablePathCases.json").read_text(encoding="utf8"))["unrendered"] if row["reason"]=="Not purely literal empty-ID diagnostic"}
        candidates={key:row for key,row in candidates.items() if key in prior}
    eligible={};unrendered={};groups={}
    with tarfile.open(archive) as tar:
        graph=g.Graph(tar,1);trees={};signatures={}
        for key,row in candidates.items():
            try:
                f=row["file"]
                if f not in trees:trees[f]=ast.parse(tar.extractfile(audit.Prefix+f).read().decode())
                _,className,test=key.split("::")
                n=next(n for cls in trees[f].body if isinstance(cls,ast.ClassDef) and cls.name==className for n in cls.body if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) and n.name==test)
                if warningPaths:
                    if len(n.body)!=1 or not isinstance(n.body[0],(ast.With,ast.AsyncWith)) or len(n.body[0].items)!=1 or ast.unparse(n.body[0].items[0].context_expr)!="pytest.warns(DeprecationWarning)":raise ValueError("Not exact deprecation-wrapper and path assertions")
                    n.body=n.body[0].body
                calls=CallsFor(n)
                if not calls:raise ValueError("Not purely literal empty-ID diagnostic")
                rendered=[]
                for field,message,name,call in calls:
                    if name not in routes:raise ValueError("Route lacks generated typed plan")
                    op=routes[name]
                    if name not in signatures:signatures[name]=Signature(graph,op)
                    args=signatures[name];values={}
                    if len(call.args)>len(args):raise ValueError("Unsupported positional source args")
                    for k,v in zip(args,call.args):values[k]=ast.literal_eval(v)
                    for kw in call.keywords:
                        if kw.arg is None or kw.arg in values:raise ValueError("Unsupported expanded source args")
                        values[kw.arg]=ast.literal_eval(kw.value)
                    expectedPaths={k:values.pop(k) for k in op["pathArgs"]}
                    if expectedPaths.get(field)!="" or not all(isinstance(v,str) for v in expectedPaths.values()):raise ValueError("Different path validation shape")
                    byName={f["name"]:f["wire"] for f in op["fields"]}
                    if set(values)-set(byName):raise ValueError("Unsupported non-body options")
                    if values.get("stream")==True:raise ValueError("Explicit stream path requires separate adapter")
                    params={byName[k]:v for k,v in values.items()}
                    record=dict(route=name,field=field,diagnostic=message,pathValues=expectedPaths,params=params)
                    identifier=hashlib.sha256(audit.Json(record).encode()).hexdigest()[:16]
                    rendered.append((identifier,record))
                for identifier,record in rendered:groups[identifier]=record
                eligible[key]=[identifier for identifier,_ in rendered]
            except (ValueError,KeyError,StopIteration,SyntaxError) as error:
                unrendered[key]=str(error)
    lines=["// Source-literal predispatch negative cases. No provider network.","use openai::{Client,Config,Error};","use openai::IndexedResources as Indexed;","use openai::AdminResources as Admin;","use openai::ExtraResources as Extra;","type TestResult=Result<(),Box<dyn std::error::Error>>;"]
    if strictStable:
        lines=[line for line in lines if not any(line.startswith("use openai::"+p+"Resources as") for p in ("Indexed","Admin","Extra"))]
        lines.append("use openai::StrictStableResources as StrictStable;")
    names={}
    for identifier,r in sorted(groups.items()):
        op=routes[r["route"]];test=("PinnedWarningPath" if warningPaths else "PinnedStrictStablePath" if strictStable else "PinnedEmptyPath")+identifier.upper();names[identifier]=test
        module=op["module"].removesuffix("Resources")
        name=g.Pascal(op["operation"])
        resource=("client.StrictStable()." if module=="StrictStable" else "client.")+".".join(g.Pascal(x)+"()" for x in op["group"].split("."))
        arg=", ".join(g.RustString(r["pathValues"][k]) for k in op["pathArgs"])
        lines+=[f"#[tokio::test] async fn {test}()->TestResult {{"]
        constructor='Config::AdminOnly("fixture")?' if module=="Admin" else 'Config::New("fixture")?'
        lines+=[f'let client=Client::New({constructor}.WithBaseUrl("http://127.0.0.1:1/v1")?)?;']
        if op["fields"]:
            lines += [f"let params:{module}::{op['requestName']}=serde_json::from_str({g.Raw(r['params'])})?;"]
            arg+=(", " if arg else "")+"&params"
        diagnostic=g.RustString(r["diagnostic"])
        lines+=[f"assert!(matches!({resource}.Prepare{name}({arg}),Err(Error::InvalidRequest(message)) if message=={diagnostic}));",
                f"assert!(matches!({resource}.{name}({arg}).await,Err(Error::InvalidRequest(message)) if message=={diagnostic}));","Ok(())","}"]
    if warningPaths:
        body="\n".join(lines);lines=[line for line in lines if not any(line.startswith("use openai::"+p+"Resources as ") and not re.search(r"\b"+p+r"::Gen",body) for p in ("Indexed","Admin","Extra"))]
        if "StrictStable::Gen" in body:lines.append("use openai::StrictStableResources as StrictStable;")
    result=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],cwd=repo,input="\n".join(lines).encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
    source=result.stdout.decode().replace("\r\n","\n")
    manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,eligible=[dict(upstream=key,tests=[names[i] for i in identifiers]) for key,identifiers in sorted(eligible.items())],
        cases=[dict(**record,test=names[i]) for i,record in sorted(groups.items())],unrendered=[dict(upstream=key,reason=value) for key,value in sorted(unrendered.items())],
        caveat="Candidates only until exact native gate passes; no credit for omitted or non-pure source assertions.")
    return source,manifest
from InstrumentDeprecationFixtures import Apply

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--check",action="store_true");p.add_argument("--strict-stable",action="store_true");p.add_argument("--warning-paths",action="store_true");p.add_argument("--strict-contracts",type=Path);p.add_argument("--output",type=Path);p.add_argument("--notice-selection",type=Path);a=p.parse_args()
    source,manifest=Generate(a.repo,a.upstream_archive,strictStable=a.strict_stable,strictContracts=a.strict_contracts,warningPaths=a.warning_paths)
    stem="PinnedWarningPath" if a.warning_paths else "PinnedStrictStablePath" if a.strict_stable else "PinnedEmptyPath"
    files={f"tests/{stem}Tests.rs":source,f"docs/{stem}Cases.json":audit.Json(manifest)};files=Apply(files,a.repo,a.notice_selection);out=a.output or a.repo
    for p,value in files.items():
        path=out/p
        if a.check:
            if path.read_bytes()!=value.encode():raise ValueError("Source path-case drift "+p)
        else:
            path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(value.encode())
    print("Pure exact upstream path definitions",len(manifest["eligible"]),"unique native cases",len(manifest["cases"]),"explicit unrendered",len(manifest["unrendered"]))
if __name__=="__main__":Main()
