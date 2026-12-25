#!/usr/bin/env python3
"""Inventory pinned route dispatch projections and build strict logical JSON shape rules."""
from __future__ import annotations
import argparse, ast, collections, gzip, hashlib, io, json, re, tarfile
from pathlib import Path
from urllib.parse import parse_qsl
import AuditParity as audit
import GenerateIndexedResources as g
from GenerateWireCatalog import ContractGraph, Reachable

DispatchMethods={"_get","_post","_delete","_put","_patch","_get_api_list"}


def Dispatch(graph,row):
    matches=[]
    for cls in graph.Read(row["source"]).body:
        if not isinstance(cls,ast.ClassDef) or cls.name.startswith("Async") or "WithRawResponse" in cls.name or "WithStreamingResponse" in cls.name:continue
        for fn in cls.body:
            if not isinstance(fn,ast.FunctionDef) or fn.name!=row["upstream"].rsplit(".",1)[1]:continue
            for call in ast.walk(fn):
                if (isinstance(call,ast.Call) and isinstance(call.func,ast.Attribute) and call.func.attr in DispatchMethods
                    and isinstance(call.func.value,ast.Name) and call.func.value.id=="self"):
                    matches.append((fn,call))
    if len(matches)!=1:raise ValueError("Ambiguous pinned source dispatch: "+row["upstream"])
    return matches[0]


def KeyDict(node):
    if not isinstance(node,ast.Dict) or any(not isinstance(k,ast.Constant) or not isinstance(k.value,str) for k in node.keys):return None
    return [k.value for k in node.keys]


def FindBody(fn,name,callName):
    matches=[]
    for stmt in fn.body:
        if isinstance(stmt,ast.Assign) and any(g.Last(target)==name for target in stmt.targets) and isinstance(stmt.value,ast.Call) and g.Last(stmt.value.func)==callName:
            matches.append(stmt.value)
    return matches[0] if len(matches)==1 else None


def Projection(fn,expr):
    if expr is None:return None,None,None
    if not isinstance(expr,ast.Call) or g.Last(expr.func)!="maybe_transform" or len(expr.args)!=2:return None,None,"Non-transform projection"
    obj,annotation=expr.args
    if isinstance(obj,ast.Name):
        body=FindBody(fn,obj.id,"deepcopy_with_paths")
        if body and body.args:obj=body.args[0]
    elif isinstance(obj,ast.Attribute) and ast.unparse(obj)=="_runtime_context.body":
        calls=[call for helper in ("prepare_embedding_request","prepare_session_create") if (call:=FindBody(fn,"_runtime_context",helper)) is not None]
        if len(calls)==1 and len(calls[0].args)>1:obj=calls[0].args[1]
    keys=KeyDict(obj)
    return keys,annotation,None if keys is not None else "Source projection dictionary not resolved"


def Options(call):
    opt=next((k.value for k in call.keywords if k.arg=="options"),None)
    if isinstance(opt,ast.Dict) and opt.values:opt=opt.values[0]
    return {k.arg:k.value for k in opt.keywords if k.arg} if isinstance(opt,ast.Call) else {}


class RouteGraph(ContractGraph):
    def ResolveParam(self,row,annotation):
        expr=annotation
        if isinstance(expr,ast.IfExp):raise ValueError("Branch-specific projection required")
        matches=[]
        for file in row["parameterFiles"]:
            result=self.Resolve(file,g.Last(expr))
            if result:matches.append(result)
        if len(matches)!=1:return None
        return matches[0]

    def Project(self,file,definition,keys,seen=frozenset()):
        identity=(file,ast.dump(definition,include_attributes=False))
        if identity in seen:return self.Unknown(file,definition,"Recursive root projection"),set(),[]
        if isinstance(definition,ast.ClassDef):
            if not self.IsRecord(file,definition):return self.Unknown(file,definition,"Root projection is not a record"),set(),[]
            fields=self.Fields(file,definition)
            selected=[]; used=set()
            for name in keys:
                if name not in fields:continue
                field=fields[name];used.add(name)
                selected.append(dict(name=field["wire"],required=field["required"],rule=self.Node(field.get("origin",file),field["annotation"])))
            omitted=[name for name,field in fields.items() if field["required"] and name not in keys]
            # Required fields outside projection may be path/header/transport arguments;
            # record them as evidence rather than treating them as wire-body requirements.
            return self.Rule("record",canonical=file+":"+definition.name,fields=selected,extra=False),used,[dict(canonical=file+":"+definition.name,names=omitted)] if omitted else []
        arms=g.UnionArms(definition)
        if len(arms)>1:
            projected=[];used=set();omitted=[]
            for arm in arms:
                found=self.Resolve(file,g.Last(arm))
                if found:
                    rule,names,outside=self.Project(*found,keys,seen|{identity});projected.append(rule);used.update(names);omitted.extend(outside)
                else:projected.append(self.Unknown(file,arm,"Unresolved root union branch"))
            return self.Rule("union",arms=list(dict.fromkeys(projected))),used,omitted
        name=g.Last(definition);found=self.Resolve(file,name) if name else None
        if found:return self.Project(*found,keys,seen|{identity})
        return self.Unknown(file,definition,"Projected root alias unresolved"),set(),[]

    def Location(self,row,fn,expression):
        if expression is None:return dict(mode="none",rule=None,keys=[])
        keys,annotation,gap=Projection(fn,expression)
        if gap or annotation is None:return dict(mode="unresolved",rule=None,keys=keys or [],reason=gap or "No parameter annotation")
        variants=[("stream",annotation.body),("buffered",annotation.orelse)] if isinstance(annotation,ast.IfExp) and ast.unparse(annotation.test)=="stream" else [("default",annotation)]
        result=[]
        for mode,ann in variants:
            found=self.ResolveParam(row,ann)
            if not found:result.append(dict(mode=mode,annotation=ast.unparse(ann),rule=None,unmapped=keys));continue
            rule,used,outside=self.Project(*found,keys)
            result.append(dict(mode=mode,annotation=ast.unparse(ann),canonical=found[0]+":"+self.CanonicalName(*found),rule=rule,unmapped=sorted(set(keys)-used),requiredOutsideProjection=outside))
        return dict(mode="logical-object",keys=keys,variants=result)

    def ContentRule(self,row,node):
        # Source return names are normally imported directly by each resource.
        # Attribute references must match an exact index-linked source declaration.
        file=row["source"]
        if isinstance(node,ast.Attribute):
            matches=[link for link in row["returnLinks"] if link["name"]==g.Last(node)]
            if len(matches)==1:return self.Node(matches[0]["file"],ast.Name(id=matches[0]["name"]))
            return self.Unknown(file,node,"Qualified return expression not uniquely linked")
        return self.Node(file,node)

    def PageRule(self,row,node):
        name=g.Last(node.value) if isinstance(node,ast.Subscript) else ""
        args=g.Args(node)
        if len(args)!=1:return None
        found=self.Resolve(row["source"],name)
        if not found or not isinstance(found[1],ast.ClassDef) or not name.startswith("Sync"):return None
        file,cls=found; fields=[]
        for field in self.Fields(file,cls).values():
            annotation=field["annotation"]
            if field["wire"]=="data" and ast.unparse(g.Unwrap(annotation))=="List[_T]":
                rule=self.Rule("array",item=self.ContentRule(row,args[0]))
            else:rule=self.Node(field.get("origin",file),annotation)
            fields.append(dict(name=field["wire"],required=field["required"],rule=rule))
        return self.Rule("record",canonical=file+":"+cls.name+"["+ast.unparse(args[0])+"]",fields=fields,extra=True)

    def Result(self,row,fn,call):
        kw={k.arg:k.value for k in call.keywords if k.arg};cast=kw.get("cast_to")
        if call.func.attr=="_get_api_list":
            rule=self.PageRule(row,fn.returns)
            return dict(mode="page" if rule is not None else "unresolved",rule=rule,annotation=ast.unparse(fn.returns))
        if cast is None:return dict(mode="unresolved",rule=None,reason="No cast_to")
        if isinstance(cast,ast.Call) and g.Last(cast.func)=="cast" and len(cast.args)==2:cast=cast.args[1]
        name=g.Last(cast)
        if name=="NoneType":return dict(mode="empty",rule=None,annotation=ast.unparse(cast))
        if name=="HttpxBinaryResponseContent":return dict(mode="binary",rule=None,annotation=ast.unparse(cast))
        if name=="str":return dict(mode="text",rule=None,annotation=ast.unparse(cast))
        if isinstance(cast,ast.Call) and g.Last(cast.func)=="_create_response_format_type":
            arms=[a for a in g.UnionArms(fn.returns) if g.Last(a)!="str" and not (isinstance(a,ast.Subscript) and g.Last(a.value)=="Stream")]
            if not arms:return dict(mode="unresolved",rule=None,reason="No JSON media alternatives")
            rules=[self.ContentRule(row,a) for a in arms];rule=rules[0] if len(rules)==1 else self.Rule("union",arms=list(dict.fromkeys(rules)))
            return dict(mode="format-dependent",rule=rule,annotation=ast.unparse(fn.returns),caveat="Only JSON alternatives; explicit text formats remain different transport.")
        return dict(mode="json",rule=self.ContentRule(row,cast),annotation=ast.unparse(cast))

    def Events(self,row,call):
        kw={k.arg:k.value for k in call.keywords if k.arg};expr=kw.get("stream_cls")
        if expr is None:return None
        if isinstance(expr,ast.Subscript) and len(g.Args(expr))==1:
            arg=g.Args(expr)[0];return dict(mode="event-json",rule=self.ContentRule(row,arg),annotation=ast.unparse(expr))
        return dict(mode="managed-stream",rule=None,annotation=ast.unparse(expr),reason="Managed stream class behavior is not a JSON annotation")

    def Operation(self,row):
        fn,call=Dispatch(self,row);kw={k.arg:k.value for k in call.keywords if k.arg};opt=Options(call)
        path=call.args[0];path=path.args[0] if isinstance(path,ast.Call) else path
        literal=ast.literal_eval(path)
        method=call.func.attr.removeprefix("_").upper()
        if method=="GET_API_LIST":method=ast.literal_eval(kw.get("method",ast.Constant(value="GET"))).upper()
        if (method,literal)!=(row["method"],row["path"]):raise ValueError("Pinned dispatch mismatch: "+row["upstream"])
        body=kw.get("body")
        if isinstance(body,ast.Name) and body.id=="multipart_body":
            assignment=FindBody(fn,"multipart_body","maybe_transform")
            if assignment:body=assignment
        multipart="files" in kw
        result=dict(upstream=row["upstream"],source=row["source"],line=fn.lineno,dispatchLine=call.lineno,method=method,path=literal,
            pathParameters=re.findall(r"\{(\w+)\}",literal),fixedQuery=parse_qsl(literal.partition("?")[2]),
            body=self.Location(row,fn,body),query=self.Location(row,fn,opt.get("query")),result=self.Result(row,fn,call),events=self.Events(row,call),multipart=multipart)
        if multipart:
            result["body"]["transportCaveat"]="Logical parameters before file extraction/SDP serialization; byte parts and filenames require separate wire proofs."
            result["fileExtractions"]=[ast.unparse(c) for c in ast.walk(fn) if isinstance(c,ast.Call) and g.Last(c.func) in ("extract_files","encode_multipart")]
        result["security"] = ast.literal_eval(opt["security"]) if "security" in opt else None
        result["headerAssignments"] = [ast.unparse(stmt.value) for stmt in ast.walk(fn) if isinstance(stmt,ast.Assign) and any(g.Last(t)=="extra_headers" for t in stmt.targets)]
        result["requestTransforms"]=[ast.unparse(c.func) for c in ast.walk(fn) if isinstance(c,ast.Call) and g.Last(c.func) in ("prepare_embedding_request","prepare_session_create")]
        return result


def Main():
    p=argparse.ArgumentParser();p.add_argument("--repo",type=Path,required=True);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--output",type=Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
    if hashlib.sha256(a.upstream_archive.read_bytes()).hexdigest()!=audit.ArchiveSha:raise ValueError("Archive pin mismatch")
    indexed=json.loads((a.repo/"docs/ApiInventory.json").read_text(encoding="utf8"))["routes"]
    with tarfile.open(fileobj=io.BytesIO(gzip.decompress(a.upstream_archive.read_bytes())),mode="r:") as tar:
        graph=RouteGraph(tar)
        operations=[graph.Operation(row) for row in indexed]
    assert len({op["upstream"] for op in operations})==429
    unknown={i for i,n in enumerate(graph.nodes) if n["kind"]=="unsupported"}
    gaps=[];cases=collections.Counter()
    for operation in operations:
        for stage in ("body","query","result","events"):
            shape=operation.get(stage)
            if shape is None:continue
            for branch in shape.get("variants",[shape]):
                mode=branch["mode"];rule=branch.get("rule")
                unsupported=sorted(Reachable(graph.nodes,rule)&unknown) if rule is not None else []
                branch["reachableUnsupportedRules"]=unsupported
                if unsupported or branch.get("unmapped") or mode=="unresolved" or (rule is None and stage in ("body","query") and mode!="none"):
                    gaps.append(dict(upstream=operation["upstream"],stage=stage,mode=mode,unsupported=unsupported,unmapped=branch.get("unmapped",[])))
                cases[(stage,"rule" if rule is not None and not unsupported and not branch.get("unmapped") else "unverified" if unsupported or branch.get("unmapped") else mode)]+=1
    summary=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,operationCount=len(operations),stageCounts={".".join(k):v for k,v in sorted(cases.items())},ruleKinds=dict(collections.Counter(n["kind"] for n in graph.nodes)),gapCount=len(gaps),caveat="Source-derived logical shape, not transport, runtime, request defaults, selectors, endpoint behavior, or live parity. Explicit open and unsupported annotations remain distinct.")
    data=dict(**summary,operations=operations,nodes=graph.nodes,gaps=gaps)
    rendered=(json.dumps(data,ensure_ascii=False,separators=(",",":"))+"\n").encode("utf8")
    if a.check:
        if not a.output.is_file() or a.output.read_bytes()!=rendered:raise ValueError("Route graph regeneration mismatch")
    else:
        a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_bytes(rendered)
    print(audit.Json(summary),end="")
    for gap in gaps[:40]:print(gap)
    print("Unsupported:",[n for n in graph.nodes if n["kind"]=="unsupported"][:20])


if __name__=="__main__":Main()
