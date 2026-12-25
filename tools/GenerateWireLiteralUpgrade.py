#!/usr/bin/env python3
"""Reproduce additional strict source-result native fixture candidates."""
import argparse,hashlib,json,pathlib,re,subprocess
sha=lambda b:hashlib.sha256(b).hexdigest()
def Load(p):return json.loads(p.read_bytes())
def Json(value):return json.dumps(value,sort_keys=True,ensure_ascii=False,indent=2)+"\n"
def Compact(value):return json.dumps(value,sort_keys=True,ensure_ascii=False,separators=(",",":"))
def Rust(value):return json.dumps(value,ensure_ascii=False)
def Raw(value):
    text=json.dumps(value,ensure_ascii=False,separators=(",",":"))
    for n in range(1,16):
        mark="#"*n
        if '"'+mark not in text:return f'r{mark}"{text}"{mark}'
    raise ValueError("raw test delimiter")
def Pascal(value):
    result="".join(p[:1].upper()+p[1:] for p in re.split(r"[^A-Za-z0-9]+",value) if p) or "Empty"
    return "Value"+result if result[0].isdigit() else result
def Generate(repo,archive,selectionPath,wirePath,noticePath):
    selection=Load(selectionPath)
    assert selection["archiveSHA256"]==sha(archive.read_bytes())
    assert selection["routeWireFixturesSHA256"]==sha(wirePath.read_bytes())
    assert selection["deprecationSelectionSHA256"]==sha(noticePath.read_bytes())
    for rel,h in selection["manifestHashes"].items():assert sha((repo/rel).read_bytes())==h,rel
    ops={r["upstream"]:(r,prefix) for prefix in ["Indexed","Extra","Admin"] for r in Load(repo/f"docs/{prefix}RouteContracts.json")["operations"]}
    strict={r["upstream"]:(r,"StrictStable") for r in Load(repo/"docs/StrictStableRouteContracts.json")["operations"]}
    manifests={name:Load(repo/name) for name in ("docs/PinnedOrdinaryCases.json","docs/PinnedStrictStableCases.json")}
    originalCases={name:{c["test"]:c for c in m["cases"]} for name,m in manifests.items()}
    originalRows={name:{r["upstream"]:r for r in m["eligible"]} for name,m in manifests.items()}
    samples={r["operation"]:r for r in Load(wirePath)["rows"] if r["location"]=="Result"}
    notice={ (r["file"],r["test"]):r for r in Load(noticePath)["fixtures"]}
    shards=[[] for _ in range(8)];evidence=[];selected=set()
    for index,s in enumerate(selection["cases"]):
        name=s["manifest"];case=originalCases[name][s["originalTest"]]
        op,ns=(strict if ns_is_strict(name) else ops)[s["operation"]]
        assert case["route"]==op["upstream"] and ns==s["namespace"] and not op["responseExact"]
        typ=op["responseType"];assert typ!="()" and not re.search(r"\bValue\b",typ)
        sample=samples[op["upstream"]]["rich"];assert sha(Compact(sample).encode())==s["richSHA256"]
        test="WireLiteral"+("Strict" if ns=="StrictStable" else "Ordinary")+s["originalCase"].upper()
        assert test not in selected;selected.add(test)
        shard=index%len(shards)
        lines=[f"#[tokio::test] async fn {test}()->TestResult {{"]
        constructor='openai::Config::AdminOnly("fixture")?' if ns=="Admin" else 'openai::Config::New("fixture")?'
        if "notice" in s:
            n=s["notice"];old=notice[(s["originalTestFile"],s["originalTest"])]
            assert all(n[k]==old[k] for k in ("operation","message","expectedInvocations"))
            lines.extend([
                f'let notice=*openai::Deprecation::OperationDeprecation({Rust(n["operation"])}).expect("exact source notice");',
                f'assert_eq!(notice.message,{Rust(n["message"])});',
                "let observed=std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));",
                "let captured=observed.clone();",
                f'let config={constructor}.WithDeprecationObserver(move |event|captured.lock().expect("observer lock").push(event));'
            ])
        else:lines.append(f"let config={constructor};")
        arg=", ".join(Rust(case["pathValues"][k]) for k in op["pathArgs"])
        if op["fields"]:
            lines.append(f"let params:{ns}::{op['requestName']}=serde_json::from_str({Raw(case['params'])})?;")
            arg+=(", " if arg else "")+"&params"
        response=Raw(sample)
        parseType=re.sub(r"\b(Gen\w+)\b",ns+r"::\1",typ)
        resource=("client.StrictStable()." if ns=="StrictStable" else "client.")+".".join(Pascal(x)+"()" for x in op["group"].split("."))
        fn=Pascal(op["operation"]);opname=Rust(op["upstream"])
        wire=f"CheckPinnedWire(mock.Finish()?,{Rust(op['method'])},{Rust(case['expectedPath'])},serde_json::from_str({Raw(case['expectedQuery'])})?,serde_json::from_str({Raw(case['expectedBody'])})?,serde_json::from_str({Raw(case['beta'])})?,({Rust(case['accept'])},serde_json::from_str({Raw(case['idempotency'])})?))?;"
        fx="let mock=Mock::New(response)?;let client=mock.ClientWith(config.clone())?;"
        lines.extend([
            f"let response={response};",
            "let expected:serde_json::Value=serde_json::from_str(response)?;",
            "let limits=WireValidationLimits::default();",
            fx,f"let value={resource}.{fn}({arg}).await?;",
            "CheckDecoded(serde_json::to_value(value)?,expected.clone())?;",wire,
            fx,f"let plan={resource}.Prepare{fn}({arg})?;",
            "let raw=plan.SendRaw(&client).await?;assert_eq!(raw.Body(),response.as_bytes());",
            f"let validated=ValidateRawRouteResponse::<{parseType}>({opname},&raw,limits)?;",
            "assert_eq!(validated.validation,WireValidation::Complete);",
            "CheckDecoded(serde_json::to_value(validated.value)?,expected.clone())?;",wire,
            fx,"let mut body=plan.OpenRaw(&client).await?;assert!(!body.IsClosed());let mut bytes=Vec::new();while let Some(part)=body.Next().await?{bytes.extend(part);}",
            "assert_eq!(bytes,response.as_bytes());assert!(body.IsClosed());",
            "let parsed=ParseBoundedWireJson(&bytes,limits)?;",
            f"assert_eq!(ValidateRouteWire({opname},RouteWireLocation::Result,&parsed,limits)?,WireValidation::Complete);",
            f"let decoded:{parseType}=serde_json::from_slice(&bytes)?;",
            "CheckDecoded(serde_json::to_value(decoded)?,expected)?;",wire,
        ])
        if "notice" in s:lines.append(f'assert_eq!(observed.lock().expect("observer lock").as_slice(),&[notice;{s["notice"]["expectedInvocations"]}]);')
        lines.extend(["Ok(())","}"])
        shards[shard].extend(lines)
        for source in s["upstreamDefinitions"]:
            prior=originalRows[name][source["upstream"]]
            assert prior["test"]==s["originalTest"] and not prior["boolCompleteCandidate"] and prior["observed"] and set(prior["unmapped"])==({"pytest.warns"} if source["warning"] else set())
            evidence.append({"upstream":source["upstream"],"operation":op["upstream"],"test":test,"testFile":f"tests/WireLiteralCases{shard+1}.rs","originalCase":s["originalCase"],"responseSampleSHA256":s["richSHA256"],"warning":source["warning"],"statusCandidate":"verified-alternate"})
    assert len(selected)==selection["nativeCases"]==269 and len(evidence)==selection["sourceDefinitions"]==1172
    assert len({r["upstream"] for r in evidence})==1172
    files={}
    for i,lines in enumerate(shards):
        body="\n".join(lines)
        prefix=['#[allow(dead_code)]#[path="IndexedSupport/mod.rs"]mod IndexedSupport;',"use IndexedSupport::{CheckDecoded,CheckPinnedWire,Mock,TestResult};","use openai::WireContract::{ParseBoundedWireJson,ValidateRawRouteResponse,ValidateRouteWire,RouteWireLocation,WireValidation,WireValidationLimits};"]
        for ns in ["Indexed","Admin","Extra","StrictStable"]:
            if ns+"::" in body:prefix.append(f"use openai::{ns}Resources as {ns};")
        types=[t for t in ("IndexedPage","IndexedNextPage","IndexedList") if re.search(r"\b"+t+r"\b",body)]
        if types:prefix.append("use openai::{"+",".join(types)+"};")
        text="\n".join(prefix+lines)
        formatted=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],input=text.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
        files[f"tests/WireLiteralCases{i+1}.rs"]=formatted
    files["docs/WireLiteralUpgradeCases.json"]=Json({"pin":selection["pin"],"rows":sorted(evidence,key=lambda r:r["upstream"]),"nativeCases":269,"sourceDefinitions":1172,"caveat":"Candidate-only exact original request fixtures with full pinned-source rich result sample and raw source validation/typed projection/notice assertions. No current native/parity credit; no actual provider or Python runtime identity."})
    return files
def ns_is_strict(path):return path.endswith("PinnedStrictStableCases.json")
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo",type=pathlib.Path,required=True)
    p.add_argument("--upstream-archive",type=pathlib.Path,required=True)
    p.add_argument("--selection",type=pathlib.Path,required=True)
    p.add_argument("--wire-fixtures",type=pathlib.Path,required=True)
    p.add_argument("--notice-selection",type=pathlib.Path,required=True)
    p.add_argument("--output",type=pathlib.Path,required=True)
    p.add_argument("--check",action="store_true")
    a=p.parse_args()
    for rel,text in Generate(a.repo,a.upstream_archive,a.selection,a.wire_fixtures,a.notice_selection).items():
        target=a.output/rel
        if a.check:assert target.read_bytes()==text.encode(),rel
        else:target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(text.encode())
    print("Exact 269 native candidate fixtures across 1,172 pinned source definitions, 8 shards.")
