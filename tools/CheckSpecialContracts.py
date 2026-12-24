#!/usr/bin/env python3
"""Reproduce the explicitly implemented final special-transport route crosswalk.

Reads the checksum-pinned public source AST only; verifies exact named routes,
HTTP dispatch, auth, headers, request projection and local fixture declarations.
It never runs Python SDK code, sends requests or reads credentials.
"""
from __future__ import annotations
import argparse,ast,hashlib,json,tarfile
from pathlib import Path
import AuditParity as audit
import GenerateIndexedResources as gen

# Each mapping is reviewed against the native resource method and its actual
# focused loopback test; declared transport is not full behavior parity.
Bindings={
 "client.beta.agents.sessions.artifacts.content":("GenBetaAgentsSessionsArtifactsResource","Content","PinnedArtifactContentBinaryAndOwnedStream","application/octet-stream","agents=v1"),
 "client.beta.agents.sessions.events.stream":("GenBetaAgentsSessionsEventsResource","Stream","PinnedSessionEventStreamQueryHeaderAndClose","text/event-stream","agents=v1"),
 "client.containers.files.content.retrieve":("ContainersFileContentResource","Retrieve","PinnedContainerFileContentBinaryAndOpen","application/binary",None),
 "client.containers.files.create":("GenContainersFilesResource","Create","PinnedContainerFileCreateConditionalJsonMultipartAndOpen","application/json",None),
 "client.content_provenance_checks.create":("ContentProvenanceChecksResource","Create","PinnedProvenanceMultipartAndTaggedResponse","application/json",None),
 "client.live.sessions.download_recording":("GenLiveSessionsResource","DownloadRecording","PinnedLiveRecordingBinaryAndOpen","application/binary",None),
 "client.realtime.calls.create":("GenRealtimeCallsResource","Create","PinnedRealtimeSdpRawAndTypedMultipartWithExplicitNull","application/sdp",None),
 "client.skills.content.retrieve":("SkillContentResource","Retrieve","PinnedSkillContentBinaryAndOpen","application/binary",None),
 "client.skills.create":("GenSkillsResource","Create","PinnedSkillCreateSingleRepeatedAndOmitted","application/json",None),
 "client.skills.versions.content.retrieve":("SkillVersionContentResource","Retrieve","PinnedSkillVersionContentBinaryAndOpen","application/binary",None),
 "client.skills.versions.create":("GenSkillsVersionsResource","Create","PinnedSkillVersionConditionalDefaultAndFileArray","application/json",None),
 "client.videos.create":("GenVideosResource","Create","PinnedVideoCreateMultipartFileAndReferenceVariants","application/json",None),
 "client.videos.create_character":("GenVideosResource","CreateCharacter","PinnedVideoCharacterMultipartFileAndResult","application/json",None),
 "client.videos.download_content":("GenVideosResource","DownloadContent","PinnedVideoContentVariantBinaryAndOpen","application/binary",None),
 "client.videos.edit":("GenVideosResource","Edit","PinnedVideoEditMultipartFileAndReference","application/json",None),
 "client.videos.extend":("GenVideosResource","Extend","PinnedVideoExtendMultipartFileAndReference","application/json",None),
}

def SourceOperation(graph,row):
    name=row["upstream"].rsplit(".",1)[1];candidates=[]
    for cls in graph.Read(row["source"]).body:
        if not isinstance(cls,ast.ClassDef) or cls.name.startswith("Async") or "WithRawResponse" in cls.name or "WithStreamingResponse" in cls.name:continue
        for node in cls.body:
            if not isinstance(node,ast.FunctionDef) or node.name!=name:continue
            for call in ast.walk(node):
                if isinstance(call,ast.Call) and isinstance(call.func,ast.Attribute) and isinstance(call.func.value,ast.Name) and call.func.value.id=="self" and call.func.attr in ("_get","_post","_delete","_put","_patch","_get_api_list"):candidates.append((node,call))
    if len(candidates)!=1:raise ValueError("Ambiguous source dispatch: "+row["upstream"])
    return candidates[0]

def Generate(repo,archive):
    if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError("Wrong upstream archive")
    if set(Bindings)!=set(gen.ExtraExcluded):raise ValueError("Special named-route set mismatch")
    universe={r["upstream"]:r for r in json.loads((repo/"docs/ApiInventory.json").read_text(encoding="utf8"))["routes"]}
    rows=[]
    with tarfile.open(archive) as tar:
        graph=gen.Graph(tar,1)
        for name,(resource,method,test,accept,beta) in sorted(Bindings.items()):
            row=universe[name];node,call=SourceOperation(graph,row)
            path=call.args[0];path=path.args[0] if isinstance(path,ast.Call) else path
            verb=call.func.attr.removeprefix("_").upper()
            if verb!=row["method"] or ast.literal_eval(path)!=row["path"]:raise ValueError("Source HTTP route mismatch "+name)
            kw={k.arg:k.value for k in call.keywords}
            opts=kw["options"];options={k.arg:k.value for k in opts.keywords}
            if ast.literal_eval(options["security"])!={"bearer_auth":True}:raise ValueError("Unexpected authorization")
            headers={}
            for assignment in ast.walk(node):
                if isinstance(assignment,ast.Assign) and any(gen.Last(t)=="extra_headers" for t in assignment.targets):
                    if isinstance(assignment.value,ast.Dict):
                        for k,v in zip(assignment.value.keys,assignment.value.values):
                            if k is not None and isinstance(k,ast.Constant) and isinstance(v,ast.Constant):headers[k.value]=v.value
            if headers.get("Accept","application/json")!=accept or headers.get("OpenAI-Beta")!=beta:raise ValueError("Pinned fixed header not reconciled "+name)
            kind=gen.ExtraExcluded[name]
            if kind=="binary" and "HttpxBinaryResponseContent" not in ast.unparse(kw["cast_to"]):raise ValueError("Missing pinned binary return")
            if kind=="SSE-only" and ast.literal_eval(kw["stream"]) is not True:raise ValueError("Expected SSE-only")
            if kind.startswith("multipart") and ("files" not in kw or not headers.get("Content-Type")=="multipart/form-data"):raise ValueError("Expected multipart source")
            if kind=="multipart/SDP":
                if "content" not in kw or not any(isinstance(c,ast.Call) and gen.Last(c.func)=="encode_multipart" for c in ast.walk(node)):raise ValueError("Missing pinned raw SDP alternative")
            limits="Native owned buffered/open or typed multipart fixture with synthetic data; no live provider or Python file-object/runtime claim."
            if name in ("client.videos.create","client.videos.edit","client.videos.extend"):
                limits+=" The source declares object-reference unions but its file extraction rejects dict content; the explicit Rust reference alternative follows the declared wire fields (bracket multipart), not a claim of pinned Python runtime equality. Extension seconds includes 16 and 20 from pinned method documentation, beyond its three-literal alias."
            if name=="client.realtime.calls.create":limits+=" Raw SDP only when session omitted; typed non-file SDP+JSON parts for supplied session, including explicit null as a native equivalent of an extra_body override. Nested session values remain partly dynamic."
            if kind=="SSE-only":limits+=" Returns owned SSE with caller-selected JSON event projection, not managed agent lifecycle."
            binding=dict(upstream=name,rustFile="src/SpecialResources.rs",resource=resource,method=method,testFile="tests/SpecialRouteTests.rs",tests=[test],status="native-route-fixture",limitations=limits)
            audit.CheckBinding(repo,binding)
            rows.append(dict(**binding,pinnedSource=row["source"],sourceRoutineSha256=hashlib.sha256(ast.dump(node,include_attributes=False).encode()).hexdigest(),
                verb=verb,path=row["path"],transport=kind,accept=accept,beta=beta,
                sourceBody=ast.unparse(kw["body"]) if "body" in kw else None,sourceFiles=ast.unparse(kw["files"]) if "files" in kw else None,
                sourceContent=ast.unparse(kw["content"]) if "content" in kw else None,sourceQuery=ast.unparse(options["query"]) if "query" in options else None,
                castTo=ast.unparse(kw["cast_to"])))
    # Actual indexed references only; the remaining event union is not
    # credited simply because a raw event reader exists.
    typeRows=[]
    for ref,file,name,binding,status in [
        ("openai.types.ContentProvenanceCheck","src/openai/types/content_provenance_check.py","ContentProvenanceCheck","ContentProvenanceCheck","declared-structure"),
        ("openai.types.ImageInputReferenceParam","src/openai/types/image_input_reference_param.py","ImageInputReferenceParam","ImageInputReferenceParam","partial-structure"),
        ("openai.types.VideoCreateCharacterResponse","src/openai/types/video_create_character_response.py","VideoCreateCharacterResponse","VideoCreateCharacterResponse","declared-structure"),
        ("openai.types.VideoSeconds","src/openai/types/video_seconds.py","VideoSeconds","VideoSeconds","declared-structure"),
        ("openai.types.VideoSize","src/openai/types/video_size.py","VideoSize","VideoSize","declared-structure"),
        ("openai.types.containers.FileCreateResponse","src/openai/types/containers/file_create_response.py","FileCreateResponse","ContainerFileCreateResponse","declared-structure"),
    ]:
        t=gen.Graph
        with tarfile.open(archive) as tar:
            graph=t(tar,1)
            module,public=ref.rsplit(".",1)
            resolved=graph.Resolve(graph.ModuleFile(module),public)
            if not resolved or resolved[0]!=file:raise ValueError("Canonical source ref mismatch "+ref)
            source=graph.Read(file)
            if not any((isinstance(n,ast.ClassDef) and n.name==name) or (isinstance(n,ast.AnnAssign) and gen.Last(n.target)==name) or (isinstance(n,ast.Assign) and any(gen.Last(x)==name for x in n.targets)) for n in source.body):raise ValueError("Canonical declaration absent "+ref)
        typeRows.append(dict(upstream=ref,canonical=file+":"+name,rustType=binding,rustFile="src/SpecialResources.rs",status=status,limitations="Source-qualified declared or partial structural representation; full nested/behavioral parity not implied. Reference-object input supports explicit Rust alternative, not identical source-runtime file extraction."))
    return dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,operations=rows,publicTypeMappings=typeRows,caveat="Exact pinned named special route/verb/path/header source crosswalk with native fixture identities, not complete semantics.")

def Main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--upstream-archive",type=Path,required=True);p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument("--check",action="store_true");a=p.parse_args()
    expected=audit.Json(Generate(a.repo,a.upstream_archive)).encode()
    path=a.repo/"docs/SpecialRouteContracts.json"
    if a.check:
        if not path.exists() or path.read_bytes()!=expected:raise ValueError("Special contracts drift")
    else:path.write_bytes(expected)
    print("16 exact pinned special route names and source dispatch contracts; 6 qualified public structural mappings")
if __name__=="__main__":Main()
