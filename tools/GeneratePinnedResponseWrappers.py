#!/usr/bin/env python3
"""Generate exact stable/beta Responses buffered/open wrapper source-case fixtures."""
import argparse, ast, collections, hashlib, io, json, pathlib, re, subprocess, tarfile

Pin = "3e432ed070623e8b2ea7e131d06b297ca0d36b73"
ArchiveSHA = "8835c08e1bc2499fbe74a81007f5397e16e669eecaf14c44a65d225e0cea8949"
def SHA(data): return hashlib.sha256(data).hexdigest()
def Load(path): return json.loads(path.read_bytes())
def Pretty(data): return json.dumps(data, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
def Rust(data): return json.dumps(data, ensure_ascii=False)
def Literal(data):
    text = json.dumps(data, ensure_ascii=False, separators=(",",":"))
    for n in range(1,16):
        marks = "#"*n
        if '"' + marks not in text: return f'r{marks}"{text}"{marks}'
    raise ValueError("Rust fixture delimiter")
def Pascal(name): return "".join(s[0].upper()+s[1:] for s in name.split("_"))
def SourceTests(archive):
    result={}
    with tarfile.open(fileobj=io.BytesIO(archive),mode="r:gz") as source:
        for rel in ("tests/api_resources/test_responses.py", "tests/api_resources/beta/test_responses.py"):
            match=[m for m in source.getmembers() if m.isfile() and m.name.endswith("/"+rel)]
            assert len(match)==1,rel
            text = source.extractfile(match[0]).read().decode("utf-8")
            tree=ast.parse(text)
            for c in tree.body:
                if not isinstance(c,ast.ClassDef): continue
                for n in c.body:
                    if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)):
                        result[rel+"::"+c.name+"::"+n.name]=n
    return result
def Generate(repo, archivePath, fixturesPath):
    archive = archivePath.read_bytes()
    assert SHA(archive)==ArchiveSHA
    nodes=SourceTests(archive)
    fixtures=Load(fixturesPath)
    assert fixtures["pin"]==Pin
    results={r["operation"]:r for r in fixtures["rows"] if r["location"]=="Result"}
    lines=["#[allow(dead_code)]#[path=\"IndexedSupport/mod.rs\"]mod IndexedSupport;",
           "use IndexedSupport::{CheckDecoded,CheckPinnedWire,Mock,TestResult};",
           "use openai::{IndexedResources as Indexed,StrictStableResources as StrictStable};",
           "use openai::WireContract::{ValidateRawRouteResponse,WireValidation,WireValidationLimits};"]
    rows=[]; inputs={}
    for manifest,prefix,ns in [("PinnedOrdinaryCases","Indexed","Indexed"),("PinnedStrictStableCases","StrictStable","StrictStable")]:
        path=repo/f"docs/{manifest}.json"
        data=Load(path); inputs[f"docs/{manifest}.json"]=SHA(path.read_bytes())
        assert data["pin"]==Pin and data["archiveSha256"]==ArchiveSHA
        sourcePath=repo/f"docs/{prefix}RouteContracts.json"
        inputs[f"docs/{prefix}RouteContracts.json"]=SHA(sourcePath.read_bytes())
        ops={r["upstream"]:r for r in Load(sourcePath)["operations"]}
        cases={c["test"]:c for c in data["cases"]}
        groups=collections.defaultdict(list)
        for row in data["eligible"]:
            if row["upstream"] in nodes and row["mode"] in ("raw","open") and row["unmapped"]:
                groups[row["test"]].append(row)
        assert len(groups)==5,(ns,len(groups))
        for name,group in sorted(groups.items()):
            case=cases[name]; op=ops[case["route"]]; fn=Pascal(op["operation"])
            assert fn in {"Cancel","Compact","Create","Delete","Retrieve"}
            assert not any(r["boolCompleteCandidate"] for r in group)
            assert collections.Counter(r["mode"] for r in group)=={"raw":2,"open":2}
            typ=op["responseType"]
            if fn=="Delete":
                assert typ=="()" and op["responseExact"]
                fixture=None; response='""'; parseType="()"
            else:
                assert typ.startswith("Gen") and not op["responseExact"]
                parseType=f"{ns}::{typ}"
                fixture=results[op["upstream"]]["rich"]
                response=Literal(fixture)
            test="PinnedResponseWrapper"+("Beta" if ns=="Indexed" else "Stable")+fn
            args=", ".join(Rust(case["pathValues"][k]) for k in op["pathArgs"])
            resource=("client.StrictStable().Responses()" if ns=="StrictStable" else "client.Beta().Responses()")
            lines += [f"#[tokio::test] async fn {test}()->TestResult {{",f"let response={response};",
                      "let config=openai::Config::New(\"fixture\")?;",
                      "let mock=Mock::New(response)?;let client=mock.ClientWith(config.clone())?;"]
            if op["fields"]:
                lines.append(f"let params:{ns}::{op['requestName']}=serde_json::from_str({Literal(case['params'])})?;")
                args+=(", " if args else "")+"&params"
            call=f"{resource}.Prepare{fn}({args})?"
            lines.append(f"let plan={call};")
            wire=f"CheckPinnedWire(mock.Finish()?,{Rust(op['method'])},{Rust(case['expectedPath'])},serde_json::from_str({Literal(case['expectedQuery'])})?,serde_json::from_str({Literal(case['expectedBody'])})?,serde_json::from_str({Literal(case['beta'])})?,({Rust(case['accept'])},serde_json::from_str({Literal(case['idempotency'])})?))?;"
            lines += ["let raw=plan.SendRaw(&client).await?;",
                      "assert_eq!(raw.RequestId().as_deref(),Some(\"fixture\"));",
                      "assert_eq!(raw.Body(),response.as_bytes());",
                      f"raw.Parse::<{parseType}>()?;" if typ=="()" else f"let decoded:{parseType}=raw.Parse()?;"]
            if typ=="()":
                lines += ["assert_eq!(raw.status.as_u16(),204);assert!(raw.Body().is_empty());"]
            else:
                lines += ["let expected:serde_json::Value=serde_json::from_str(response)?;",
                          "assert_eq!(raw.status.as_u16(),200);CheckDecoded(serde_json::to_value(decoded)?,expected.clone())?;",
                          f"let validated=ValidateRawRouteResponse::<{parseType}>({Rust(op['upstream'])},&raw,WireValidationLimits::default())?;",
                          "assert_eq!(validated.validation,WireValidation::Complete);",
                          "CheckDecoded(serde_json::to_value(validated.value)?,expected.clone())?;"]
            lines += [wire,"let mock=Mock::New(response)?;let client=mock.ClientWith(config)?;",
                      "let mut body=plan.OpenRaw(&client).await?;assert!(!body.IsClosed());",
                      "assert_eq!(body.RequestId().as_deref(),Some(\"fixture\"));",
                      f"assert_eq!(body.Status().as_u16(),{204 if typ=='()' else 200});",
                      f"body.ReadJson::<{parseType}>(1024*1024).await?;" if typ=="()" else f"let decoded=body.ReadJson::<{parseType}>(1024*1024).await?;",
                      "assert_eq!(body.BytesRead(),response.len());assert!(body.IsClosed());"]
            if typ!="()": lines.append("CheckDecoded(serde_json::to_value(decoded)?,expected)?;")
            lines += [wire,"Ok(())","}"]
            for row in group:
                raw=row["mode"]=="raw"; node=nodes[row["upstream"]]
                expectedUnmapped={"http_response.http_request.headers.get('X-Stainless-Lang') == 'python'"}
                expectedUnmapped |= {"http_response.is_closed is True"} if raw else {"not http_response.is_closed","cast(Any, http_response.is_closed) is True"}
                asserts={ast.unparse(a.test) for a in ast.walk(node) if isinstance(a,ast.Assert)}
                expectedObserved={"response is None"} if typ=="()" else set()
                assert asserts==expectedUnmapped|expectedObserved and set(row["unmapped"])==expectedUnmapped,(row["upstream"],asserts,row["unmapped"])
                calls=[ast.unparse(a.func) for a in ast.walk(node) if isinstance(a,ast.Call)]
                assert "http_response.parse" in calls
                assert any(x.endswith((".with_raw_response." if raw else ".with_streaming_response.")+op["operation"]) for x in calls)
                if typ!="()":
                    assert calls.count("assert_matches_type")==1
                    typeCall=next(a for a in ast.walk(node) if isinstance(a,ast.Call) and ast.unparse(a.func)=="assert_matches_type")
                    assert ast.unparse(typeCall.args[0])==typ.removeprefix("GenBeta").removeprefix("GenResponses") if ns=="Indexed" else ast.unparse(typeCall.args[0])==typ.removeprefix("GenResponses")
                rows.append({"upstream":row["upstream"],"operation":op["upstream"],"test":test,"mode":row["mode"],
                             "testFile":"tests/PinnedResponseWrappers.rs","bodySampleSHA256":SHA(b"" if fixture is None else json.dumps(fixture,ensure_ascii=False,separators=(",",":")).encode()),
                             "priorAssertions":sorted(asserts),"statusCandidate":"verified-alternate"})
    assert len(rows)==40 and len({r["upstream"] for r in rows})==40 and len({r["test"] for r in rows})==10
    text=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],input=("\n".join(lines)+"\n").encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
    evidence={"pin":Pin,"archiveSHA256":ArchiveSHA,"routeFixturesSHA256":SHA(fixturesPath.read_bytes()),"inputHashes":inputs,"nativeCases":10,"sourceDefinitions":40,"rows":sorted(rows,key=lambda r:r["upstream"]),"caveat":"Candidate only until native, source graph and exact release gate pass. The native SDK's buffered value is not a Python response object; explicit bounded ReadJson owns the open body until it closes. Request language rust is deliberate, and actual recorded synthetic HTTP routes/headers/typed outcomes are tested. No actual provider calls, Python identity, full nested class semantics or provider validation claims."}
    return {"tests/PinnedResponseWrappers.rs":text,"docs/PinnedResponseWrapperCases.json":Pretty(evidence)}
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo",type=pathlib.Path,required=True)
    p.add_argument("--upstream-archive",type=pathlib.Path,required=True)
    p.add_argument("--wire-fixtures",type=pathlib.Path,required=True)
    p.add_argument("--output",type=pathlib.Path,required=True)
    p.add_argument("--check",action="store_true")
    args=p.parse_args()
    for rel,text in Generate(args.repo,args.upstream_archive,args.wire_fixtures).items():
        path=args.output/rel
        if args.check: assert path.read_bytes()==text.encode(),rel
        else: path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
    print("40 exact source wrapper definitions, 10 native candidate fixtures; no native test executed.")
