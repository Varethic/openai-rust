#!/usr/bin/env python3
"""Inventory the pinned public API without importing or executing the Python SDK."""
from __future__ import annotations
import argparse
import ast
import collections
import hashlib
import html
import json
from pathlib import Path
import re
import posixpath
import tarfile

Pin = "3e432ed070623e8b2ea7e131d06b297ca0d36b73"
ArchiveSha = "8835c08e1bc2499fbe74a81007f5397e16e669eecaf14c44a65d225e0cea8949"
Prefix = "openai-python-" + Pin + "/"
MethodPattern = re.compile(r'- <code(?: title="([^"]*)")?>(client\.[\w.]*\.)<a href="([^"]+)">([^<]+)</a>')
Statuses = ("verified-equivalent", "verified-alternate", "partial", "missing", "unverified", "not-applicable")
InventoryFiles = ("ApiInventory.json", "TypeInventory.json", "BehaviorInventory.json")

def Sha(data):
    return hashlib.sha256(data).hexdigest()

def Json(data):
    return json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n"

def ReadArchive(archive):
    if Sha(archive.read_bytes()) != ArchiveSha:
        raise ValueError("Unexpected upstream archive SHA-256")
    with tarfile.open(archive, "r:gz") as tar:
        names = set(tar.getnames())
        def read(path):
            member = tar.getmember(Prefix + path)
            if not member.isfile():
                raise ValueError("Expected pinned source file: " + path)
            return tar.extractfile(member).read().decode("utf-8")
        main = read("api.md")
        paths = ["api.md"] + re.findall(r"^# \[[^\]]+\]\(([^)]+api\.md)\)", main, re.M)
        routes, helpers, refs, tests = [], [], {}, []
        for path in paths:
            text = read(path)
            for lineNumber, line in enumerate(text.splitlines(), 1):
                match = MethodPattern.match(line)
                if not match:
                    continue
                title, parent, resource, name = match.groups()
                def Resolve(href):
                    cleaned = href.removeprefix("./")
                    return posixpath.normpath(cleaned if cleaned.startswith("src/") else posixpath.join(posixpath.dirname(path),cleaned))
                links = re.findall(r'<a href="([^"]+)">([^<]+)</a>', line)
                parameters = [Resolve(href) for href, label in links if label == "params"]
                returns = [dict(file=Resolve(href), name=html.unescape(label)) for href,label in links[1:] if label != "params"]
                row = dict(upstream=parent + name, index=path, line=lineNumber, source=Resolve(resource), parameterFiles=parameters, returnLinks=returns)
                if Prefix + row["source"] not in names:
                    raise ValueError("Missing route source " + row["source"])
                if title:
                    verb, route = title.split(" ", 1)
                    row.update(method=verb.upper(), path=html.unescape(route))
                    routes.append(row)
                else:
                    helpers.append(row)
            for match in re.finditer(r"```python\n(.*?)```", text, re.S):
                try:
                    tree = ast.parse(match.group(1))
                except SyntaxError:
                    continue
                for node in ast.walk(tree):
                    if isinstance(node, ast.ImportFrom) and node.module and node.module.startswith("openai.types"):
                        for alias in node.names:
                            key = node.module + "." + alias.name
                            refs.setdefault(key, set()).add(path)
        def visit(nodes, file, parents):
            for node in nodes:
                if isinstance(node, ast.ClassDef):
                    visit(node.body, file, parents + [node.name])
                elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name.startswith("test_"):
                    parametrized = any("parametrize" in ast.unparse(d) for d in node.decorator_list)
                    tests.append(dict(upstream=file + "::" + "::".join(parents + [node.name]), file=file, line=node.lineno,
                                      mode="async" if isinstance(node, ast.AsyncFunctionDef) else "sync", parametrized=parametrized))
        for name in sorted(names):
            if name.startswith(Prefix + "tests/") and name.endswith(".py"):
                file = name.removeprefix(Prefix)
                tree = ast.parse(read(file), filename=file)
                importsExamples = any(isinstance(n, ast.ImportFrom) and not n.level and (n.module or "").startswith("examples") or
                                      isinstance(n, ast.Import) and any(a.name.startswith("examples.") or a.name=="examples" for a in n.names)
                                      for n in ast.walk(tree))
                before = len(tests)
                visit(tree.body, file, [])
                scope = "python-repository-workflow" if file == "tests/test_uv_workflows.py" else "example-app" if file == "tests/test_example_programs.py" or importsExamples else "generated-resource" if file.startswith("tests/api_resources/") else "sdk-library" if file.startswith("tests/lib/") else "sdk-crosscutting"
                for row in tests[before:]:
                    row["scope"] = scope
        refs = [dict(upstream=k, indexes=sorted(v)) for k,v in sorted(refs.items())]
        routes.sort(key=lambda row: row["upstream"])
        helpers.sort(key=lambda row: row["upstream"])
        tests.sort(key=lambda row: row["upstream"])
        for records in (routes, helpers, refs, tests):
            if len({r["upstream"] for r in records}) != len(records):
                raise ValueError("Duplicate upstream inventory ID")
        routePairs = len({(r["method"],r["path"]) for r in routes})
        counts=(len(routes),routePairs,len(helpers),len(refs),len(tests))
        if counts != (429,427,30,1252,6422):
            raise ValueError(f"Pinned inventory drift: {counts}")
        return {"pin": Pin, "archiveSha256": ArchiveSha, "namedRoutes": len(routes), "distinctVerbPaths":routePairs,
                "routes":routes,"helpers":helpers}, {"pin":Pin,"archiveSha256":ArchiveSha,"types":refs}, {"pin":Pin,"archiveSha256":ArchiveSha,"tests":tests}

def Pascal(value):
    return "".join(part[:1].upper()+part[1:] for part in value.split("_"))

# Each baseline row names a concrete compiled resource method and its actual
# loopback route test. This does NOT credit an upstream test declaration.
Groups = {
  "models": ("Models.rs","ModelsResource","ResourceTests.rs","ModelsListRetrieveAndDelete"),
  "responses":("Responses.rs","ResponsesResource","ResourceTests.rs","ResponsesDeleteCancelCompactAndCount"),
  "responses.input_items":("Responses.rs","ResponsesResource","ResourceTests.rs","ResponsesInputItemsCursor"),
  "responses.input_tokens":("Responses.rs","ResponsesResource","ResourceTests.rs","ResponsesDeleteCancelCompactAndCount"),
  "chat.completions":("Chat.rs","ChatCompletionsResource","ResourceTests.rs","ChatUpdateListDeleteAndMessages"),
  "chat.completions.messages":("Chat.rs","ChatCompletionsResource","ResourceTests.rs","ChatUpdateListDeleteAndMessages"),
  "embeddings":("Embeddings.rs","EmbeddingsResource","DataMediaTests.rs","EmbeddingsDefaultAndExplicitEncoding"),
  "moderations":("Moderations.rs","ModerationsResource","DataMediaTests.rs","ModerationsTextAndMultimodal"),
  "files":("Files.rs","FilesResource","DataMediaTests.rs","FilesMultipartRetrieveListDelete"),
  "uploads":("Uploads.rs","UploadsResource","DataMediaTests.rs","UploadsCreatePartsCompleteCancel"),
  "uploads.parts":("Uploads.rs","UploadPartsResource","DataMediaTests.rs","UploadsCreatePartsCompleteCancel"),
  "batches":("Batches.rs","BatchesResource","DataMediaTests.rs","BatchesCreateRetrieveListCancel"),
  "images":("Images.rs","ImagesResource","MediaTests.rs","ImagesEditReferencesOrAttachmentsAndVariation"),
  "audio.transcriptions":("Audio.rs","TranscriptionsResource","MediaTests.rs","AudioTranscriptionFormatsAndNestedMultipart"),
  "audio.translations":("Audio.rs","TranslationsResource","MediaTests.rs","AudioTranslationsJsonTextVerbose"),
  "audio.speech":("Audio.rs","SpeechResource","MediaTests.rs","AudioSpeechBinaryAndSseModeUsesExplicitFormat"),
  "audio.voices":("Audio.rs","VoicesResource","MediaTests.rs","VoicesMultipartSamplePromptDelete"),
  "audio.voice_consents":("Audio.rs","VoiceConsentsResource","MediaTests.rs","VoiceConsentCreateRetrieveUpdateListDelete"),
  "vector_stores":("VectorStores.rs","VectorStoresResource","JobTests.rs","VectorStoresSixRoutes"),
  "vector_stores.files":("VectorStores.rs","VectorFilesResource","JobTests.rs","VectorStoreFilesSixRoutes"),
  "vector_stores.file_batches":("VectorStores.rs","VectorFileBatchesResource","JobTests.rs","VectorStoreFileBatchesFourRoutes"),
  "fine_tuning.jobs":("FineTuning.rs","FineTuningJobsResource","JobTests.rs","FineTuningJobsAndCheckpointsEightRoutes"),
  "fine_tuning.jobs.checkpoints":("FineTuning.rs","FineTuningCheckpointsResource","JobTests.rs","FineTuningJobsAndCheckpointsEightRoutes"),
  "fine_tuning.checkpoints.permissions":("FineTuning.rs","CheckpointPermissionsResource","JobTests.rs","FineTuningCheckpointPermissionsFourBindings"),
  "fine_tuning.alpha.graders":("FineTuning.rs","AlphaGradersResource","JobTests.rs","FineTuningAlphaGradersTwoExplicitRoutes"),
}
Overrides={
    "responses.create":("Create","ResponsesCreateAndRetrieve"),
    "responses.retrieve":("Retrieve","ResponsesCreateAndRetrieve"),
    "responses.input_items.list":("ListInputItems",None),
    "responses.input_tokens.count":("CountInputTokens",None),
    "chat.completions.create":("Create","ChatCreateAndRetrieve"),
    "chat.completions.retrieve":("Retrieve","ChatCreateAndRetrieve"),
    "chat.completions.messages.list":("ListMessages",None),
    "files.content":("Content","FilesBinaryRawStreamAndDeprecatedText"),
    "files.retrieve_content":("RetrieveContent","FilesBinaryRawStreamAndDeprecatedText"),
    "images.generate":("Generate","ImagesGenerateTypedUsageAndExactJson"),
}

def Bootstrap(api):
    rows=[]
    for route in api["routes"]:
        key=route["upstream"].removeprefix("client.")
        group, operation=key.rsplit(".",1)
        if group not in Groups:
            continue
        source,resource,testFile,test=Groups[group]
        method,override=Overrides.get(key,(Pascal(operation),None))
        rows.append(dict(upstream=route["upstream"],rustFile="src/"+source,resource=resource,method=method,
                         testFile="tests/"+testFile,tests=[override or test],status="native-route-fixture",
                         limitations="Selected native request/response fixture, not a complete upstream behavior/type mapping."))
    if len(rows)!=75:
        raise ValueError(f"Baseline named bindings expected 75, got {len(rows)}")
    return dict(pin=Pin,release="0.3.0",routes=rows,helpers=[
        dict(upstream="client.files.wait_for_processing",rustFile="src/Files.rs",resource="FilesResource",method="WaitForProcessing",testFile="tests/DataMediaTests.rs",tests=["FilesProcessingPollTerminalAndBounded"],status="partial",limitations="Bounded typed polling; whole Python helper semantics not audited."),
        dict(upstream="client.uploads.upload_file_chunked",rustFile="src/Uploads.rs",resource="UploadsResource",method="UploadBytesChunked",testFile="tests/DataMediaTests.rs",tests=["ChunkUploadOrderedBinaryParts","ChunkUploadFailureRetainsPartialIdsAndNeverCancels"],status="partial",limitations="Explicit caller-owned bytes, bounded ordered workflow; no Python path/file-object semantics."),
        dict(upstream="client.chat.completions.stream",rustFile="src/Chat.rs",resource="ChatCompletionsResource",method="CreateStream",testFile="tests/ResourceTests.rs",tests=["ChatStreamTypedChunksAndDone"],status="partial",limitations="Raw native SSE; no managed parsed completion stream lifecycle."),
        dict(upstream="client.responses.stream",rustFile="src/Responses.rs",resource="ResponsesResource",method="CreateStream",testFile="tests/ResourceTests.rs",tests=["ResponsesCreateAndResumeStream"],status="partial",limitations="Raw native SSE, no managed parsed response stream lifecycle."),
    ])

def ReadRepoSource(repo, name, directory, allowModelCrates=False):
    rel=Path(name)
    if rel.is_absolute() or ".." in rel.parts or not rel.parts:
        raise ValueError("Outside permitted source directory")
    if rel.parts[0]==directory:
        sourceRoot=repo/directory
    elif (allowModelCrates and directory=="src" and len(rel.parts)==4
          and rel.parts[0]=="crates" and rel.parts[2]=="src"
          and re.fullmatch("[A-Za-z][A-Za-z0-9]*",rel.parts[1])
          and re.fullmatch(r"[A-Za-z][A-Za-z0-9]*Types\.rs",rel.name)):
        sourceRoot=repo/"crates"/rel.parts[1]/"src"
    else:
        raise ValueError("Outside permitted source directory")
    path=(repo/rel).resolve()
    root=sourceRoot.resolve()
    if not root.is_relative_to(repo.resolve()) or not path.is_relative_to(root) or path.suffix!=".rs":
        raise ValueError("Outside permitted Rust source directory")
    return path.read_text(encoding="utf-8")

def CheckBinding(repo,row):
    source=ReadRepoSource(repo,row["rustFile"],"src")
    # Ensure method belongs to the named resource impl; crosswalk is an
    # existence guard, not a substitute for the associated executed fixture.
    modules=re.finditer(r"(?ms)^impl(?:<[^\n]+>)?\s+"+re.escape(row["resource"])+r"(?:<[^\n]+>)?\s*\{(.*?)(?=^\}|\Z)", source)
    if not any(re.search(r"\bpub\s+(?:async\s+)?fn\s+"+re.escape(row["method"])+r"\s*(?:<|\()",module[1]) for module in modules):
        raise ValueError("Missing Rust method: "+row["upstream"])
    test=ReadRepoSource(repo,row["testFile"],"tests")
    for name in row["tests"]:
        if not re.search(r"\b(?:async\s+)?fn\s+" + re.escape(name) + r"\s*\(",test):
            raise ValueError("Missing Rust test: "+name)

def Audit(repo, api, types, behavior):
    docs=repo/"docs"
    ledger=json.loads((docs/"ApiBindings.json").read_text(encoding="utf-8"))
    if ledger.get("pin")!=Pin:raise ValueError("Route ledger pin mismatch")
    expected={r["upstream"]:r for r in api["routes"]}
    bound=set(); pairs=set()
    for row in ledger["routes"]:
        name=row["upstream"]
        if name not in expected or name in bound or row["status"]!="native-route-fixture":
            raise ValueError("Invalid or duplicate route binding: "+name)
        CheckBinding(repo,row)
        bound.add(name); item=expected[name];pairs.add((item["method"],item["path"]))
    allHelpers={r["upstream"] for r in api["helpers"]};helpers=set()
    for row in ledger["helpers"]:
        if row["upstream"] not in allHelpers or row["upstream"] in helpers:
            raise ValueError("Invalid helper binding")
        CheckBinding(repo,row); helpers.add(row["upstream"])
    typeLedger=json.loads((docs/"TypeBindings.json").read_text(encoding="utf-8"))
    if typeLedger.get("pin")!=Pin:raise ValueError("Type ledger pin mismatch")
    typeRefs={r["upstream"] for r in types["types"]}; typeBound=set(); typeStatus=collections.Counter()
    for row in typeLedger["rows"]:
        if row["upstream"] not in typeRefs or row["upstream"] in typeBound:
            raise ValueError("Invalid or duplicate type binding: "+row["upstream"])
        source=ReadRepoSource(repo,row["rustFile"],"src",allowModelCrates=True)
        if not re.search(r"\bpub\s+(?:struct|enum|type)\s+"+re.escape(row["rustType"])+r"\b",source):
            raise ValueError("Missing Rust type: "+row["rustType"])
        if row["status"] not in ("declared-structure","partial-structure","alternate-structure"):
            raise ValueError("Invalid type structure status")
        typeBound.add(row["upstream"]); typeStatus[row["status"]]+=1
    testLedger=json.loads((docs/"BehaviorEvidence.json").read_text(encoding="utf-8"))
    if testLedger.get("pin")!=Pin:raise ValueError("Behavior ledger pin mismatch")
    testRefs={r["upstream"]:r for r in behavior["tests"]};reviewed={}
    for row in testLedger["rows"]:
        key=row["upstream"]
        if key not in testRefs or key in reviewed or row["status"] not in Statuses:
            raise ValueError("Invalid evidence row: "+key)
        if not row.get("evidence") or not row.get("limitations"):
            raise ValueError("Evidence and limitations are required")
        if row["status"].startswith("verified-") and (not row.get("fixtures") or not row.get("transport")):
            raise ValueError("Complete claim requires specific native fixtures and transport evidence")
        for f in row.get("fixtures",[]):
            rel=Path(f["file"])
            directory="src" if rel.parts and rel.parts[0]=="src" else "tests"
            source=ReadRepoSource(repo,f["file"],directory)
            pattern=r"\bfn\s+"+re.escape(f["test"])+r"\s*\("
            # Core unit fixtures are intentionally colocated in src; only actual test declarations qualify.
            if directory=="src":
                pattern=r"(?m)^\s*#\[test\]\s*"+pattern
            if not re.search(pattern,source):
                raise ValueError("Missing behavior fixture: "+f["test"])
        reviewed[key]=row["status"]
    scope=collections.Counter()
    for key,row in testRefs.items():
        scope[(row["scope"],reviewed.get(key,"not-reviewed"))]+=1
    complete=sum(v.startswith("verified-") for v in reviewed.values())
    allApplicable=len(testRefs)-sum(v=="not-applicable" for v in reviewed.values())
    sdkKeys=[key for key,row in testRefs.items() if row["scope"] not in ("example-app","python-repository-workflow")]
    sdkComplete=sum(reviewed.get(key,"").startswith("verified-") for key in sdkKeys)
    sdkApplicable=len(sdkKeys)-sum(reviewed.get(key)=="not-applicable" for key in sdkKeys)
    return dict(pin=Pin,release=ledger["release"],routeBindings=len(bound),routeNames=len(expected),missingRouteNames=sorted(set(expected)-bound),distinctBoundVerbPaths=len(pairs),
                distinctVerbPaths=api["distinctVerbPaths"],helperMappings=len(helpers),helperInventory=len(allHelpers),
                typeMappings=len(typeBound),typeMappingStatuses=dict(typeStatus),typeInventory=len(typeRefs),reviewedTestDefinitions=len(reviewed),testDefinitions=len(testRefs),
                wholeDefinitionComplete=complete,wholeDefinitionApplicableOrUnknown=allApplicable,
                wholeDefinitionFloor=100*complete/allApplicable if allApplicable else None,
                sdkFacingComplete=sdkComplete,sdkFacingApplicableOrUnknown=sdkApplicable,
                sdkFacingWholeDefinitionFloor=100*sdkComplete/sdkApplicable if sdkApplicable else None,
                scopes={key:{status:scope[(key,status)] for status in (*Statuses,"not-reviewed")} for key in sorted({r["scope"] for r in testRefs.values()})},
                caveat="Declaration and route-binding counts are not semantic SDK parity. Native fixture execution is verified separately; test inventory is not expanded pytest cases; unknowns remain unknown.")

def Main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-archive",type=Path,required=True)
    parser.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1])
    parser.add_argument("--write-inventories",action="store_true")
    parser.add_argument("--bootstrap-bindings",action="store_true")
    args=parser.parse_args()
    data=ReadArchive(args.upstream_archive)
    docs=args.repo/"docs"
    for name,report in zip(InventoryFiles,data):
        path=docs/name;serialized=Json(report).encode()
        if args.write_inventories:
            path.write_bytes(serialized)
        elif path.read_bytes()!=serialized:
            raise ValueError("Committed inventory drift: "+name)
    if args.bootstrap_bindings:
        for name,value in [("ApiBindings.json",Bootstrap(data[0])),("TypeBindings.json",dict(pin=Pin,rows=[])),("BehaviorEvidence.json",dict(pin=Pin,rows=[]))]:
            path=docs/name
            if path.exists():
                raise ValueError("Refusing overwrite existing ledger: "+name)
            path.write_bytes(Json(value).encode())
    print(Json(Audit(args.repo,*data)),end="")

if __name__=="__main__":
    Main()
