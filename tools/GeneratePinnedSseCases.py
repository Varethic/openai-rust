#!/usr/bin/env python3
"""Exact pinned generated explicit-SSE tests excluded from the ordinary JSON matrix."""
from __future__ import annotations
import argparse,ast,hashlib,json,re,subprocess,tarfile
from pathlib import Path
from urllib.parse import quote
import AuditParity as audit
import GenerateIndexedResources as g
import GeneratePinnedPathCases as paths
import GeneratePinnedOrdinaryCases as ordinary

def Generate(repo,archive,*,strictStable=False):
    if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Pin mismatch")
    routes={}
    prefixes=("StrictStable",) if strictStable else ("Indexed","Admin","Extra")
    stem="PinnedStrictStableSseCases" if strictStable else "PinnedSseCases"
    for prefix in prefixes:
        for op in json.loads((repo/f"docs/{prefix}RouteContracts.json").read_text(encoding="utf8"))["operations"]:
            routes[op["upstream"]]=dict(op,module=prefix+"Resources")
    ordinaryManifest="PinnedStrictStableCases.json" if strictStable else "PinnedOrdinaryCases.json"
    eligible={r["upstream"] for r in json.loads((repo/"docs"/ordinaryManifest).read_text(encoding="utf8"))["unrendered"] if r["reason"]=="Explicit SSE source variant separately reviewed"}
    methods={
        "client.beta.agents.sessions.create":"CreateStream",
        "client.beta.responses.create":"CreateStream",
        "client.beta.responses.retrieve":"RetrieveStream",
        "client.beta.threads.create_and_run":"CreateAndRunStream",
        "client.beta.threads.runs.create":"CreateStream",
        "client.beta.threads.runs.submit_tool_outputs":"SubmitToolOutputsStream",
        "client.completions.create":"CreateStream",
    }
    if strictStable:methods={name:g.Pascal(op["operation"])+"Stream" for name,op in routes.items() if op["stream"]}
    cases={};rows=[];unrendered=[]
    with tarfile.open(archive) as tar:
        graph=g.Graph(tar,1);trees={};signatures={}
        for key in sorted(eligible):
            try:
                f,c,n=key.split("::")
                if f not in trees:trees[f]=ast.parse(tar.extractfile(audit.Prefix+f).read().decode())
                node=next(n1 for cls in trees[f].body if isinstance(cls,ast.ClassDef) and cls.name==c for n1 in cls.body if isinstance(n1,(ast.FunctionDef,ast.AsyncFunctionDef)) and n1.name==n)
                calls=[call for call in ast.walk(node) if isinstance(call,ast.Call) and paths.Chain(call.func) in methods]
                if len(calls)!=1:raise ValueError("Not one stream call")
                call=calls[0];name=paths.Chain(call.func);op=routes[name]
                if name not in signatures:signatures[name]=paths.Signature(graph,op)
                values={}
                for k,v in zip(signatures[name],call.args):values[k]=ast.literal_eval(v)
                for kw in call.keywords:
                    if kw.arg is None or kw.arg in values:raise ValueError("Expanded/duplicate")
                    values[kw.arg]=ast.literal_eval(kw.value)
                if values.get("stream") is not True:raise ValueError("Expected explicit stream")
                pathValues={k:values.pop(k) for k in op["pathArgs"]}
                if not all(isinstance(v,str) and v for v in pathValues.values()):raise ValueError("Nonliteral/empty path")
                fields={f["name"]:f["wire"] for f in op["fields"]}
                if set(values)-set(fields):raise ValueError("Unsupported option")
                params={fields[k]:v for k,v in values.items()}
                aliases=ordinary.MapLiteralAliases(graph,name,params)
                path=op["path"]
                for k,v in pathValues.items():path=path.replace("{"+k+"}",quote(v,safe="-._~"))
                query=list(op["fixed"])+sum((ordinary.Flatten(k,params[k]) for k in op["queryKeys"] if k in params),[])
                expectedBody={k:params[k] for k in op["bodyKeys"] if k in params} if op["bodyKeys"] else None
                beta=op.get("fixedBeta") or ",".join(params.get("openai-beta",[])) or None
                observed,unknown=ordinary.Assertions(node)
                unknown=[x for x in unknown if x not in ("isinstance(stream, _AsyncStream)","isinstance(stream, _Stream)")]
                observed+=["owned SSE"]
                for expr in ast.walk(node):
                    if isinstance(expr,ast.Assert):
                        s=ast.unparse(expr.test)
                        if s.startswith("isinstance(stream, ") and "_Stream" not in s and "_AsyncStream" not in s:unknown.append(s)
                record=dict(route=name,pathValues=pathValues,params=params,expectedPath="/v1"+path,expectedQuery=query,expectedBody=expectedBody,beta=beta,accept="text/event-stream",idempotency=params.get("idempotency_key"))
                if aliases:record["sourceAliases"]=aliases
                identity=hashlib.sha256(audit.Json(record).encode()).hexdigest()[:16];cases[identity]=record
                rows.append(dict(upstream=key,case=identity,mode=ordinary.Mode(call),observed=sorted(set(observed)),unmapped=sorted(set(unknown)),boolCompleteCandidate=not unknown))
            except (ValueError,KeyError,StopIteration,TypeError,SyntaxError) as exc:unrendered.append(dict(upstream=key,reason=str(exc)))
    lines=['#[allow(dead_code)]#[path="IndexedSupport/mod.rs"]mod IndexedSupport;','use IndexedSupport::*;','use openai::IndexedResources as Indexed;','use openai::ExtraResources as Extra;','use openai::SseStream;','use serde_json::{Value,json};']
    if strictStable:lines=[x for x in lines if not x.startswith(("use openai::IndexedResources as", "use openai::ExtraResources as"))]+["use openai::StrictStableResources as StrictStable;"]
    for identity,row in sorted(cases.items()):
        op=routes[row["route"]];prefix=op["module"].removesuffix("Resources")
        method=methods[row["route"]];resource=("client.StrictStable()." if strictStable else "client.")+".".join(g.Pascal(k)+"()" for k in op["group"].split("."))
        arg=", ".join(g.RustString(row["pathValues"][k]) for k in op["pathArgs"])
        if op["fields"]:arg+=(", " if arg else "")+"&params"
        test=("PinnedStrictStableSse" if strictStable else "PinnedSse")+identity.upper();row["test"]=test
        lines+=[f"#[tokio::test]async fn {test}()->TestResult {{",
            f"let params:{prefix}::{op['requestName']}=serde_json::from_str({g.Raw(row['params'])})?;",
            'let fixture=format!("data: {}\\r\\n\\r\\ndata: [DONE]\\r\\n\\r\\n",json!({"fixture":true}));let mock=Mock::Sse(&fixture)?;let client=mock.Client()?;',
            f"let mut stream:SseStream={resource}.{method}({arg}).await?;",
            'assert!(!stream.IsClosed());assert_eq!(stream.NextJson::<Value>().await?,Some(json!({"fixture":true})));stream.Close();assert!(stream.IsClosed());',
            f"CheckPinnedWire(mock.Finish()?,{g.RustString(op['method'])},{g.RustString(row['expectedPath'])},serde_json::from_str({g.Raw(row['expectedQuery'])})?,serde_json::from_str({g.Raw(row['expectedBody'])})?,serde_json::from_str({g.Raw(row['beta'])})?,(\"text/event-stream\",serde_json::from_str({g.Raw(row['idempotency'])})?))?;",
            "Ok(())","}"]
    for row in rows:row["test"]=cases[row["case"]]["test"];row["testFile"]=f"tests/{stem}.rs"
    fmt=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],input="\n".join(lines).encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True,cwd=repo).stdout.decode().replace("\r\n","\n")
    manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,eligible=rows,cases=[dict(case=key,**value) for key,value in sorted(cases.items())],unrendered=unrendered,caveat="Actual typed Rust owned SSE reader, exact source literal request and close assertions; Python separate raw/stream wrappers and deprecation warnings not presumed equivalent. Synthetic event proves ownership/lifecycle, not event model shape.")
    return {f"tests/{stem}.rs":fmt,f"docs/{stem}.json":audit.Json(manifest)},manifest

from InstrumentDeprecationFixtures import Apply

def Main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);parser.add_argument("--upstream-archive",type=Path,required=True);parser.add_argument("--check",action="store_true");parser.add_argument("--strict-stable",action="store_true");parser.add_argument("--output",type=Path);parser.add_argument("--notice-selection",type=Path);args=parser.parse_args()
    files,m=Generate(args.repo,args.upstream_archive,strictStable=args.strict_stable);files=Apply(files,args.repo,args.notice_selection);out=args.output or args.repo
    for name,value in files.items():
        target=out/name
        if args.check:
            if target.read_bytes()!=value.encode():raise ValueError("SSE drift "+name)
        else:target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(value.encode())
    print("SSE source definitions",len(m["eligible"]),"native cases",len(m["cases"]),"whole candidates",sum(row["boolCompleteCandidate"] for row in m["eligible"]),"unrendered",len(m["unrendered"]))
if __name__=="__main__":Main()
