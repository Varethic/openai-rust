#!/usr/bin/env python3
"""Replay exact literal positive route tests from the pinned source AST.

Only ordinary generated route methods with static source arguments and known
portable assertions enter the candidate matrix. Native fixtures exercise actual
typed, buffered raw and owned-open modes, exact request fields and language
header. Credit for a whole definition is separate and requires native pass;
dynamic response types, skipped checks and Python warnings remain partial.
"""
from __future__ import annotations
import argparse,ast,hashlib,json,re,subprocess,tarfile
from pathlib import Path
from urllib.parse import quote
import AuditParity as audit
import GenerateIndexedResources as g
import GeneratePinnedPathCases as paths

def Flatten(key,value):
    if value is None:return []
    if isinstance(value,list):return sum((Flatten(key,v) for v in value),[])
    if isinstance(value,dict):return sum((Flatten(f"{key}[{k}]",v) for k,v in sorted(value.items())),[])
    return [(key,str(value).lower() if isinstance(value,bool) else str(value))]
# Only the four actual source-qualified nested compaction aliases observed
# in this pinned fixture set; don't rename arbitrary metadata or raw JSON keys.
COMPACTION={
    "client.beta.agents.create":(("compaction",),"src/openai/types/beta/agent_create_params.py","Compaction"),
    "client.beta.agents.update":(("compaction",),"src/openai/types/beta/agent_update_params.py","Compaction"),
    "client.beta.agents.sessions.create":(("agent","compaction"),"src/openai/types/beta/agents/session_create_params.py","AgentCompaction"),
    "client.beta.agents.automations.update":(("target","agent","compaction"),"src/openai/types/beta/agents/automation_target_param.py","AutomationTargetParamNewSessionAgentCompaction"),
}
def MapLiteralAliases(graph,name,params):
    if name not in COMPACTION:return []
    path,file,cls=COMPACTION[name]
    value=params
    for key in path:
        if not isinstance(value,dict) or key not in value:return []
        value=value[key]
    if not isinstance(value,dict) or "async_" not in value:return []
    resolved=graph.Resolve(file,cls)
    if not resolved or graph.Fields(*resolved)["async_"]["wire"]!="async" or "async" in value:
        raise ValueError("Nested compaction wire alias drift")
    value["async"]=value.pop("async_")
    return [dict(path=".".join(path+("async_",)),wire="async",canonical=file+":"+cls)]
def Mode(call):
    path=ast.unparse(call.func)
    return "raw" if ".with_raw_response." in path else "open" if ".with_streaming_response." in path else "direct"
def Assertions(node):
    # Every asserted material condition is recognized explicitly. Record
    # any unusual assertion/deprecation/skip rather than granting credit.
    observed=[];unmapped=[]
    for n in ast.walk(node):
        if isinstance(n,ast.Assert):
            expr=ast.unparse(n.test)
            if expr in ("response.is_closed is True","not response.is_closed","cast(Any, response.is_closed) is True"):
                observed.append("closure")
            elif re.fullmatch(r"response\.http_request\.headers\.get\(['\"]X-Stainless-Lang['\"]\) == ['\"]python['\"]",expr):
                observed.append("language")
            elif re.fullmatch(r"\w+ is None",expr):observed.append("unit")
            else:unmapped.append(expr)
        elif isinstance(n,ast.Call):
            name=g.Last(n.func)
            if name=="assert_matches_type":observed.append("typed")
            elif name in ("warns","deprecated","skip","xfail") and ast.unparse(n.func).startswith("pytest."):unmapped.append(ast.unparse(n.func))
    for dec in node.decorator_list:
        if ("skip" in ast.unparse(dec) or "xfail" in ast.unparse(dec)):unmapped.append(ast.unparse(dec))
    return sorted(set(observed)),sorted(set(unmapped))
def Generate(repo,archive,*,strictStable=False,strictContracts=None):
    if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Pin mismatch")
    routes={}
    prefixes=("StrictStable",) if strictStable else ("Indexed","Admin","Extra")
    fileStem="PinnedStrictStableCases" if strictStable else "PinnedOrdinaryCases"
    testStem="PinnedStrictStable" if strictStable else "PinnedOrdinary"
    for prefix in prefixes:
        contract=strictContracts if strictStable and strictContracts else repo/f"docs/{prefix}RouteContracts.json"
        for op in json.loads(contract.read_text(encoding="utf8"))["operations"]:
            routes[op["upstream"]]=dict(op,module=prefix+"Resources")
    behavior=json.loads((repo/"docs/BehaviorInventory.json").read_text(encoding="utf8"))["tests"]
    candidates={r["upstream"]:r for r in behavior if r["scope"]=="generated-resource" and any(part in r["upstream"] for part in ("::test_method_","::test_raw_response_","::test_streaming_response_"))}
    if strictStable:
        previouslyUnrendered={row["upstream"] for row in json.loads((repo/"docs/PinnedOrdinaryCases.json").read_text(encoding="utf8"))["unrendered"]}
        candidates={key:row for key,row in candidates.items() if key in previouslyUnrendered}
    cases={};eligible={};unrendered={}
    with tarfile.open(archive) as tar:
        graph=g.Graph(tar,1);trees={};signatures={}
        for key,row in sorted(candidates.items()):
            try:
                f=row["file"]
                if f not in trees:trees[f]=ast.parse(tar.extractfile(audit.Prefix+f).read().decode())
                _,className,test=key.split("::")
                n=next(n for c in trees[f].body if isinstance(c,ast.ClassDef) and c.name==className for n in c.body if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) and n.name==test)
                calls=[c for c in ast.walk(n) if isinstance(c,ast.Call) and paths.Chain(c.func) in routes]
                if len(calls)!=1:raise ValueError("Not exactly one covered ordinary resource call")
                call=calls[0];name=paths.Chain(call.func);op=routes[name]
                if name not in signatures:signatures[name]=paths.Signature(graph,op)
                args=signatures[name];values={}
                if len(call.args)>len(args):raise ValueError("Unmapped positional args")
                for k,v in zip(args,call.args):values[k]=ast.literal_eval(v)
                for kw in call.keywords:
                    if kw.arg is None or kw.arg in values:raise ValueError("Expanded or duplicate arguments")
                    values[kw.arg]=ast.literal_eval(kw.value)
                pathValues={k:values.pop(k) for k in op["pathArgs"]}
                if not all(isinstance(v,str) and v for v in pathValues.values()):raise ValueError("Nonliteral/empty path")
                fields={f["name"]:f["wire"] for f in op["fields"]}
                if set(values)-set(fields):raise ValueError("Unsupported option or unknown parameter")
                if values.get("stream")==True:raise ValueError("Explicit SSE source variant separately reviewed")
                params={fields[k]:value for k,value in values.items()}
                aliases=MapLiteralAliases(graph,name,params)
                path=op["path"]
                for k,v in pathValues.items():path=path.replace("{"+k+"}",quote(v,safe="-._~"))
                query=list(op["fixed"])+sum((Flatten(k,params[k]) for k in op["queryKeys"] if k in params),[])
                expectedBody={k:params[k] for k in op["bodyKeys"] if k in params} if op["bodyKeys"] else None
                beta=op.get("fixedBeta") or ",".join(params.get("openai-beta",[])) or None
                mode=Mode(call);observed,unmapped=Assertions(n)
                if not observed and op["responseType"]!="()":
                    raise ValueError("Source test assertions not recognized")
                record=dict(route=name,pathValues=pathValues,params=params,expectedPath="/v1"+path,expectedQuery=query,expectedBody=expectedBody,accept=op.get("fixedAccept","application/json"),beta=beta,idempotency=params.get("idempotency_key"))
                if aliases:record["sourceAliases"]=aliases
                identifier=hashlib.sha256(audit.Json(record).encode()).hexdigest()[:16]
                cases[identifier]=record
                eligible[key]=dict(case=identifier,mode=mode,observed=observed,unmapped=unmapped,boolCompleteCandidate=(not unmapped and op["responseExact"] and bool(observed)))
            except (ValueError,KeyError,StopIteration,SyntaxError,TypeError) as e:unrendered[key]=str(e)
    # Shard deterministically to bound native monomorphization/link load.
    shards=[[] for _ in range(4)];mapping={}
    for index,(identifier,r) in enumerate(sorted(cases.items())):
        op=routes[r["route"]]; shard=index%4;test=testStem+identifier.upper()
        namespace=op["module"].removesuffix("Resources")
        name=g.Pascal(op["operation"]);resource=("client.StrictStable()." if strictStable else "client.")+".".join(g.Pascal(x)+"()" for x in op["group"].split("."))
        arg=", ".join(g.RustString(r["pathValues"][k]) for k in op["pathArgs"])
        lines=[f"#[tokio::test] async fn {test}()->TestResult {{"]
        constructor='openai::Config::AdminOnly("fixture")?' if namespace=="Admin" else 'openai::Config::New("fixture")?'
        if op["fields"]:
            lines+=[f"let params:{namespace}::{op['requestName']}=serde_json::from_str({g.Raw(r['params'])})?;"]
            arg+=(", " if arg else "")+"&params"
        response=g.Raw(op["responseSample"]);typ=op["responseType"];empty=typ=="()"
        # Result expression uses native inferred type for direct, but raw/open
        # parse needs actual type aliases resolved in the module namespace.
        # All generated record/enum symbols start Gen; page wrappers are root.
        parseType=re.sub(r"\b(Gen\w+)\b",namespace+r"::\1",typ)
        lines+=[f"let response=if {str(empty).lower()}{{\"\"}}else{{{response}}};"]
        def wire():
            return f"CheckPinnedWire(mock.Finish()?,{g.RustString(op['method'])},{g.RustString(r['expectedPath'])},serde_json::from_str({g.Raw(r['expectedQuery'])})?,serde_json::from_str({g.Raw(r['expectedBody'])})?,serde_json::from_str({g.Raw(r['beta'])})?,({g.RustString(r['accept'])},serde_json::from_str({g.Raw(r['idempotency'])})?))?;"
        fx=f"let mock=Mock::New(response)?;let client=mock.ClientWith({constructor})?;"
        rawDecode="raw.Parse::<()>()?;" if empty else f"let decoded:{parseType}=raw.Parse()?;"
        streamDecode='serde_json::from_slice::<()>(if bytes.is_empty(){b"null"}else{&bytes})?;' if empty else f"let decoded:{parseType}=serde_json::from_slice(if bytes.is_empty(){{b\"null\"}}else{{&bytes}})?;"
        checkDecode=f"CheckDecoded(serde_json::to_value({'()' if empty else 'decoded'})?,serde_json::from_str({response})?)?;"
        lines+=[fx,f"{'' if empty else 'let value='}{resource}.{name}({arg}).await?;",f"CheckDecoded(serde_json::to_value({'()' if empty else 'value'})?,serde_json::from_str({response})?)?;",wire(),
                fx,f"let plan={resource}.Prepare{name}({arg})?;",
                "let raw=plan.SendRaw(&client).await?;assert_eq!(raw.Body(),response.as_bytes());",
                rawDecode,checkDecode,wire(),
                fx,"let mut body=plan.OpenRaw(&client).await?;assert!(!body.IsClosed());let mut bytes=vec![];while let Some(part)=body.Next().await?{bytes.extend(part);}",
                "assert_eq!(bytes,response.as_bytes());assert!(body.IsClosed());",streamDecode,checkDecode,wire(),"Ok(())","}"]
        shards[shard]+=lines
        mapping[identifier]=dict(test=test,testFile=f"tests/{fileStem}{shard+1}.rs")
    files={}
    prefix=['#[allow(dead_code)]#[path="IndexedSupport/mod.rs"]mod IndexedSupport;','use IndexedSupport::*;','use openai::IndexedResources as Indexed;','use openai::AdminResources as Admin;','use openai::ExtraResources as Extra;','use openai::{IndexedPage,IndexedNextPage,IndexedList};','use serde_json::Value;']
    if strictStable:
        prefix=[x for x in prefix if not any(x.startswith("use openai::"+p+"Resources as") for p in ("Indexed","Admin","Extra"))]
        prefix.append("use openai::StrictStableResources as StrictStable;")
    def fmt(text):return subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],cwd=repo,input=text.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
    if not strictStable:shards[0].append(r'#[test]fn PinnedOrdinaryExactJsonNumberComparison(){use serde_json::json;assert!(PinnedWireEqual(&json!({"x":[1,-2,0]}),&json!({"x":[1.0,-2.0,0.0]})));assert!(!PinnedWireEqual(&json!(9007199254740993u64),&json!(9007199254740992.0)));assert!(!PinnedWireEqual(&json!(true),&json!(1)));assert!(!PinnedWireEqual(&json!({"x":null}),&json!({})));}')
    for index,lines in enumerate(shards):
        body="\n".join(lines)
        imports=[x for x in prefix if not x.startswith("use openai::{")]
        if strictStable and not re.search(r"\bValue\b",body):imports=[x for x in imports if x!="use serde_json::Value;"]
        pageTypes=[kind for kind in ("IndexedPage","IndexedNextPage","IndexedList") if re.search(r"\b"+kind+r"\b",body)]
        if pageTypes:imports.append("use openai::{"+",".join(pageTypes)+"};")
        files[f"tests/{fileStem}{index+1}.rs"]=fmt("\n".join(imports+lines))
    manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,eligible=[dict(upstream=key,**entry,**mapping[entry["case"]]) for key,entry in sorted(eligible.items())],cases=[dict(**r,**mapping[key]) for key,r in sorted(cases.items())],
        unrendered=[dict(upstream=key,reason=reason) for key,reason in sorted(unrendered.items())],caveat="Candidate source literal coverage, not released behavior evidence. Only actual passed fixture cases may count. Whole-definition candidate requires modeled output and every portable source assertion; synthetic provider responses, Python-specific modes and source wire differences are disclosed.")
    files[f"docs/{fileStem}.json"]=audit.Json(manifest)
    return files,manifest
from InstrumentDeprecationFixtures import Apply

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--check",action="store_true");p.add_argument("--strict-stable",action="store_true");p.add_argument("--strict-contracts",type=Path);p.add_argument("--output",type=Path);p.add_argument("--notice-selection",type=Path);a=p.parse_args()
    files,m=Generate(a.repo,a.upstream_archive,strictStable=a.strict_stable,strictContracts=a.strict_contracts)
    files=Apply(files,a.repo,a.notice_selection)
    out=a.output or a.repo
    for rel,value in files.items():
        path=out/rel
        if a.check:
            if path.read_bytes()!=value.encode():raise ValueError("Pinned ordinary case drift "+rel)
        else:
            path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(value.encode())
    print("Candidate literal source defs",len(m["eligible"]),"unique native cases",len(m["cases"]),"whole-definition candidates",sum(x["boolCompleteCandidate"] for x in m["eligible"]),"unrendered",len(m["unrendered"]))
if __name__=="__main__":Main()
