#!/usr/bin/env python3
"""Generate native webhook event shapes from all pinned UnwrapWebhookEvent arms."""
from __future__ import annotations
import argparse,ast,json,re,subprocess,tarfile
from pathlib import Path
import AuditParity as audit
import GenerateIndexedResources as g

def Generate(repo,archive):
    if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Pin mismatch")
    with tarfile.open(archive) as tar:
        graph=g.Graph(tar,2)
        file="src/openai/types/webhooks/unwrap_webhook_event.py"
        root=graph.Resolve(file,"UnwrapWebhookEvent")
        if not root:raise ValueError("No event union")
        variants=[]
        for arm in g.UnionArms(root[1]):
            resolved=graph.Resolve(root[0],g.Last(arm))
            if not resolved or not isinstance(resolved[1],ast.ClassDef):raise ValueError("Unresolved event arm")
            rec=graph.Record(*resolved,graph.depth)
            event=rec["sample"]["type"]
            if not isinstance(event,str):raise ValueError("Missing typed event literal")
            variants.append(dict(variant=g.Pascal(resolved[1].name.removesuffix("WebhookEvent")),canonical=resolved[0]+":"+resolved[1].name,rustType=rec["name"],event=event,sample=rec["sample"],exact=rec["exact"],test="WebhookModel"+g.Pascal(event)))
        if len(variants)!=33 or len({v["event"] for v in variants})!=33:raise ValueError("Unexpected pinned webhook inventory")
        lines=["// Generated source-qualified webhook event models; see docs/WebhookModelContracts.json.","use crate::Models::Optional;","use crate::RequiredNullable;","use serde::{Serialize,Deserialize};","use serde_json::Value;","use std::collections::BTreeMap;",""]
        for name,values in sorted(graph.enums.items()):
            lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]",f"pub enum {name} {{"]+[line for var,value in values for line in [f"#[serde(rename = {g.RustString(value)})]",f"{var},"]]+["}",""]
        for name,values in sorted(graph.unions.items()):
            lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]","#[serde(untagged)]",f"pub enum {name} {{"]+[f"{v}({t})," for v,t in values]+["}",""]
        for rec in sorted(graph.records.values(),key=lambda x:x["name"]):
            lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]",f"pub struct {rec['name']} {{"]+g.RustFields(rec["fields"])
            if rec["flatten"]:lines+=["#[serde(flatten)]","pub additional:BTreeMap<String,Value>,"]
            lines+=["}",""]
        lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]","#[serde(untagged)]","pub enum UnwrapWebhookEvent {"]+[f"{v['variant']}(Box<{v['rustType']}>)," for v in variants]+["}"]
        text="\n".join(lines)
        for symbol,line in [("Optional","use crate::Models::Optional;\n"),("RequiredNullable","use crate::RequiredNullable;\n"),("BTreeMap","use std::collections::BTreeMap;\n"),("Value","use serde_json::Value;\n")]:
            if len(re.findall(r"\b"+symbol+r"\b",text))==1:text=text.replace(line,"")
        tests=["// Generated actual verification+typed event decode fixtures for each source arm.","use openai::{Webhook::WebhookVerifier,WebhookTypes::*};","use base64::{Engine,engine::general_purpose::STANDARD};","use ring::hmac;","use serde_json::Value;","fn Verify(sample:&str)->UnwrapWebhookEvent {","let now=1750000000i128;let timestamp=now.to_string();","let key=hmac::Key::new(hmac::HMAC_SHA256,b\"synthetic-event-secret\");","let input=format!(\"evt_synthetic.{timestamp}.{sample}\");","let signature=format!(\"v1,{}\",STANDARD.encode(hmac::sign(&key,input.as_bytes()).as_ref()));","let headers=[(\"webhook-id\",\"evt_synthetic\"),(\"webhook-timestamp\",&timestamp),(\"webhook-signature\",&signature)];","WebhookVerifier::New(\"synthetic-event-secret\").unwrap().UnwrapAt(sample.as_bytes(),&headers,now).unwrap()","}"]
        for v in variants:
            tests += [f"#[test] fn {v['test']}() {{",f"let parsed=Verify({g.Raw(v['sample'])});",f"assert!(matches!(&parsed,UnwrapWebhookEvent::{v['variant']}(_)));",f"let wire:Value=serde_json::to_value(parsed).unwrap(); assert_eq!(wire[\"type\"],{g.RustString(v['event'])});","}"]
        inventory=json.loads((repo/"docs/TypeInventory.json").read_text())
        byCanonical={v["canonical"]:v for v in variants};mapping=[]
        for ref in inventory["types"]:
            ns,name=ref["upstream"].rsplit(".",1)
            module=graph.ModuleFile(ns)
            if not module:continue
            value=graph.Resolve(module,name)
            if not value:continue
            if value[0]==file and name=="UnwrapWebhookEvent":mapping.append(dict(upstream=ref["upstream"],canonical=file+":UnwrapWebhookEvent",rustType="UnwrapWebhookEvent",status="declared-structure" if all(v["exact"] for v in variants) else "partial-structure",limitations="Exact 33 source discriminants/typed records, remaining deep dynamic annotations explicitly cataloged."));continue
            if not isinstance(value[1],ast.ClassDef):continue
            canonical=value[0]+":"+value[1].name
            record=graph.records.get((value[0],value[1].name))
            if record:mapping.append(dict(upstream=ref["upstream"],canonical=canonical,rustType=record["name"],status="declared-structure" if record["exact"] else "partial-structure",limitations="Bounded typed source annotations and native signed synthetic event fixtures; not Python runtime or provider interoperability."))
        manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,variants=variants,publicTypeMappings=mapping,recordCount=len(graph.records),enumCount=len(graph.enums),unionCount=len(graph.unions),dynamicFallbacks=graph.fallback)
    def fmt(value):
        return subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],cwd=repo,input=value.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
    return {"src/WebhookTypes.rs":fmt(text),"tests/WebhookModelTests.rs":fmt("\n".join(tests)),"docs/WebhookModelContracts.json":audit.Json(manifest)},manifest
def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
    files,m=Generate(a.repo,a.upstream_archive)
    for path,text in files.items():
        p=a.repo/path
        if a.check:
            if p.read_bytes()!=text.encode():raise ValueError("Generated webhook drift "+path)
        else:p.write_bytes(text.encode())
    print("Webhook typed event variants",len(m["variants"]),"public mappings",len(m["publicTypeMappings"]),"records",m["recordCount"],"dynamic",len(m["dynamicFallbacks"]))
if __name__=="__main__":Main()
