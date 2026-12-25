#!/usr/bin/env python3
"""Extract only source literal parameter cases from pinned public Retry-After tests."""
import argparse, ast, hashlib, json, pathlib, tarfile
p=argparse.ArgumentParser(description=__doc__);p.add_argument("--repo",type=pathlib.Path,default=pathlib.Path(__file__).resolve().parents[1]);p.add_argument("--upstream-archive",type=pathlib.Path,required=True);p.add_argument("--check",action="store_true");a=p.parse_args()
root=a.repo
archive=a.upstream_archive
sha="8835c08e1bc2499fbe74a81007f5397e16e669eecaf14c44a65d225e0cea8949"
assert hashlib.sha256(archive.read_bytes()).hexdigest()==sha
def literal(node):
    if isinstance(node,ast.BinOp) and isinstance(node.op,ast.Mult):
        left,right=literal(node.left),literal(node.right)
        value=left*right
        assert (not isinstance(value,str)) or len(value)<=4096
        return value
    if isinstance(node,(ast.List,ast.Tuple)):return [literal(x) for x in node.elts]
    if isinstance(node,ast.Dict):return {literal(k):literal(v) for k,v in zip(node.keys,node.values)}
    return ast.literal_eval(node)
def cases(tree,name,params):
    functions=[n for n in ast.walk(tree) if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) and n.name==name]
    found=[]
    for fn in functions:
        for call in fn.decorator_list:
            if isinstance(call,ast.Call) and ast.unparse(call.func)=="pytest.mark.parametrize" and isinstance(call.args[0],ast.Constant) and call.args[0].value==params:
                found.append(literal(call.args[1]))
    assert found and all(v==found[0] for v in found)
    return found[0]
with tarfile.open(archive) as f:
    def tree(path):
        name=next(n for n in f.getnames() if n.endswith("/"+path))
        return ast.parse(f.extractfile(name).read())
    overflow=cases(tree("tests/test_retry_after_overflow.py"),"test_retry_after_numeric_overflow","status,headers,delay")
    client=tree("tests/test_client.py")
    calc=cases(client,"test_parse_retry_after_header","remaining_retries,retry_after,timeout")
    admit=cases(client,"test_retry_after_max_delay","headers,should_retry")
assert len(overflow)==48 and len(calc)==23 and len(admit)==6
data={"pin":"3e432ed070623e8b2ea7e131d06b297ca0d36b73","archiveSha256":sha,"cases":overflow,"calculation":calc,"admission":admit,
      "overflowNowSeconds":1767225600,"clientNowSeconds":1696004797,
      "source":["tests/test_retry_after_overflow.py::test_retry_after_numeric_overflow","tests/test_client.py::TestOpenAI::test_parse_retry_after_header","tests/test_client.py::TestAsyncOpenAI::test_parse_retry_after_header","tests/test_client.py::TestOpenAI::test_retry_after_max_delay"],
      "limits":"One raw form-feed header rejected by native HTTP parser before transport; no credit for that raw wire value. No upstream test execution. Values match source input only; native tests must pass."}
path=root/"tests/fixtures/RetryPolicyCases.json"
rendered=(json.dumps(data,indent=2,ensure_ascii=True,sort_keys=True)+"\n").encode()
if a.check:
    if path.read_bytes()!=rendered:raise ValueError("Pinned retry fixture drift")
else:
    path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(rendered)
print("48 overflow,23 timeout,6 admission",hashlib.sha256(path.read_bytes()).hexdigest())
