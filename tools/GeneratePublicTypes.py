#!/usr/bin/env python3
"""Bounded source-qualified native public model cohort with strict field-presence tests.

The cohort lists the exact upstream references selected for this increment.
No fake aliases to unrestricted JSON are counted. Bounded/deep dynamic fields
remain explicitly documented, not represented as complete model semantics.
"""
from __future__ import annotations
import argparse,ast,hashlib,json,re,subprocess,tarfile
from pathlib import Path
import AuditParity as audit
import GenerateIndexedResources as g

def IsFunctionalTypedDict(node):
    return isinstance(node,ast.Call) and g.Last(node.func)=="TypedDict" and len(node.args)>=2 and isinstance(node.args[1],ast.Dict)

def FunctionalTypedDictFields(file,node):
    if not IsFunctionalTypedDict(node):raise ValueError("Not a supported functional TypedDict")
    total=next((bool(k.value.value) for k in node.keywords if k.arg=="total" and isinstance(k.value,ast.Constant)),True)
    result={}
    for key,ann in zip(node.args[1].keys,node.args[1].values):
        if not isinstance(key,ast.Constant) or not isinstance(key.value,str):raise ValueError("Nonliteral functional TypedDict key")
        flag=g.Last(ann.value) if isinstance(ann,ast.Subscript) else ""
        required=True if flag=="Required" else False if flag=="NotRequired" else total
        result[key.value]=dict(name=key.value,wire=key.value,annotation=g.Unwrap(ann),required=required,typed=True,origin=file)
    return result

class StrictGraph(g.Graph):
    def ClassUnionArms(self,file,node,seen=frozenset()):
        arms=g.UnionArms(node)
        if len(arms)>1:
            result=[]
            for arm in arms:
                nested=self.ClassUnionArms(file,arm,seen)
                if nested is None:return None
                result.extend(nested)
                if len(result)>128:return None
            return result
        node=arms[0]
        if isinstance(node,ast.Subscript):return None
        resolved=self.Resolve(file,g.Last(node))
        if not resolved:return None
        target,definition=resolved
        if isinstance(definition,ast.ClassDef):return [resolved]
        key=(target,ast.unparse(definition))
        if key in seen or len(seen)>=32:return None
        return self.ClassUnionArms(target,definition,seen|{key})
    def RootType(self,file,node,context):
        arms=g.UnionArms(node)
        # Flatten only source-proven unions of concrete classes; preserve
        # source order, including nested InputItem aliases. No dynamic root.
        resolved=self.ClassUnionArms(file,node) if len(arms)>1 else None
        if resolved and len(resolved)>16:
            members=[];samples=[]
            for i,(source,definition) in enumerate(resolved):
                record=self.Record(source,definition,max(0,self.depth-1))
                member="Box<"+record["name"]+">"
                if member not in [m[1] for m in members]:
                    members.append(("Alternative"+str(i+1),member))
                    samples.append(record["sample"])
            name=context+"Union"
            self.unions[name]=members
            return name,samples[0],False,samples
        typ,sample,exact=self.Type(file,node,context,self.depth)
        return typ,sample,exact,[sample]
    def IsTyped(self,file,node,seen=frozenset()):
        key=(file,node.name)
        if key in seen:return False
        kinds=[g.Last(base) for base in node.bases]
        if "TypedDict" in kinds:return True
        if "BaseModel" in kinds:return False
        for base in node.bases:
            resolved=self.Resolve(file,g.Last(base))
            if resolved and IsFunctionalTypedDict(resolved[1]):return True
            if resolved and isinstance(resolved[1],ast.ClassDef):
                return self.IsTyped(*resolved,seen|{key})
        return False
    def Fields(self,file,node):
        fields={}
        for base in node.bases:
            if g.Last(base) in ("TypedDict","BaseModel","Generic"):continue
            resolved=self.Resolve(file,g.Last(base))
            if resolved and isinstance(resolved[1],ast.ClassDef):fields.update(self.Fields(*resolved))
            elif resolved and IsFunctionalTypedDict(resolved[1]):fields.update(FunctionalTypedDictFields(*resolved))
        typed=self.IsTyped(file,node)
        total=next((bool(k.value.value) for k in node.keywords if k.arg=="total" and isinstance(k.value,ast.Constant)),True)
        for item in node.body:
            if not isinstance(item,ast.AnnAssign) or not isinstance(item.target,ast.Name):continue
            name=item.target.id
            if name.startswith("_"):continue
            ann=item.annotation;flag=g.Last(ann.value) if isinstance(ann,ast.Subscript) else ""
            required=total if typed else item.value is None
            if flag=="Required":required=True
            elif flag=="NotRequired":required=False
            elif not typed and isinstance(item.value,ast.Call) and g.Last(item.value.func) in ("Field","FieldInfo"):
                default=next((k.value for k in item.value.keywords if k.arg=="default"),item.value.args[0] if item.value.args else None)
                factory=any(k.arg=="default_factory" for k in item.value.keywords)
                required=not factory and (default is None or isinstance(default,ast.Constant) and default.value is Ellipsis)
            wire=g.Alias(item.annotation,name)
            if item.value is not None:wire=g.Alias(item.value,wire)
            fields[name]=dict(name=name,wire=wire,annotation=g.Unwrap(ann),required=required,typed=typed,origin=file)
        return fields
    def Record(self,file,node,depth):
        key=(file,node.name)
        if key in self.records:return self.records[key]
        self.progress.add(key)
        name=self.ModelName(file,node.name)
        fields=[self.Field(file,f,name,depth,True) for f in self.Fields(file,node).values()]
        record=dict(name=name,file=file,canonical=node.name,fields=fields,sample={f["wire"]:f["sample"] for f in fields},exact=all(f["exact"] for f in fields),flatten=not self.IsTyped(file,node))
        self.records[key]=record
        self.progress.remove(key)
        self.sourceMap[file+":"+node.name]=name
        return record
    def Type(self,file,node,context,depth):
        primitive={"StrictStr":"str","StrictInt":"int","StrictFloat":"float","StrictBool":"bool"}
        if g.Last(node) in primitive and not isinstance(node,ast.Subscript):
            node=ast.Name(id=primitive[g.Last(node)])
        return super().Type(file,node,context,depth)
    def Field(self,file,field,context,depth,response=False):
        value=super().Field(field.get("origin",file),field,context,depth,response)
        # A named alias can itself carry nullability even when its use does not
        # spell Optional. Preserve required-null versus nonrequired-null.
        if not value["nullable"]:
            typ=value["type"]
            if value["required"] and typ.startswith("Option<"):
                value["type"]="RequiredNullable<"+typ[7:]
                value["nullable"]=True
            elif not value["required"] and typ.startswith("Option<Option<") and typ.endswith(">>"):
                value["type"]="Optional<"+typ[14:-1]
                value["nullable"]=True
                value["attrs"]=[a for a in value["attrs"] if not a.startswith("skip_serializing_if")]
                value["attrs"].insert(1,'skip_serializing_if = "Optional::IsMissing"')
        if not value["required"] and not value["nullable"] and value["type"].startswith("Option<"):
            value["type"]="Omittable<"+value["type"][7:]
            value["attrs"]=[a for a in value["attrs"] if not a.startswith("skip_serializing_if")]
            value["attrs"].insert(1,'skip_serializing_if = "Omittable::IsMissing"')
        return value

def SourceFile(config):
    name=config["name"]
    if not re.fullmatch("[A-Za-z][A-Za-z0-9]*",name):raise ValueError("Invalid cohort module name")
    default=f"src/{name}Types.rs"
    path=config.get("rustFile",default)
    if path!=default and not re.fullmatch(r"crates/[A-Za-z][A-Za-z0-9]*/src/"+re.escape(name)+r"Types\.rs",path):
        raise ValueError("Invalid cohort model source path")
    return path

def Generate(repo,archive,cohort):
    if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Pin mismatch")
    config=json.loads(cohort.read_text(encoding="utf8"))
    inventory={r["upstream"] for r in json.loads((repo/"docs/TypeInventory.json").read_text(encoding="utf8"))["types"]}
    refs=config["references"]
    if config.get("pin")!=audit.Pin or len(refs)!=len(set(refs)) or not set(refs)<=inventory:raise ValueError("Invalid cohort")
    name=config["name"]
    if not re.fullmatch("[A-Za-z][A-Za-z0-9]*",name):raise ValueError("Invalid cohort module name")
    with tarfile.open(archive) as tar:
        graph=StrictGraph(tar,config.get("depth",2));public=[];unresolved=[];aliases={};checks=[]
        for ref in sorted(refs):
            ns,symbol=ref.rsplit(".",1)
            module=graph.ModuleFile(ns)
            if not module:
                unresolved.append(dict(upstream=ref,reason="Module missing at pinned source"));continue
            identified=graph.Resolve(module,symbol)
            if not identified:
                unresolved.append(dict(upstream=ref,reason="Canonical re-export unresolved"));continue
            file,node=identified
            canonical=file+":"+symbol
            if not isinstance(node,ast.ClassDef):
                # Resolve the actual declared name at the ultimate module,
                # including import aliases; never infer a canonical name
                # merely by using the re-export's spelling.
                names=[]
                for definition in graph.Read(file).body:
                    if isinstance(definition,ast.AnnAssign) and definition.value is node and isinstance(definition.target,ast.Name):
                        names.append(definition.target.id)
                    elif isinstance(definition,ast.Assign) and definition.value is node:
                        names.extend(t.id for t in definition.targets if isinstance(t,ast.Name))
                if len(names)!=1:
                    unresolved.append(dict(upstream=ref,reason="Canonical alias declaration ambiguous"));continue
                canonical=file+":"+names[0]
            # A unique Rust binding for public source aliases, not a
            # fictitious nominal class. Canonical classes reused within the
            # cohort point to their actual generated record.
            try:
                if isinstance(node,ast.ClassDef):
                    record=graph.Record(file,node,graph.depth)
                    canonical=file+":"+node.name
                    binding=record["name"];sample=record["sample"];exact=record["exact"];fields=record["fields"]
                    samples=[sample]
                    mode="declared-structure" if exact else "partial-structure"
                else:
                    context="Public"+g.Pascal(ns.removeprefix("openai.types"))+g.Pascal(symbol)
                    typ,sample,exact,rootSamples=graph.RootType(file,node,context)
                    if typ=="Value":
                        unresolved.append(dict(upstream=ref,canonical=canonical,reason="Entire alias unresolved/open JSON; no typed claim"));continue
                    binding=context
                    if binding in aliases:raise ValueError("Public alias collision")
                    aliases[binding]=typ
                    fields=[];samples=rootSamples;mode="alternate-structure" if exact else "partial-structure"
                    inner=g.Unwrap(node)
                    if isinstance(inner,ast.Subscript) and g.Last(inner.value)=="Literal":
                        vals=[ast.literal_eval(x) for x in g.Args(inner)]
                        if all(isinstance(v,str) for v in vals):samples=vals
                test="Public"+name+"Shape"+hashlib.sha256(ref.encode()).hexdigest()[:16].upper()
                public.append(dict(upstream=ref,canonical=canonical,rustType=binding,status=mode,limitations="Bounded source-qualified Serde structure; explicit alias expressions, missing/null distinctions, and actual codec fixtures. Dynamic nested shapes/default coercions are not complete runtime parity."))
                checks.append(dict(upstream=ref,rustType=binding,test=test,samples=samples,required=[f["wire"] for f in fields if f["required"]],requiredNullable=[f["wire"] for f in fields if f["required"] and f["nullable"]],optionalNonNull=[f["wire"] for f in fields if not f["required"] and not f["nullable"]],exactNonNullRequired=[f["wire"] for f in fields if f["required"] and not f["nullable"] and f["exact"] and f["type"]!="Value"]))
            except (RecursionError,KeyError,NotImplementedError) as error:
                unresolved.append(dict(upstream=ref,canonical=canonical,reason=type(error).__name__+" "+str(error)))
        lines=["// Deterministic bounded public source type cohort.","use crate::Models::Optional;","use crate::{RequiredNullable,Omittable};","use serde::{Serialize,Deserialize};","use serde_json::Value;","use std::collections::BTreeMap;",""]
        for n,values in sorted(graph.enums.items()):
            lines+=["#[derive(Clone,PartialEq,Serialize,Deserialize)]",f"pub enum {n} {{"]+[l for var,value in values for l in [f"#[serde(rename = {g.RustString(value)})]",f"{var},"]]+["}",""]
        if graph.unions:
            lines+=[
                "fn PreservesUnionInput(actual:&Value,expected:&Value)->bool {if actual==expected{return true;}match (actual,expected){(Value::Object(a),Value::Object(e))=>e.iter().all(|(k,v)|a.get(k).is_some_and(|item|PreservesUnionInput(item,v))),(Value::Array(a),Value::Array(e))=>a.len()==e.len()&&a.iter().zip(e).all(|(a,e)|PreservesUnionInput(a,e)),(Value::Number(a),Value::Number(b))=>{let (integer,float)=if a.is_f64()&&!b.is_f64(){(b,a)}else if b.is_f64()&&!a.is_f64(){(a,b)}else{return false;};let exact=integer.as_i64().map(i128::from).or_else(||integer.as_u64().map(i128::from));exact.is_some_and(|n|n.unsigned_abs()<=9_007_199_254_740_992&&float.as_f64()==Some(n as f64))},_=>false}}",
                "fn TryUnionInput<T:serde::de::DeserializeOwned+Serialize>(value:&Value)->Option<T>{let typed=serde_json::from_value::<T>(value.clone()).ok()?;let wire=serde_json::to_value(&typed).ok()?;PreservesUnionInput(&wire,value).then_some(typed)}"
            ]
        for n,values in sorted(graph.unions.items()):
            lines+=["#[derive(Clone,PartialEq,Serialize)]","#[serde(untagged)]",f"pub enum {n} {{"]+[f"{v}({t})," for v,t in values]+["}",""]
            lines+=[f"impl<'de> Deserialize<'de> for {n} {{fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{{let value=Value::deserialize(d)?;"]
            lines += [f"if let Some(v)=TryUnionInput::<{t}>(&value){{return Ok(Self::{v}(v));}}" for v,t in values]
            lines += ['Err(serde::de::Error::custom("No source union member preserves the supplied fields"))}}','']
        for record in sorted(graph.records.values(),key=lambda x:x["name"]):
            lines+=["#[derive(Clone,PartialEq,Serialize,Deserialize)]"]
            if not record["flatten"]:lines+=["#[serde(deny_unknown_fields)]"]
            lines+=[f"pub struct {record['name']} {{"]+g.RustFields(record["fields"])
            if record["flatten"]:lines+=["#[serde(flatten)]","pub additional:BTreeMap<String,Value>,"]
            lines+=["}",""]
        native=set(graph.enums)|set(graph.unions)|{r["name"] for r in graph.records.values()}
        if len(native)!=len(graph.enums)+len(graph.unions)+len(graph.records):raise ValueError("Native canonical symbols collide")
        for n,typ in sorted(aliases.items()):lines.append(f"pub type {n} = {typ};")
        for n in sorted(native):lines.append(f'impl std::fmt::Debug for {n} {{ fn fmt(&self,out:&mut std::fmt::Formatter<\'_>)->std::fmt::Result{{out.write_str("{n} {{ .. }}")}} }}')
        # Only filter imports, never global type spelling replacements. An
        # otherwise empty grouped import previously retained its final member.
        body="\n".join(lines[7:])
        used=lambda symbol: bool(re.search(r"\b"+symbol+r"\b",body))
        imports=[lines[1]] if used("Optional") else []
        core=[symbol for symbol in ("RequiredNullable","Omittable") if used(symbol)]
        if core:imports.append("use crate::"+("{"+",".join(core)+"}" if len(core)>1 else core[0])+";")
        imports.append(lines[3])
        if used("Value"):imports.append(lines[4])
        if used("BTreeMap"):imports.append(lines[5])
        source="\n".join([lines[0]]+imports+[""]+lines[7:])
        tests=["// Native source-derived codec and presence assertions.",f"use openai::{name}Types::*;","use serde::de::DeserializeOwned;use serde::Serialize;use serde_json::Value;",
               "fn Subset(actual:&Value,expected:&Value)->bool{match expected{Value::Object(m)=>actual.as_object().is_some_and(|a|m.iter().all(|(k,v)|a.get(k).is_some_and(|item|Subset(item,v)))),Value::Array(v)=>actual.as_array().is_some_and(|a|a.len()==v.len()&&a.iter().zip(v).all(|(a,e)|Subset(a,e))),_=>actual==expected}}",
               "fn Check<T:DeserializeOwned+Serialize>(sample:&str,required:&[&str],nullable:&[&str],optionalNonNull:&[&str],requiredNonNull:&[&str]) {let expected:Value=serde_json::from_str(sample).unwrap();let parsed:T=serde_json::from_value(expected.clone()).unwrap_or_else(|error|panic!(\"Model fixture rejected: {error}\"));let wire=serde_json::to_value(parsed).unwrap();assert!(Subset(&wire,&expected));",
               "for key in required{let mut v=expected.clone();v.as_object_mut().unwrap().remove(*key);assert!(serde_json::from_value::<T>(v).is_err(),\"Missing required: {key}\");}",
               "for key in nullable{let mut v=expected.clone();v[*key]=Value::Null;assert!(serde_json::from_value::<T>(v).is_ok(),\"Required nullable: {key}\");}",
               "for key in optionalNonNull.iter().chain(requiredNonNull){let mut v=expected.clone();v[*key]=Value::Null;assert!(serde_json::from_value::<T>(v).is_err(),\"Explicit null not allowed: {key}\");}}"]
        def liststr(values):return "&["+",".join(g.RustString(v) for v in values)+"]"
        for check in checks:
            tests.append(f"#[test]fn {check['test']}(){{")
            for sample in check["samples"]:
                tests.append(f"Check::<{check['rustType']}>({g.Raw(sample)},{liststr(check['required'])},{liststr(check['requiredNullable'])},{liststr(check['optionalNonNull'])},{liststr(check['exactNonNullRequired'])});")
            tests.append("}")
        manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,cohort=name,depth=graph.depth,publicTypeMappings=public,unreconciled=unresolved,fixtures=checks,recordCount=len(graph.records),enumCount=len(graph.enums),unionCount=len(graph.unions),aliasCount=len(aliases),dynamicFallbacks=graph.fallback,records=[dict(canonical=r["file"]+":"+r["canonical"],rustType=r["name"],fields=[g.CleanField(f) for f in r["fields"]]) for r in sorted(graph.records.values(),key=lambda r:r["name"])])
    def fmt(text):
        return subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],cwd=repo,input=text.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace("\r\n","\n")
    return {SourceFile(config):fmt(source),f"tests/{name}TypeTests.rs":fmt("\n".join(tests)),f"docs/{name}TypeContracts.json":audit.Json(manifest)},manifest

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--cohort",type=Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
    files,m=Generate(a.repo,a.upstream_archive,a.cohort)
    for path,text in files.items():
        p=a.repo/path
        if a.check:
            if p.read_bytes()!=text.encode():raise ValueError("Cohort drift "+path)
        else:p.write_bytes(text.encode())
    print("Cohort",m["cohort"],"source refs",len(m["publicTypeMappings"]),"unresolved",len(m["unreconciled"]),"records",m["recordCount"],"dynamic paths",len(m["dynamicFallbacks"]))
if __name__=="__main__":Main()
