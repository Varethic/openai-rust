#!/usr/bin/env python3
"""Generate bounded typed Rust route adapters from the exact public source AST.

Only selected JSON families are emitted. Unknown/deep/ambiguous annotations
are deliberately represented as Value and listed in the contract inventory.
The generator never imports an upstream module or executes its source.
"""
from __future__ import annotations
import argparse, ast, collections, hashlib, importlib.util, json, posixpath, re, subprocess, tarfile
from pathlib import Path
from urllib.parse import parse_qsl, quote
import AuditParity as audit

Cohort=("client.conversations.","client.beta.responses.","client.evals.","client.completions.","client.decisions.","client.safety.")
ExtraCohort=("client.beta.","client.containers.","client.content_provenance_checks.","client.live.","client.realtime.","client.skills.","client.videos.","client.webhooks.")
ExtraExcluded={
 "client.beta.agents.sessions.artifacts.content":"binary",
 "client.beta.agents.sessions.events.stream":"SSE-only",
 "client.containers.files.content.retrieve":"binary",
 "client.containers.files.create":"multipart",
 "client.content_provenance_checks.create":"multipart",
 "client.live.sessions.download_recording":"binary",
 "client.realtime.calls.create":"multipart/SDP",
 "client.skills.content.retrieve":"binary",
 "client.skills.create":"multipart",
 "client.skills.versions.content.retrieve":"binary",
 "client.skills.versions.create":"multipart",
 "client.videos.create":"multipart",
 "client.videos.create_character":"multipart",
 "client.videos.download_content":"binary",
 "client.videos.edit":"multipart",
 "client.videos.extend":"multipart",
}
RustWords=set("as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try gen".split())

def Pascal(value):
    result="".join(part[:1].upper()+part[1:] for part in re.split(r"[^A-Za-z0-9]+",value) if part)
    if not result:result="Empty"
    if result[0].isdigit():result="Value"+result
    return result

def Camel(value):
    p=Pascal(value);v=p[:1].lower()+p[1:]
    return "wire"+p if v in RustWords else v

def RustString(value):
    return json.dumps(value,ensure_ascii=False)

def Raw(value):
    text=json.dumps(value,ensure_ascii=False,separators=(",",":"))
    for count in range(1,16):
        marker="#"*count
        if '"'+marker not in text:return f'r{marker}"{text}"{marker}'
    raise ValueError("Raw test string delimiter")

def Last(node):
    if isinstance(node,ast.Name):return node.id
    if isinstance(node,ast.Attribute):return node.attr
    return ""

def Args(node):
    return list(node.slice.elts) if isinstance(node,ast.Subscript) and isinstance(node.slice,ast.Tuple) else [node.slice] if isinstance(node,ast.Subscript) else []

def Unwrap(node):
    while isinstance(node,ast.Subscript) and Last(node.value) in ("Annotated","Required","NotRequired"):
        node=Args(node)[0]
    return node

def UnionArms(node):
    node=Unwrap(node)
    if isinstance(node,ast.BinOp) and isinstance(node.op,ast.BitOr):return UnionArms(node.left)+UnionArms(node.right)
    if isinstance(node,ast.Subscript) and Last(node.value)=="Union":return sum((UnionArms(x) for x in Args(node)),[])
    if isinstance(node,ast.Subscript) and Last(node.value)=="Optional":return UnionArms(Args(node)[0])+[ast.Constant(value=None)]
    return [node]

def Nullable(node):
    arms=UnionArms(node)
    values=[x for x in arms if not (isinstance(x,ast.Constant) and x.value is None) and Last(x)!="NoneType"]
    if len(values)!=len(arms):
        if not values:return True,ast.Constant(value=None)
        if len(values)==1:return True,values[0]
        return True,ast.Subscript(value=ast.Name(id="Union"),slice=ast.Tuple(elts=values))
    return False,node

def Alias(node,standard):
    for item in ast.walk(node):
        if isinstance(item,ast.keyword) and item.arg=="alias" and isinstance(item.value,ast.Constant) and isinstance(item.value.value,str):
            return item.value.value
    return standard

class Graph:
    def __init__(self,tar,depth):
        self.tar=tar;self.depth=depth;self.trees={};self.records={};self.enums={};self.unions={};self.progress=set()
        self.fallback=[];self.sourceMap={}
        self.members=set(tar.getnames())
    def Read(self,file):
        if file not in self.trees:
            text=self.tar.extractfile(audit.Prefix+file).read().decode()
            self.trees[file]=ast.parse(text,filename=file)
        return self.trees[file]
    def ModuleName(self,file):
        path=file.removeprefix("src/").removesuffix(".py")
        if path.endswith("/__init__"):path=path.removesuffix("/__init__")
        return path.replace("/",".")
    def ModuleFile(self,module):
        path="src/"+module.replace(".","/")
        for file in (path+".py",path+"/__init__.py"):
            if audit.Prefix+file in self.members:return file
        return None
    def Resolve(self,file,name,seen=None):
        seen=set() if seen is None else seen
        key=(file,name)
        if key in seen:return None
        seen.add(key)
        for node in self.Read(file).body:
            if isinstance(node,ast.ClassDef) and node.name==name:return file,node
            if isinstance(node,ast.AnnAssign) and Last(node.target)==name and node.value is not None:return file,node.value
            if isinstance(node,ast.Assign) and any(Last(x)==name for x in node.targets):return file,node.value
            if isinstance(node,ast.ImportFrom):
                for alias in node.names:
                    if (alias.asname or alias.name)!=name:continue
                    if node.level:
                        mod=self.ModuleName(file)
                        package=mod if file.endswith("/__init__.py") else mod.rsplit(".",1)[0]
                        try: module=importlib.util.resolve_name("."*node.level+(node.module or ""),package)
                        except (ImportError,ValueError):continue
                    else:module=node.module or ""
                    target=self.ModuleFile(module)
                    if target:return self.Resolve(target,alias.name,seen)
        return None
    def ModelName(self,file,name):
        stem=Pascal(Path(file).stem);prefix="Gen"
        scope=file.removeprefix("src/openai/types/").split("/")[:-1]
        context="".join(Pascal(p) for p in scope)
        # Include scope and source class to preserve distinct source identity.
        return prefix+context+(stem if stem.lower()!=Pascal(name).lower() else "")+Pascal(name)
    def Fields(self,file,node):
        fields={}
        for base in node.bases:
            if Last(base) in ("TypedDict","BaseModel","Generic"):continue
            resolved=self.Resolve(file,Last(base))
            if resolved and isinstance(resolved[1],ast.ClassDef):
                fields.update(self.Fields(*resolved))
        typed=any(Last(base)=="TypedDict" for base in node.bases) or not any(Last(base)=="BaseModel" for base in node.bases)
        total=next((bool(k.value.value) for k in node.keywords if k.arg=="total" and isinstance(k.value,ast.Constant)),True)
        for item in node.body:
            if not isinstance(item,ast.AnnAssign) or not isinstance(item.target,ast.Name):continue
            name=item.target.id
            if name.startswith("_"):continue
            ann=item.annotation;flag=Last(ann.value) if isinstance(ann,ast.Subscript) else ""
            required=(total if typed else item.value is None)
            if flag=="Required":required=True
            elif flag=="NotRequired":required=False
            # Migrate the source-audited grader response required/default aliases first.
            # Other previously published route models keep their existing field types until their own migration.
            elif not typed and file=="src/openai/types/fine_tuning/alpha/grader_run_response.py" and isinstance(item.value,ast.Call) and Last(item.value.func) in ("Field","FieldInfo"):
                default=next((k.value for k in item.value.keywords if k.arg=="default"),item.value.args[0] if item.value.args else None)
                factory=any(k.arg=="default_factory" for k in item.value.keywords)
                required=not factory and (default is None or isinstance(default,ast.Constant) and default.value is Ellipsis)
            ann=Unwrap(ann)
            wire=Alias(item.annotation,name)
            if item.value is not None:wire=Alias(item.value,wire)
            fields[name]=dict(name=name,wire=wire,annotation=ann,required=required,typed=typed)
        return fields
    def Fallback(self,file,node,context,reason):
        self.fallback.append(dict(file=file,annotation=ast.unparse(node),context=context,reason=reason))
        return "Value",{"fixture":True},False
    def Literal(self,file,node,context):
        try:values=[ast.literal_eval(x) for x in Args(node)]
        except Exception:return self.Fallback(file,node,context,"Unresolved literal")
        if values and all(isinstance(v,str) for v in values):
            name=context+"Literal";used=set();variants=[]
            for i,v in enumerate(values):
                var=Pascal(v)
                if var in used:var+=str(i)
                if var in RustWords:var="Choice"+var
                used.add(var);variants.append((var,v))
            self.enums[name]=variants
            return name,values[0],True
        if values and all(isinstance(v,bool) for v in values):return "bool",values[0],len(set(values))==2
        if values and all(isinstance(v,int) for v in values):return "i64",values[0],False
        return self.Fallback(file,node,context,"Mixed literal variants")
    def Type(self,file,node,context,depth):
        node=Unwrap(node)
        nullable,nonnull=Nullable(node)
        if nullable:
            rust,sample,exact=self.Type(file,nonnull,context+"Value",depth)
            return f"Option<{rust}>",sample,exact
        node=nonnull
        arms=UnionArms(node)
        if len(arms)>1:
            if any(Last(x)=="str" for x in arms) and all(Last(x)=="str" or isinstance(x,ast.Subscript) and Last(x.value)=="Literal" and all(isinstance(y,ast.Constant) and isinstance(y.value,str) for y in Args(x)) for x in arms):
                return "String","fixture",True
            if all(Last(x) in ("int","float") for x in arms):
                return "serde_json::Number",1,True
            if depth<0 or len(arms)>16:return self.Fallback(file,node,context,"Broad/deep union retained as raw JSON")
            candidates=[];exact=True
            for index,arm in enumerate(arms):
                rust,sample,armExact=self.Type(file,arm,context+"Arm"+str(index),depth-1)
                exact=exact and armExact
                if rust not in [r[1] for r in candidates]:candidates.append(("Alternative"+str(index+1),rust,sample))
            if len(candidates)==1:return candidates[0][1],candidates[0][2],exact
            if any(r[1]=="Value" for r in candidates):return self.Fallback(file,node,context,"Union contains an open raw arm; preserve original wire")
            name=context+"Union"
            self.unions[name]=[(a,b) for a,b,_ in candidates]
            # Unannotated unions may have overlapping shapes; report ambiguity.
            return name,candidates[0][2],False
        if isinstance(node,ast.Constant) and node.value is None:return "Value",None,True
        if isinstance(node,ast.Subscript):
            base=Last(node.value);args=Args(node)
            if base=="Literal":return self.Literal(file,node,context)
            if base in ("List","list","Sequence","SequenceNotStr","Iterable","Collection","Set","FrozenSet") and len(args)==1:
                typ,sample,exact=self.Type(file,args[0],context+"Item",depth-1)
                return f"Vec<{typ}>",[sample],exact
            if base in ("Dict","dict","Mapping","MutableMapping") and len(args)==2 and Last(args[0])=="str":
                typ,sample,exact=self.Type(file,args[1],context+"Entry",depth-1)
                return f"BTreeMap<String,{typ}>",{"fixture":sample},exact
            return self.Fallback(file,node,context,"Unsupported generic annotation")
        if isinstance(node,ast.Constant) and isinstance(node.value,str):
            try:return self.Type(file,ast.parse(node.value,mode="eval").body,context,depth)
            except (SyntaxError,RecursionError):return self.Fallback(file,node,context,"Forward annotation unresolved")
        name=Last(node)
        primitive={"str":("String","fixture"),"int":("i64",1),"float":("f64",0.5),"bool":("bool",True),"object":("Value",{"fixture":True}),"Any":("Value",{"fixture":True}),"Metadata":("BTreeMap<String,String>",{"fixture":"value"})}
        if name=="Metadata":
            metadata=self.Resolve(file,name)
            if metadata and isinstance(metadata[1],ast.ClassDef):
                primitive.pop("Metadata")
        if name in primitive:
            typ,sample=primitive[name];return typ,sample,name not in ("object","Any")
        if depth<0:return self.Fallback(file,node,context,"Depth bounded; explicit dynamic field")
        resolved=self.Resolve(file,name)
        if resolved:
            target,definition=resolved
            if isinstance(definition,ast.ClassDef):
                key=(target,definition.name)
                rust=self.ModelName(*key)
                if key in self.progress:return self.Fallback(file,node,context,"Recursive type retained as raw JSON")
                rec=self.Record(target,definition,depth-1)
                return f"Box<{rust}>",rec["sample"],rec["exact"]
            if depth>0:return self.Type(target,definition,context,depth-1)
        return self.Fallback(file,node,context,"Unresolved alias; explicit raw JSON")
    def Field(self,file,field,context,depth,response=False):
        nullable,ann=Nullable(field["annotation"])
        rust,sample,exact=self.Type(file,ann,context+Pascal(field["name"]),depth)
        required=field["required"]
        fieldType=rust;attrs=[]
        if nullable and required:fieldType=f"RequiredNullable<{rust}>"
        elif nullable and not required:
            fieldType=f"Optional<{rust}>";attrs+=["default",'skip_serializing_if = "Optional::IsMissing"']
        elif not required:
            fieldType=f"Option<{rust}>";attrs+=["default",'skip_serializing_if = "Option::is_none"']
        fieldName=Camel(field["name"])
        if field["wire"]!=fieldName:attrs.append("rename = "+RustString(field["wire"]))
        return dict(**field,field=fieldName,type=fieldType,attrs=attrs,sample=sample,exact=exact,nullable=nullable,annotationText=ast.unparse(field["annotation"]))
    def Record(self,file,node,depth):
        key=(file,node.name)
        if key in self.records:return self.records[key]
        self.progress.add(key)
        name=self.ModelName(file,node.name)
        fields=[self.Field(file,f,name,depth,response=True) for f in self.Fields(file,node).values()]
        sample={f["wire"]:f["sample"] for f in fields}
        typed=not any(Last(b)=="BaseModel" for b in node.bases)
        record=dict(name=name,file=file,canonical=node.name,fields=fields,sample=sample,exact=all(f["exact"] for f in fields),flatten=not typed)
        self.records[key]=record
        self.progress.remove(key)
        self.sourceMap[f"{file}:{node.name}"]=name
        return record
    def Return(self,file,name):
        match=re.fullmatch(r"([\w]+)\[(\w+)\]",name)
        page=match[1] if match else None; simple=match[2] if match else name
        resolved=self.Resolve(file,simple)
        if resolved and isinstance(resolved[1],ast.ClassDef):
            record=self.Record(*resolved,self.depth)
            typ,sample,exact=record["name"],record["sample"],record["exact"]
        elif resolved:
            typ,sample,exact=self.Type(resolved[0],resolved[1],"Gen"+Pascal(simple)+"Root",self.depth)
        else:
            typ,sample,exact="Value",{"id":"fixture","type":"message","content":[]},False
        if page in ("SyncCursorPage","AsyncCursorPage"):
            return f"IndexedPage<{typ},false>",dict(data=[sample],object="list",has_more=False),exact
        if page in ("SyncConversationCursorPage","AsyncConversationCursorPage"):
            return f"IndexedPage<{typ},true>",dict(data=[sample],object="list",has_more=False,last_id="fixture-cursor"),exact
        if page in ("SyncNextCursorPage","AsyncNextCursorPage","SyncTokenPage","AsyncTokenPage"):
            token="true" if "Token" in page else "false"
            return f"IndexedNextPage<{typ},{token}>",dict(data=[sample],has_more=False,next="fixture-token"),exact
        if page:
            return f"IndexedList<{typ}>",dict(data=[sample],object="list"),False
        return typ,sample,exact

def RuntimeDeprecation(node,operation):
    notices=[]
    for decorator in node.decorator_list:
        if not isinstance(decorator,ast.Call) or Last(decorator.func)!="deprecated":continue
        category=next((k.value for k in decorator.keywords if k.arg=="category"),None)
        if isinstance(category,ast.Constant) and category.value is None:continue
        if category is not None and Last(category)!="DeprecationWarning":raise ValueError("Unmapped runtime warning category "+operation)
        if not decorator.args:raise ValueError("Missing runtime notice "+operation)
        message=ast.literal_eval(decorator.args[0])
        if not isinstance(message,str):raise ValueError("Nonliteral runtime notice "+operation)
        notices.append(message)
    if len(set(notices))>1:raise ValueError("Conflicting runtime deprecations "+operation)
    return notices[0] if notices else None


def ExtractOperation(graph,row,extra=False):
    source=row["source"];name=row["upstream"].rsplit(".",1)[1]
    candidates=[]
    for cls in graph.Read(source).body:
        if not isinstance(cls,ast.ClassDef) or cls.name.startswith("Async") or "WithRawResponse" in cls.name or "WithStreamingResponse" in cls.name:continue
        for node in cls.body:
            if not isinstance(node,ast.FunctionDef) or node.name!=name:continue
            for call in ast.walk(node):
                if isinstance(call,ast.Call) and isinstance(call.func,ast.Attribute) and call.func.attr in ("_get","_post","_put","_patch","_delete","_get_api_list") and isinstance(call.func.value,ast.Name) and call.func.value.id=="self":
                    candidates.append((node,call))
    if len(candidates)!=1:raise ValueError("Ambiguous route dispatch: "+row["upstream"])
    node,call=candidates[0];kw={k.arg:k.value for k in call.keywords if k.arg}
    fixedBeta=None;fixedAccept=None;pinnedIdempotency=False
    if extra:
        if "files" in kw or ast.unparse(kw.get("cast_to",ast.Constant(value=None))).endswith("HttpxBinaryResponseContent"):
            raise ValueError("Special transport incorrectly selected "+row["upstream"])
        if isinstance(kw.get("stream"),ast.Constant) and kw["stream"].value is True:raise ValueError("SSE-only transport selected")
        for assignment in ast.walk(node):
            if not isinstance(assignment,ast.Assign) or not any(Last(t)=="extra_headers" for t in assignment.targets):continue
            if not isinstance(assignment.value,ast.Dict):raise ValueError("Unmapped header assignment")
            for k,v in zip(assignment.value.keys,assignment.value.values):
                if k is None:
                    if isinstance(v,ast.Call) and Last(v.func)=="strip_not_given":
                        if ast.unparse(v.args[0])!="{'Idempotency-Key': idempotency_key}":raise ValueError("Unmapped idempotency header")
                        pinnedIdempotency=True
                    continue
                key=ast.literal_eval(k);value=ast.literal_eval(v)
                if key=="OpenAI-Beta":fixedBeta=value
                elif key=="Accept" and value=="*/*":fixedAccept=value
                else:raise ValueError("Unmapped pinned header "+row["upstream"]+" "+key)
    pathNode=call.args[0]
    if isinstance(pathNode,ast.Call):pathNode=pathNode.args[0]
    path=ast.literal_eval(pathNode)
    if path!=row["path"]:raise ValueError("Index/source path mismatch: "+row["upstream"])
    method=call.func.attr.removeprefix("_").upper()
    if method=="GET_API_LIST":method=next((ast.literal_eval(k.value).upper() for k in call.keywords if k.arg=="method"),"GET")
    if method!=row["method"]:raise ValueError("Index/source verb mismatch: "+row["upstream"])
    options=kw.get("options");neverRetry=False
    if isinstance(options,ast.Dict):
        pairs=list(zip(options.keys,options.values))
        if len(pairs)!=2 or pairs[0][0] is not None or ast.literal_eval(pairs[1][0])!="max_retries" or ast.literal_eval(pairs[1][1])!=0:
            raise ValueError("Unmapped request options: "+row["upstream"])
        options=pairs[0][1];neverRetry=True
    query=next((k.value for k in options.keywords if k.arg=="query"),None) if isinstance(options,ast.Call) else None
    def fields(expression):
        if expression is None:return [],None
        annotation=None
        if isinstance(expression,ast.Call):
            sourceExpr=expression.args[0]
            if len(expression.args)>1:
                classExpr=expression.args[1]
                if isinstance(classExpr,ast.IfExp):classExpr=classExpr.orelse
                annotation=Last(classExpr)
        else:sourceExpr=expression
        if extra and row["upstream"]=="client.beta.agents.sessions.create" and ast.unparse(sourceExpr)=="_runtime_context.body":
            # Direct session create (no output_type or tool handlers): pinned
            # prepare_session_create returns these body values unchanged.
            prep=[c for c in ast.walk(node) if isinstance(c,ast.Call) and Last(c.func)=="prepare_session_create"]
            if len(prep)!=1 or len(prep[0].args)<2:raise ValueError("Unmapped direct session body")
            sourceExpr=prep[0].args[1]
        if not isinstance(sourceExpr,ast.Dict):raise ValueError("Unresolved request projection: "+row["upstream"])
        return [ast.literal_eval(k) for k in sourceExpr.keys],annotation
    bodyKeys,bodyType=fields(kw.get("body"));queryKeys,queryType=fields(query)
    pathArgs=re.findall(r"\{(\w+)\}",path)
    fixedPath,_,fixedQuery=path.partition("?")
    fixed=parse_qsl(fixedQuery)
    group,operation=row["upstream"].removeprefix("client.").rsplit(".",1)
    label=Pascal(group)+Pascal(operation)
    requestName="Gen"+label+"Request"
    paramsFile=row["parameterFiles"][0] if row["parameterFiles"] else None
    definitions={};requestVariants=[];variantSamples=[]
    for clsName in dict.fromkeys(c for c in (bodyType,queryType) if c):
        if not paramsFile:raise ValueError("Missing source params file: "+row["upstream"])
        result=graph.Resolve(paramsFile,clsName)
        if result and not isinstance(result[1],ast.ClassDef):
            arms=UnionArms(result[1]); preferred=next((x for x in arms if Last(x).endswith("NonStreaming")),None)
            if preferred is not None:result=graph.Resolve(result[0],Last(preferred))
        if result and not isinstance(result[1],ast.ClassDef) and row["upstream"] in ("client.admin.organization.external_keys.create","client.beta.agents.automations.create","client.beta.agents.environments.files.create"):
            # Pinned four different required-field sets. Preserve the specific
            # typed literal and required keys in each variant, rather than
            # pretending all keys are jointly required/optional.
            for arm in UnionArms(result[1]):
                variant=graph.Resolve(result[0],Last(arm))
                if not variant or not isinstance(variant[1],ast.ClassDef):raise ValueError("Missing external-key variant")
                record=graph.Record(*variant,graph.depth)
                record["strictInput"]=True
                variantName=Pascal(variant[1].name.removeprefix("V1OrganizationExternalKeysPostRequest")) if not extra else Pascal(record["sample"]["type"])
                requestVariants.append((variantName,f"Box<{record['name']}>"))
                variantSamples.append(record["sample"])
                for key,value in graph.Fields(*variant).items():definitions.setdefault(key,value)
            if len(requestVariants)!=(2 if extra else 4):raise ValueError("Unexpected pinned request variants")
            graph.unions[requestName]=requestVariants
        elif not result or not isinstance(result[1],ast.ClassDef):
            raise ValueError("Missing params shape: "+str((paramsFile,clsName)))
        else:definitions.update(graph.Fields(*result))
    beta=next((arg for arg in node.args.kwonlyargs+node.args.args if arg.arg=="betas"),None)
    fields=[]
    for key in bodyKeys+queryKeys:
        if key not in definitions:raise ValueError("Unmapped parameter location: "+key+" "+row["upstream"])
        fields.append(graph.Field(paramsFile,definitions[key],requestName,graph.depth))
    betaKey=None
    if beta:
        declared=definitions.get("betas",dict(name="betas",wire="openai-beta",annotation=beta.annotation or ast.parse("List[str]",mode="eval").body,required=False,typed=True))
        # The actual beta header is joined as strings, not sent in request JSON.
        declared=dict(declared,wire="openai-beta",annotation=ast.parse("List[Literal[\"responses_multi_agent=v1\"]]",mode="eval").body,required=False)
        fields.append(graph.Field(paramsFile or source,declared,requestName,1))
        betaKey="openai-beta"
    if pinnedIdempotency:
        fields.append(graph.Field(source,dict(name="idempotency_key",wire="idempotency_key",annotation=ast.Name(id="str"),required=False,typed=True),requestName,1))
    byName={f["name"]:f for f in fields}
    bodyKeys=[byName[k]["wire"] for k in bodyKeys];queryKeys=[byName[k]["wire"] for k in queryKeys]
    if extra and not row["returnLinks"] and ast.unparse(node.returns)!="None":
        # The API index misses the ChatKit thread-items' local named Data
        # alias; resolve the actual source return annotation rather than
        # treating that resource as an empty result.
        responseType,responseSample,responseExact=graph.Return(source,ast.unparse(node.returns))
    else:
        responseType,responseSample,responseExact=graph.Return(row["returnLinks"][0]["file"],row["returnLinks"][0]["name"]) if row["returnLinks"] else ("()",None,True)
    sample=variantSamples[0] if requestVariants else {f["wire"]:f["sample"] for f in fields if f["wire"]!="stream"}
    if "stream" in byName:
        # The indexed regular method must stay in JSON mode; explicit native
        # stream variants are emitted separately with stream=true.
        sample["stream"]=False
    pathValues={k:"fixture-"+k+"/+" for k in pathArgs}
    expectedPath=fixedPath
    for k,v in pathValues.items():expectedPath=expectedPath.replace("{"+k+"}",quote(v,safe="-._~"))
    def flatten(key,value):
        if value is None:return []
        if isinstance(value,list):return sum([flatten(key,v) for v in value],[])
        if isinstance(value,dict):return sum([flatten(f"{key}[{k}]",v) for k,v in value.items()],[])
        return [(key,str(value).lower() if isinstance(value,bool) else str(value))]
    expectedQuery=list(fixed)+sum([flatten(k,sample[k]) for k in queryKeys if k in sample],[])
    expectedBody={k:sample[k] for k in bodyKeys if k in sample} if bodyKeys else None
    security=next((k.value for k in options.keywords if k.arg=="security"),None) if isinstance(options,ast.Call) else None
    admin=row["upstream"].startswith("client.admin.")
    if admin and (security is None or ast.literal_eval(security)!={"admin_api_key_auth":True}):
        raise ValueError("Unverified admin authentication: "+row["upstream"])
    special={}
    notice=RuntimeDeprecation(node,row["upstream"])
    if notice is not None:special["runtimeDeprecation"]=notice
    if extra:
        if security is None or ast.literal_eval(security)!={"bearer_auth":True}:raise ValueError("Unverified bearer authorization "+row["upstream"])
        if fixedBeta:special["fixedBeta"]=fixedBeta
        if fixedAccept:special["fixedAccept"]=fixedAccept
        if pinnedIdempotency:special["pinnedIdempotency"]=True
    if admin:special["adminAuth"]=True
    if neverRetry:special["neverRetry"]=True
    if requestVariants:special.update(requestVariants=requestVariants,variantSamples=variantSamples,variantTests=["Pinned"+label+name+"Variant" for name,_ in requestVariants[1:]])
    return dict(**special,upstream=row["upstream"],source=source,method=method,group=group,operation=operation,paramsFile=paramsFile,requestName=requestName,
                fields=fields,path=fixedPath,pathArgs=pathArgs,fixed=fixed,bodyKeys=bodyKeys,queryKeys=queryKeys,betaKey=betaKey,
                responseType=responseType,responseSample=responseSample,responseExact=responseExact,sample=sample,pathValues=pathValues,
                expectedPath="/v1"+expectedPath,expectedQuery=expectedQuery,expectedBody=expectedBody,expectedBeta=fixedBeta or ",".join(sample.get("openai-beta",[])) or None,
                stream="stream" in bodyKeys+queryKeys and "stream" in kw,test="Pinned"+label+"Route")

def RustFields(fields):
    lines=[]
    for f in fields:
        if f["attrs"]:lines.append("    #[serde("+", ".join(f["attrs"])+")]")
        lines.append(f'    pub {f["field"]}: {f["type"]},')
    return lines

def Render(graph,ops,admin=False,extra=False):
    lines=["// Deterministic source-derived bindings; see docs/IndexedRouteContracts.json.","use crate::{Client, Error, IndexedRequest, IndexedPage, RequiredNullable, SseStream};","use crate::Models::Optional;","use crate::IndexedRequestModule::{PrepareIndexed, IndexedRoute};","use reqwest::Method;","use serde::{Serialize,Deserialize};","use serde_json::Value;","use std::collections::BTreeMap;",""]
    for name,values in sorted(graph.enums.items()):
        lines += ["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]",f"pub enum {name} {{"]+[line for var,value in values for line in [f"    #[serde(rename = {RustString(value)})]",f"    {var},"]]+["}",""]
    for name,values in sorted(graph.unions.items()):
        lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]","#[serde(untagged)]",f"pub enum {name} {{"]+[f"    {variant}({typ})," for variant,typ in values]+["}",""]
    for rec in sorted(graph.records.values(),key=lambda r:r["name"]):
        lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]"]
        if rec.get("strictInput"):lines+=["#[serde(deny_unknown_fields)]"]
        lines+=[f"pub struct {rec['name']} {{"]+RustFields(rec["fields"])
        if rec["flatten"]:lines+=["    #[serde(flatten)]","    pub additional: BTreeMap<String,Value>,"]
        lines+=["}",""]
    for op in ops:
        if op.get("requestVariants"):continue
        lines+=["#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]",f"pub struct {op['requestName']} {{"]+RustFields(op["fields"])+["}",""]
    groups=set(op["group"] for op in ops)
    for group in list(groups):
        parts=group.split(".")
        groups.update(".".join(parts[:i]) for i in range(1,len(parts)))
    if extra:lines+=["use crate::IndexedResources::GenBetaResource;"]
    for group in sorted(groups):
        if extra and group=="beta":continue
        struct="Gen"+Pascal(group)+"Resource"
        visibility="pub(crate) " if group in ("beta","beta.responses.input_items","conversations.items") or extra else ""
        lines += [f"pub struct {struct}<'a> {{ {visibility}client: &'a Client }}"]
    lines += ["impl Client {"]
    for group in sorted(g for g in groups if "." not in g and not (extra and g=="beta")):
        lines += [f"    pub fn {Pascal(group)}(&self)->Gen{Pascal(group)}Resource<'_> {{ Gen{Pascal(group)}Resource {{client:self}} }}"]
    lines+=["}",""]
    for group in sorted(groups):
        resource="Gen"+Pascal(group)+"Resource"
        lines+=[f"impl<'a> {resource}<'a> {{"]
        for child in sorted(g for g in groups if g.rsplit(".",1)[0]==group and g!=group):
            name=Pascal(child.rsplit(".",1)[1])
            lines+=[f"    pub fn {name}(&self)->Gen{Pascal(child)}Resource<'a> {{ Gen{Pascal(child)}Resource {{client:self.client}} }}"]
        for op in [o for o in ops if o["group"]==group]:
            name=Pascal(op["operation"]);request=op["requestName"];result=op["responseType"]
            pathArgs=", ".join(f"{Camel(x)}:&str" for x in op["pathArgs"])
            sig=(", "+pathArgs if pathArgs else "")+(", params:&"+request if op["fields"] else "")
            callargs=", ".join(Camel(x) for x in op["pathArgs"])+(", " if op["pathArgs"] and op["fields"] else "")+("params" if op["fields"] else "")
            args=", ".join(f"({RustString(x)},{Camel(x)})" for x in op["pathArgs"])
            fixed=", ".join(f"({RustString(k)},{RustString(v)})" for k,v in op["fixed"])
            body=", ".join(RustString(k) for k in op["bodyKeys"]);query=", ".join(RustString(k) for k in op["queryKeys"])
            beta="Some("+RustString(op["betaKey"])+")" if op["betaKey"] else "None"
            params='serde_json::to_value(params)?' if op["fields"] else 'serde_json::json!({})'
            prepare=f'IndexedRoute {{method:Method::{op["method"]},path:{RustString(op["path"])},pathArgs:&[{args}],fixedQuery:&[{fixed}],bodyKeys:&[{body}],queryKeys:&[{query}],betaKey:{beta}}}'
            lines+= [f"    pub fn Prepare{name}(&self{sig})->Result<IndexedRequest<{result}>,Error> {{"]
            if op.get("runtimeDeprecation") is not None:lines += [f"        self.client.PrepareDeprecated({RustString(op['upstream'])}, || {{"]
            lines += [f"        let {'mut ' if op.get('pinnedIdempotency') else ''}values={params};"]
            if op.get("pinnedIdempotency"):
                lines+=['        let idempotency=values.as_object_mut().ok_or_else(||Error::InvalidRequest("Expected parameters".into()))?.remove("idempotency_key").map(serde_json::from_value::<Option<String>>).transpose()?.flatten();']
            if op["stream"]:
                lines += ['        if values.get("stream").and_then(Value::as_bool)==Some(true){return Err(Error::InvalidRequest("Use the streaming operation".into()));}']
            adminAuth=".map(IndexedRequest::AdminAuthenticated)" if admin else ""
            if op.get("neverRetry"):adminAuth+=".map(IndexedRequest::NeverRetry)"
            if op.get("fixedBeta"):adminAuth+=f".map(|plan|plan.FixedBeta({RustString(op['fixedBeta'])}))"
            if op.get("fixedAccept"):adminAuth+=f".map(|plan|plan.FixedAccept({RustString(op['fixedAccept'])}))"
            if op.get("pinnedIdempotency"):
                if op["stream"]:raise ValueError("Streaming idempotency requires explicit adapter")
                adminAuth+=".and_then(|plan|plan.PinnedIdempotency(idempotency))"
            lines += [f"        PrepareIndexed({prepare},values){adminAuth}"]
            if op.get("runtimeDeprecation") is not None:lines += ["        })"]
            lines += ["    }",f"    pub async fn {name}(&self{sig})->Result<{result},Error> {{",
                      f"        self.Prepare{name}({callargs})?.Send(self.client).await","    }"]
            if op["stream"]:
                lines += [f"    pub async fn {name}Stream(&self{sig})->Result<SseStream,Error> {{"]
                if op.get("runtimeDeprecation") is not None:lines += [f"        self.client.ReportDeprecation({RustString(op['upstream'])});"]
                lines += [f"        let mut values={params};",
                           '        values.as_object_mut().ok_or_else(||Error::InvalidRequest("Expected params object".into()))?.insert("stream".into(),Value::Bool(true));',
                           f"        PrepareIndexed::<{result}>({prepare},values){adminAuth}?.OpenEvents(self.client).await","    }"]
        lines+=["}",""]
    source="\n".join(lines)
    if admin or extra:
        source=source.replace("docs/IndexedRouteContracts.json","docs/ExtraRouteContracts.json" if extra else "docs/AdminRouteContracts.json")
        # Admin records can carry newly issued credentials or key metadata;
        # Debug intentionally never renders sensitive wire fields.
        names=re.findall(r"(?m)^#\[derive\(Clone,Debug,PartialEq,Serialize,Deserialize\)\]\n(?:#\[serde\([^\n]+\)\]\n)?pub (?:struct|enum) (\w+)",source)
        source=source.replace("#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]","#[derive(Clone,PartialEq,Serialize,Deserialize)]")
        source+="\n"+"\n".join(f"""impl std::fmt::Debug for {name} {{ fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result {{ out.write_str("{name} {{ .. }}") }} }}""" for name in names)
        source=source.replace("IndexedPage, RequiredNullable, SseStream","IndexedPage, IndexedNextPage, IndexedList, RequiredNullable"+(", SseStream" if extra else ""))
        # Only imports actually used outside the header.
        for ident in ("IndexedPage","IndexedNextPage","IndexedList","RequiredNullable","SseStream","Optional","BTreeMap"):
            if len(re.findall(r"\b"+ident+r"\b",source))==1:
                source=source.replace(", "+ident,"").replace("use crate::Models::"+ident+";\n","").replace("use std::collections::"+ident+";\n","")
    return source

def RenderTests(ops,admin=False,extra=False):
    lines=["// Generated native loopback route/request/response tests.","#[path=\"IndexedSupport/mod.rs\"] mod IndexedSupport;","use IndexedSupport::*;","use openai::IndexedResources::*;","use serde_json::Value;",""]
    if admin or extra:
        lines=[line.replace("openai::IndexedResources", "openai::ExtraResources" if extra else "openai::AdminResources").replace('#[path="IndexedSupport/mod.rs"]','#[allow(dead_code)] #[path="IndexedSupport/mod.rs"]') for line in lines]
        if admin:lines+=['#[path="IndexedSupport/AdminChecks.rs"] mod AdminChecks;']
        if extra:lines+=['#[path="IndexedSupport/ExtraChecks.rs"] mod ExtraChecks;']
    else:lines+=['#[path="IndexedSupport/Streams.rs"] mod Streams;']
    for op in ops:
        name=Pascal(op["operation"]);resource="client."+".".join(Pascal(g)+"()" for g in op["group"].split("."))
        result=op["responseType"]
        pathargs=", ".join(RustString(v) for v in op["pathValues"].values())
        params=(", &params" if pathargs else "&params") if op["fields"] else ""
        arg=pathargs+params
        response=Raw(op["responseSample"])
        isEmpty=op["responseType"]=="()"
        def wire(body,beta):
            tail=f",({RustString(op.get('fixedAccept','application/json'))},serde_json::from_str::<Option<String>>({Raw(op['sample'].get('idempotency_key'))})?)" if extra else ""
            check="CheckAdvancedWire" if extra else "CheckWire"
            return f"    {check}(mock.Finish()?,{RustString(op['method'])},{RustString(op['expectedPath'])},serde_json::from_str({Raw(op['expectedQuery'])})?,serde_json::from_str({Raw(body)})?,{beta}{tail})?;"
        lines += [f'#[tokio::test]',f'async fn {op["test"]}()->TestResult {{']
        notice=op.get("runtimeDeprecation")
        clientSetup="let client=mock.Client()?;"
        if notice is not None:
            lines += [f"    let notice = *openai::Deprecation::OperationDeprecation({RustString(op['upstream'])}).expect(\"exact notice\");",
                f"    assert_eq!(notice.message,{RustString(notice)});",
                "    let observed=std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));",
                "    let fixtureClient = |mock:&Mock| -> Result<openai::Client,openai::Error> { let captured=observed.clone(); mock.ClientWith(openai::Config::New(\"fixture\")?.WithDeprecationObserver(move |event| captured.lock().expect(\"observer lock\").push(event))) };" ]
            clientSetup="let client=fixtureClient(&mock)?;"
        if op["fields"]:lines += [f"    let params:{op['requestName']}=serde_json::from_str({Raw(op['sample'])})?;"]
        lines += [f"    let response=if {str(isEmpty).lower()} {{\"\"}}else{{{response}}};",
                  "    let mock=Mock::New(response)?;"+clientSetup,
                  f"    {'' if isEmpty else 'let actual='}{resource}.{name}({arg}).await?;",
                  f"    CheckDecoded(serde_json::to_value({'()' if isEmpty else 'actual'})?,serde_json::from_str::<Value>({response})?)?;",
                  wire(op["expectedBody"],f'serde_json::from_str::<Option<String>>({Raw(op["expectedBeta"])})?'),
                  "    let mock=Mock::New(response)?;"+clientSetup,
                  f"    let prepared={resource}.Prepare{name}({arg})?;",
                  *(["    assert_eq!(prepared.OperationNotice(),Some(notice));"] if notice is not None else []),
                  "    let raw=prepared.SendRaw(&client).await?;assert_eq!(raw.Body(),response.as_bytes());",
                  wire(op["expectedBody"],f'serde_json::from_str::<Option<String>>({Raw(op["expectedBeta"])})?'),
                  "    let mock=Mock::New(response)?;"+clientSetup,
                  "    let mut body=prepared.OpenRaw(&client).await?;let mut bytes=vec![];while let Some(part)=body.Next().await?{bytes.extend(part);}",
                  "    assert_eq!(bytes,response.as_bytes());assert!(body.IsClosed());",
                  wire(op["expectedBody"],f'serde_json::from_str::<Option<String>>({Raw(op["expectedBeta"])})?'),
                  ]
        if notice is not None:
            lines += ["    assert_eq!(observed.lock().expect(\"observer lock\").as_slice(), &[notice;3]);"]
            for i in range(len(op["pathValues"])):
                bad=[RustString(v) if j!=i else '\"\"' for j,v in enumerate(op["pathValues"].values())]
                badArgs=", ".join(bad)+params
                lines += [f"    assert!({resource}.Prepare{name}({badArgs}).is_err());"]
            lines += [f"    assert_eq!(observed.lock().expect(\"observer lock\").as_slice(), &[notice;{3+len(op['pathValues'])}]);"]
        lines += ["    Ok(())","}",""]
        for sample,test in zip(op.get("variantSamples",[])[1:],op.get("variantTests",[])):
            lines += [f'#[tokio::test]',f'async fn {test}()->TestResult {{',f"    let params:{op['requestName']}=serde_json::from_str({Raw(sample)})?;",
                      f"    let mock=Mock::New({response})?; let client=mock.Client()?;",
                      f"    let actual={resource}.{name}({arg}).await?;",f"    CheckDecoded(serde_json::to_value(actual)?,serde_json::from_str::<Value>({response})?)?;",
                      wire(sample,f'serde_json::from_str::<Option<String>>({Raw(op["expectedBeta"])})?' if extra else "None"),
                      "    Ok(())","}",""]
    source="\n".join(lines)
    if admin:source=source.replace("mock.Client()?", 'mock.ClientWith(openai::Config::AdminOnly("fixture")?)?')
    return source

def CleanField(field):
    return {k:v for k,v in field.items() if k!="annotation"}

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--depth",type=int,default=1);p.add_argument("--cohort",choices=("initial","admin","extra"),default="initial");p.add_argument("--check",action="store_true");p.add_argument("--output",type=Path);a=p.parse_args()
    if audit.Sha(a.upstream_archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Wrong pinned archive SHA")
    source=json.loads((a.repo/"docs/ApiInventory.json").read_text(encoding="utf-8"))
    with tarfile.open(a.upstream_archive) as tar:
        admin=a.cohort=="admin";extra=a.cohort=="extra"
        cohort=("client.admin.",) if admin else ExtraCohort if extra else Cohort
        graph=Graph(tar,a.depth)
        ops=[ExtractOperation(graph,r,extra) for r in source["routes"] if r["upstream"].startswith(cohort) and (not extra or (not r["upstream"].startswith("client.beta.responses.") and r["upstream"] not in ExtraExcluded))]
    if len(ops)!=(167 if admin else 140 if extra else 31):raise ValueError(f"Unexpected indexed cohort {len(ops)}")
    typeInventory=json.loads((a.repo/"docs/TypeInventory.json").read_text(encoding="utf-8"))
    with tarfile.open(a.upstream_archive) as tar:
        graph.tar=tar
        public=[]
        for reference in typeInventory["types"]:
            namespace,name=reference["upstream"].rsplit(".",1)
            file=graph.ModuleFile(namespace)
            if not file:continue
            resolved=graph.Resolve(file,name)
            if resolved and isinstance(resolved[1],ast.ClassDef):
                record=graph.records.get((resolved[0],resolved[1].name))
                if record:
                    public.append(dict(upstream=reference["upstream"],canonical=resolved[0]+":"+resolved[1].name,rustType=record["name"],status="declared-structure" if record["exact"] else "partial-structure",limitations="Bounded source annotation representation; not complete default/coercion or every nested/behavior assertion."))
    manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,depth=a.depth,operations=[dict(**{k:v for k,v in op.items() if k!="fields"},fields=[CleanField(f) for f in op["fields"]]) for op in ops],
                  records=[dict(rustType=r["name"],canonical=r["file"]+":"+r["canonical"],fieldShapes=[CleanField(f) for f in r["fields"]],allMappedAnnotations=r["exact"]) for r in sorted(graph.records.values(),key=lambda x:x["name"])],
                  publicTypeMappings=public,
                  canonicalRecords=sorted(graph.sourceMap.items()),recordCount=len(graph.records),enumCount=len(graph.enums),unionCount=len(graph.unions),dynamicFallbacks=graph.fallback,
                  caveat="Source-derived request/response shapes bounded by depth. Dynamic values and ambiguous unions explicitly identified. Native loopback tests use synthetic wire values, not full pinned upstream behavioral assertions.")
    def FormatRust(source):
        completed=subprocess.run(["rustfmt","--edition","2024","--emit","stdout","--config","skip_children=true"],input=source.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True,cwd=a.repo)
        return completed.stdout.decode().replace("\r\n","\n")
    if extra:manifest["excludedSpecialTransport"]=ExtraExcluded
    prefix="Admin" if admin else "Extra" if extra else "Indexed"
    files={f"src/{prefix}Resources.rs":FormatRust(Render(graph,ops,admin,extra)),f"tests/{prefix}RouteTests.rs":FormatRust(RenderTests(ops,admin,extra)),f"docs/{prefix}RouteContracts.json":audit.Json(manifest)}
    for rel,text in files.items():
        path=(a.output or a.repo)/rel
        if a.check:
            if path.read_bytes()!=text.encode():raise ValueError("Generated source drift: "+rel)
        else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
    print(f"Generated {len(ops)} concrete named typed route bindings, {len(graph.records)} bounded records, {len(graph.enums)} finite string enums, {len(graph.unions)} untagged unions, {len(graph.fallback)} explicit dynamic field paths")

if __name__=="__main__":
    Main()
