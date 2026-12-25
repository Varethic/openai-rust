#!/usr/bin/env python3
"""Source-only bounded JSON wire contract graph; never execute upstream code."""
from __future__ import annotations
import argparse, ast, collections, hashlib, json, tarfile
from pathlib import Path

import AuditParity as audit
import GenerateIndexedResources as g
from GeneratePublicTypes import StrictGraph, IsFunctionalTypedDict

class ContractGraph(StrictGraph):
    def __init__(self,tar):
        super().__init__(tar,0)
        self.nodes=[]
        self.intern={}
    def Intern(self,key,build):
        if key in self.intern:return self.intern[key]
        if len(self.nodes)>=200000:raise ValueError("Catalog graph bound")
        idx=len(self.nodes);self.intern[key]=idx;self.nodes.append(None)
        self.nodes[idx]=build()
        return idx
    def Rule(self,kind,**details):
        row=dict(kind=kind,**details)
        return self.Intern(("rule",audit.Json(row)),lambda:row)
    def Unknown(self,file,node,reason):
        return self.Rule("unsupported",source=file,annotation=ast.unparse(node),reason=reason)
    def CanonicalName(self,file,definition):
        if isinstance(definition,ast.ClassDef):return definition.name
        for statement in self.Read(file).body:
            if isinstance(statement,ast.AnnAssign) and statement.value is definition:return g.Last(statement.target)
            if isinstance(statement,ast.Assign) and statement.value is definition:
                return ",".join(g.Last(x) for x in statement.targets)
        return ast.unparse(definition)
    def IsRecord(self,file,node,seen=frozenset()):
        key=(file,node.name)
        if key in seen:return False
        for base in node.bases:
            if g.Last(base) in ("TypedDict","BaseModel"):return True
            resolved=self.Resolve(file,g.Last(base))
            if resolved and IsFunctionalTypedDict(resolved[1]):return True
            if resolved and isinstance(resolved[1],ast.ClassDef) and self.IsRecord(*resolved,seen|{key}):return True
        return False
    def RecordNode(self,file,node):
        key=("record",file,node.name)
        def Build():
            if any(g.Last(b) in ("Enum","StrEnum","IntEnum") for b in node.bases):
                try:
                    vals=[ast.literal_eval(x.value) for x in node.body if isinstance(x,(ast.Assign,ast.AnnAssign)) and x.value is not None]
                    if vals and all(isinstance(x,(str,bool,int,float)) for x in vals):return dict(kind="literal",values=vals,canonical=file+":"+node.name)
                except (ValueError,TypeError,SyntaxError):pass
            if not self.IsRecord(file,node):
                return dict(kind="unsupported",source=file,annotation=node.name,reason="Not a proven TypedDict/BaseModel record")
            fields=[]
            for field in self.Fields(file,node).values():
                fields.append(dict(name=field["wire"],required=field["required"],
                    rule=self.Node(field.get("origin",file),field["annotation"])))
            if len({f["name"] for f in fields})!=len(fields):raise ValueError("Conflicting field aliases "+file+":"+node.name)
            return dict(kind="record",canonical=file+":"+node.name,fields=fields,extra=not self.IsTyped(file,node))
        return self.Intern(key,Build)
    def FunctionalRecord(self,file,node):
        args=node.args
        if len(args)<2 or not isinstance(args[0],ast.Constant) or not isinstance(args[1],ast.Dict):
            return dict(kind="unsupported",source=file,annotation=ast.unparse(node),reason="Unsupported functional TypedDict syntax")
        total=next((bool(k.value.value) for k in node.keywords if k.arg=="total" and isinstance(k.value,ast.Constant)),True)
        fields=[]
        for k,v in zip(args[1].keys,args[1].values):
            if not isinstance(k,ast.Constant) or not isinstance(k.value,str):
                return dict(kind="unsupported",source=file,annotation=ast.unparse(node),reason="Dynamic functional TypedDict field")
            flag=g.Last(v.value) if isinstance(v,ast.Subscript) else ""
            required=True if flag=="Required" else False if flag=="NotRequired" else total
            fields.append(dict(name=k.value,required=required,rule=self.Node(file,v)))
        return dict(kind="record",canonical=file+":"+str(args[0].value),fields=fields,extra=False)
    def Node(self,file,node):
        node=g.Unwrap(node)
        key=("expr",file,ast.dump(node,include_attributes=False))
        return self.Intern(key,lambda:self.Build(file,node))
    def Build(self,file,node):
        arms=g.UnionArms(node)
        if len(arms)>1:return dict(kind="union",arms=list(dict.fromkeys(self.Node(file,a) for a in arms)))
        if isinstance(node,ast.Constant):
            if node.value is None:return dict(kind="null")
            if isinstance(node.value,str):
                try:return dict(kind="ref",target=self.Node(file,ast.parse(node.value,mode="eval").body))
                except (ValueError,SyntaxError,RecursionError):pass
        if isinstance(node,ast.Call):
            name=g.Last(node.func)
            if name=="TypedDict":return self.FunctionalRecord(file,node)
            if name=="TypeAliasType" and len(node.args)>=2:return dict(kind="ref",target=self.Node(file,node.args[1]))
        if isinstance(node,ast.Subscript):
            base=g.Last(node.value);args=g.Args(node)
            if base=="Literal":
                try:
                    values=[ast.literal_eval(a) for a in args]
                    if values and all(x is None or isinstance(x,(str,bool,int,float)) for x in values):
                        return dict(kind="literal",values=values)
                except (ValueError,TypeError,SyntaxError):pass
                return dict(kind="unsupported",source=file,annotation=ast.unparse(node),reason="Unsupported literal expression")
            if base in ("List","list","Sequence","SequenceNotStr","Iterable","Collection","Set","set","FrozenSet","frozenset") and len(args)==1:
                return dict(kind="array",item=self.Node(file,args[0]))
            if base in ("Dict","dict","Mapping","MutableMapping") and len(args)==2:
                # JSON object keys are strings. Non-string key annotations are explicit, not silently coerced.
                return dict(kind="map",key=self.Node(file,args[0]),value=self.Node(file,args[1]))
            if base in ("Tuple","tuple"):
                if len(args)==2 and isinstance(args[1],ast.Constant) and args[1].value is Ellipsis:
                    return dict(kind="array",item=self.Node(file,args[0]))
                return dict(kind="tuple",items=[self.Node(file,a) for a in args])
            return dict(kind="unsupported",source=file,annotation=ast.unparse(node),reason="Unsupported generic annotation")
        name=g.Last(node)
        primitive={"str":"string","StrictStr":"string","int":"integer","StrictInt":"integer",
            "float":"number","StrictFloat":"number","bool":"boolean","StrictBool":"boolean",
            "NoneType":"null","Any":"open","object":"open","JSONValue":"open","JsonValue":"open",
            "NotGiven":"never","Omit":"never","Never":"never","NoReturn":"never"}
        if name in primitive:return dict(kind=primitive[name])
        if name in ("dict","Dict","Mapping"):
            return dict(kind="map",key=self.Rule("string"),value=self.Rule("open"))
        if name in ("list","List","Sequence"):
            return dict(kind="array",item=self.Rule("open"))
        resolved=self.Resolve(file,name)
        if resolved:
            target,definition=resolved
            if isinstance(definition,ast.ClassDef):return dict(kind="ref",target=self.RecordNode(target,definition))
            return dict(kind="ref",target=self.Node(target,definition))
        return dict(kind="unsupported",source=file,annotation=ast.unparse(node),reason="Unresolved or non-JSON annotation")
    def Root(self,reference):
        module,name=reference.rsplit(".",1)
        file=self.ModuleFile(module)
        resolved=self.Resolve(file,name) if file else None
        if resolved:
            target,definition=resolved
            node=self.RecordNode(target,definition) if isinstance(definition,ast.ClassDef) else self.Node(target,definition)
            return dict(reference=reference,canonical=target+":"+self.CanonicalName(target,definition),rule=node)
        return dict(reference=reference,canonical=None,rule=self.Rule("unsupported",source=file or module,annotation=name,reason="Public export not resolved"))

def Children(node):
    k=node["kind"]
    if k=="ref":return [node["target"]]
    if k=="union":return node["arms"]
    if k=="array":return [node["item"]]
    if k=="map":return [node["key"],node["value"]]
    if k=="tuple":return node["items"]
    if k=="record":return [f["rule"] for f in node["fields"]]
    return []

def Reachable(nodes,root):
    pending=[root];seen=set()
    while pending:
        idx=pending.pop()
        if idx in seen:continue
        seen.add(idx);pending.extend(Children(nodes[idx]))
    return seen

def Main():
    p=argparse.ArgumentParser();p.add_argument("--repo",type=Path,required=True);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--out",type=Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
    if hashlib.sha256(a.upstream_archive.read_bytes()).hexdigest()!=audit.ArchiveSha:raise ValueError("Archive pin mismatch")
    refs={x["upstream"] for x in json.loads((a.repo/"docs/TypeInventory.json").read_text(encoding="utf8"))["types"]}
    with tarfile.open(a.upstream_archive) as tar:
        graph=ContractGraph(tar)
        roots=[graph.Root(ref) for ref in sorted(refs)]
    assert all(x is not None for x in graph.nodes)
    unsupported={i for i,n in enumerate(graph.nodes) if n["kind"]=="unsupported"}
    for root in roots:
        root["reachableUnsupportedRules"]=sorted(Reachable(graph.nodes,root["rule"])&unsupported)
    summary=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,publicRoots=len(roots),canonicalResolved=sum(r["canonical"] is not None for r in roots),
        ruleKinds=dict(collections.Counter(n["kind"] for n in graph.nodes)),rootsWithUnsupported=sum(bool(r["reachableUnsupportedRules"]) for r in roots),
        caveat="Strict JSON wire annotations only; not Python coercion/default/identity, live API, or static Rust nominal type parity. Unsupported rules are explicit.")
    catalog=dict(**summary,roots=roots,nodes=graph.nodes)
    generated=(json.dumps(catalog,ensure_ascii=False,separators=(",",":"))+"\n").encode("utf8")
    if a.check:
        if not a.out.is_file() or a.out.read_bytes()!=generated:raise ValueError("Wire catalog regeneration mismatch")
    else:
        a.out.parent.mkdir(parents=True,exist_ok=True)
        a.out.write_bytes(generated)
    print(audit.Json(summary),end="")
    print("Unsupported examples:",[(i,n["annotation"],n["reason"]) for i,n in enumerate(graph.nodes) if n["kind"]=="unsupported"][:40])
if __name__=="__main__":Main()
