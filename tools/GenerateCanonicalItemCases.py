#!/usr/bin/env python3
"""Exact source-shape typed canonical item page/retrieve candidate fixtures."""
import argparse,pathlib,json,re,subprocess,hashlib
sha=lambda b:hashlib.sha256(b).hexdigest()
def Load(p):return json.loads(p.read_bytes())
def Json(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,indent=2)+"\n"
def Rust(v):return json.dumps(v,ensure_ascii=False)
def Raw(v):
 text=json.dumps(v,ensure_ascii=False,separators=(",",":"))
 for n in range(1,16):
    mark="#"*n
    if '"'+mark not in text:return f'r{mark}"{text}"{mark}'
 raise ValueError("raw delimiter")
def Pascal(v):return "".join(x[:1].upper()+x[1:] for x in re.split(r"[^A-Za-z0-9]+",v) if x)
def Generate(repo,selectionPath,wireFixtures,publicFixtures):
 sel=Load(selectionPath)
 assert sha((repo/"docs/TypeBindings.json").read_bytes())==sel["typeBindingsSHA256"]
 assert sha(wireFixtures.read_bytes())==sel["resultContractsSHA256"] and sha(publicFixtures.read_bytes())==sel["publicWireFixturesSHA256"]
 samples={x["operation"]:x for x in Load(wireFixtures)["rows"] if x["location"]=="Result"}
 itemSamples={x["reference"]:x["value"] for x in Load(publicFixtures)["roots"]}
 manifests={name:Load(repo/f"docs/{name}.json") for name in ["PinnedOrdinaryCases","PinnedStrictStableCases"]}
 rows={}
 for name,m in manifests.items():
    cases={r["test"]:r for r in m["cases"]}
    for r in m["eligible"]:rows[r["upstream"]]=(name,r,cases[r["test"]])
 ops={r["upstream"]:(r,prefix) for prefix in ["Indexed","Extra","Admin","StrictStable"] for r in Load(repo/f"docs/{prefix}RouteContracts.json")["operations"]}
 groups={}
 for r in sel["sourceDefinitions"]:
    name,old,case=rows[r["upstream"]]
    assert old["case"]==r["case"] and case["route"]==r["operation"] and not old["boolCompleteCandidate"] and not old["unmapped"]
    group=groups.setdefault((name,r["case"]),{"case":case,"source":[],"operation":r["operation"]})
    group["source"].append(r["upstream"])
 assert len(groups)==16 and len(sel["sourceDefinitions"])==64
 output=[];evidence=[]
 for (group,id),g in sorted(groups.items()):
    case=g["case"];operation=g["operation"];op,ns=ops[operation]
    mod,res,param,args,alias,ref,opaque=sel["operations"][operation]
    assert mod==ns+"Resources" and param==op["requestName"]
    itemModule,itemType=sel["sourceTypes"][ref]
    test="CanonicalItem"+("Strict" if ns=="StrictStable" else "Ordinary")+id.upper()
    response=samples[operation]["rich"]
    if opaque is not None:
        response=dict(response,data=[itemSamples[ref]],has_more=True)
        if opaque:response["last_id"]="opaque-cursor"
        variant=f"assert_eq!(VALUE.data.len(),1);assert!(matches!(&VALUE.data[0],openai::{itemModule}::{itemType}::Alternative1(_)));assert_eq!(VALUE.NextAfter()?.as_deref(),Some({Rust('opaque-cursor' if opaque else 'fixture')}));"
    else:
        response=itemSamples[ref]
        variant=f"assert!(matches!(&VALUE,openai::{itemModule}::{itemType}::Alternative1(_)));"
    typed="openai::CanonicalItems::"+alias
    arg=", ".join(Rust(case["pathValues"][k]) for k in op["pathArgs"])
    arg+=(", " if arg else "")+"&params"
    resource=("client.StrictStable()." if ns=="StrictStable" else "client.")+".".join(Pascal(v)+"()" for v in op["group"].split("."))
    action="Retrieve" if opaque is None else "List";opname=Rust(operation)
    wire=f"CheckPinnedWire(mock.Finish()?,{Rust(op['method'])},{Rust(case['expectedPath'])},serde_json::from_str({Raw(case['expectedQuery'])})?,serde_json::from_str({Raw(case['expectedBody'])})?,serde_json::from_str({Raw(case['beta'])})?,({Rust(case['accept'])},serde_json::from_str({Raw(case['idempotency'])})?))?;"
    fx='let mock=Mock::New(response)?;let client=mock.Client()?;'
    lines=[
       f"#[tokio::test] async fn {test}()->TestResult{{",
       f"let params:openai::{mod}::{param}=serde_json::from_str({Raw(case['params'])})?;",
       f"let response={Raw(response)};", "let expected:serde_json::Value=serde_json::from_str(response)?;",
       "let limits=WireValidationLimits::default();",
       fx,f"let value:{typed}={resource}.{action}Canonical({arg}).await?;",
       variant.replace("VALUE","value"),"CheckDecoded(serde_json::to_value(value)?,expected.clone())?;",wire,
       fx,f"let plan={resource}.Prepare{action}Canonical({arg})?;",
       "let raw=plan.SendRaw(&client).await?;assert_eq!(raw.Body(),response.as_bytes());",
       f"let validated=ValidateRawRouteResponse::<{typed}>({opname},&raw,limits)?;",
       "assert_eq!(validated.validation,WireValidation::Complete);let value=validated.value;",
       variant.replace("VALUE","value"),"CheckDecoded(serde_json::to_value(value)?,expected.clone())?;",wire,
       fx,"let mut body=plan.OpenRaw(&client).await?;assert!(!body.IsClosed());let mut bytes=Vec::new();while let Some(part)=body.Next().await?{bytes.extend(part);}",
       "assert_eq!(bytes,response.as_bytes());assert!(body.IsClosed());let parsed=ParseBoundedWireJson(&bytes,limits)?;",
       f"assert_eq!(ValidateRouteWire({opname},RouteWireLocation::Result,&parsed,limits)?,WireValidation::Complete);let value:{typed}=serde_json::from_slice(&bytes)?;",
       variant.replace("VALUE","value"),"CheckDecoded(serde_json::to_value(value)?,expected)?;",wire,"Ok(())","}"
    ]
    output.extend(lines)
    for k in g["source"]:evidence.append({"upstream":k,"operation":operation,"test":test,"testFile":"tests/CanonicalItemCases.rs","nativeResultType":typed,"itemReference":ref,"statusCandidate":"verified-alternate"})
 assert len(evidence)==64
 prefix=['#[allow(dead_code)]#[path="IndexedSupport/mod.rs"]mod IndexedSupport;',"use IndexedSupport::{CheckDecoded,CheckPinnedWire,Mock,TestResult};","use openai::WireContract::{ParseBoundedWireJson,ValidateRawRouteResponse,ValidateRouteWire,RouteWireLocation,WireValidation,WireValidationLimits};"]
 text="\n".join(prefix+output)
 formatted=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],input=text.encode(),check=True,stdout=subprocess.PIPE).stdout.decode().replace("\r\n","\n")
 return {"tests/CanonicalItemCases.rs":formatted,"docs/CanonicalItemCases.json":Json({"pin":sel["pin"],"nativeCases":16,"sourceDefinitions":64,"rows":sorted(evidence,key=lambda r:r["upstream"]),"caveat":"Source-only candidate, actual nonempty typed page union item and cursor, exact typed direct/raw/owned-open HTTP fixture plus complete pinned raw result rule. Existing Value methods preserved; no Python runtime identity or live calls."})}
if __name__=="__main__":
 p=argparse.ArgumentParser();p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--selection",type=pathlib.Path,required=True);p.add_argument("--wire-fixtures",type=pathlib.Path,required=True);p.add_argument("--public-fixtures",type=pathlib.Path,required=True);p.add_argument("--output",type=pathlib.Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
 for rel,text in Generate(a.repo,a.selection,a.wire_fixtures,a.public_fixtures).items():
    path=a.output/rel
    if a.check:assert path.read_bytes()==text.encode(),rel
    else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
 print("Exact 16 nonempty canonical native fixture candidates across 64 source definitions.")
