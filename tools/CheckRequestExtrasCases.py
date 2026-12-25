#!/usr/bin/env python3
"""Verify exact pinned client error/extra-option source definition bindings."""
import argparse,ast,hashlib,json,pathlib,re,tarfile
SHA=lambda b:hashlib.sha256(b).hexdigest()
Pin="3e432ed070623e8b2ea7e131d06b297ca0d36b73"
ArchiveSHA="8835c08e1bc2499fbe74a81007f5397e16e669eecaf14c44a65d225e0cea8949"
Mapping={
 'test_api_error_code_is_string':('PinnedApiErrorCodeNormalizesNumbersButRetainsOriginalResponse','verified-alternate','All 6 exact source code variants and body/status/type/param, direct + native task; original raw bytes remain accessible.'),
 'test_raw_response':('PinnedRawClientResponsesRetainStatusAndJsonAcrossMimeTypes','verified-alternate','Exact status/JSON with native SDK-owned raw response, not Python backend module identity.'),
 'test_raw_response_for_binary':('PinnedRawClientResponsesRetainStatusAndJsonAcrossMimeTypes','verified-alternate','Exact application/binary MIME, JSON, status; native response type differs from Python.'),
 'test_request_extra_json':('PinnedExtraJsonMergesAbsentAndClashingKeys','verified-alternate','All three source merge/absence/clash cases through actual synthetic request; no arbitrary Python body objects.'),
 'test_request_extra_headers':('PinnedExtraHeadersOverrideDefaults','verified-alternate','Both exact custom-header/default override assertions at dispatch; native typed options.'),
 'test_request_extra_query':('PinnedExtraQueryMergesAndOverridesRetainingRepeatedPairs','verified-alternate','All three source extra-query forms and explicit repeated keys; protected beta/version intentionally distinct.'),
 'test_base_url_trailing_slash':('PinnedBaseUrlTrailingSlashKeepsCustomPath','partial','Actual custom-path loopback dispatch, direct/task; source localhost hostname/custom HTTP client runtime variant not reproduced.'),
 'test_base_url_no_trailing_slash':('PinnedBaseUrlTrailingSlashKeepsCustomPath','partial','Actual custom-path loopback dispatch, direct/task; source localhost hostname/custom HTTP client runtime variant not reproduced.'),
}
def Generate(archive,fixture):
    assert SHA(archive.read_bytes())==ArchiveSHA
    with tarfile.open(archive) as f:
        matched=[m for m in f.getmembers() if m.isfile() and m.name.endswith('/tests/test_client.py')]
        assert len(matched)==1
        source=f.extractfile(matched[0]).read()
    rows=[]; text=fixture.read_text(encoding='utf-8')
    for c in ast.parse(source).body:
        if not isinstance(c,ast.ClassDef) or c.name not in ['TestOpenAI','TestAsyncOpenAI']:continue
        for n in c.body:
            if not isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) or n.name not in Mapping:continue
            test,status,limits=Mapping[n.name]; assert len(re.findall(r'\basync fn '+test+r'\(',text))==1
            rows.append(dict(upstream='tests/test_client.py::'+c.name+'::'+n.name,line=n.lineno,nativeFile='tests/RequestExtrasCases.rs',nativeTest=test,statusCandidate=status,limitations=limits))
    assert len(rows)==13 and len({r['upstream'] for r in rows})==13
    return dict(pin=Pin,sourceSHA256=SHA(source),fixtureSHA256=SHA(fixture.read_bytes()),rows=rows,caveat='Source-only candidate until actual native and complete tested release. No live endpoint or Python runtime identity proof.')
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--upstream-archive',type=pathlib.Path,required=True);p.add_argument('--fixture',type=pathlib.Path,required=True);p.add_argument('--output',type=pathlib.Path,required=True);p.add_argument('--check',action='store_true');a=p.parse_args()
    data=(json.dumps(Generate(a.upstream_archive,a.fixture),indent=2,sort_keys=True)+'\n').encode()
    if a.check:assert a.output.read_bytes()==data
    else:a.output.write_bytes(data)
    print('13 exact source definitions, 9 candidate alternate and 4 partial; native not run.')
