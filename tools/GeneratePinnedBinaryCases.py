#!/usr/bin/env python3
"""Replay pinned binary/legacy text resource source-literal tests through native SDK methods."""
from __future__ import annotations
import argparse,ast,hashlib,json,re,subprocess,tarfile
from pathlib import Path
from urllib.parse import quote
import AuditParity as audit
import GenerateIndexedResources as g
import GeneratePinnedPathCases as paths
import GeneratePinnedOrdinaryCases as ordinary

# Actual public resource facade and method signatures. Path argument order is
# source-template order; video has the explicit optional variant argument.
ADAPTERS={
'client.beta.agents.sessions.artifacts.content':('client.Beta().Agents().Sessions().Artifacts()','Content','PrepareContent','OpenContent'),
'client.containers.files.content.retrieve':('client.Containers().Files().Content()','Retrieve','PrepareRetrieve','OpenRetrieve'),
'client.live.sessions.download_recording':('client.Live().Sessions()','DownloadRecording','PrepareDownloadRecording','OpenDownloadRecording'),
'client.skills.content.retrieve':('client.Skills().Content()','Retrieve','PrepareRetrieve','OpenRetrieve'),
'client.skills.versions.content.retrieve':('client.Skills().Versions().Content()','Retrieve','PrepareRetrieve','OpenRetrieve'),
'client.videos.download_content':('client.Videos()','DownloadContent','PrepareDownloadContent','OpenDownloadContent'),
'client.files.content':('client.Files()','Content',None,'OpenContent'),
'client.files.retrieve_content':('client.Files()','RetrieveContent',None,'OpenRetrieveContent'),
}
LEGACY='client.files.retrieve_content'

def Generate(repo,archive):
 if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError('Pin mismatch')
 load=lambda f:json.loads((repo/'docs'/f).read_text(encoding='utf8'))
 inv={r['upstream']:r for r in load('ApiInventory.json')['routes']};special={r['upstream']:r for r in load('SpecialRouteContracts.json')['operations'] if r['transport']=='binary'}
 if set(special)!=set(ADAPTERS)-{'client.files.content',LEGACY}:raise ValueError('Special binary partition drift')
 contracts={name:dict(upstream=name,source=inv[name]['source'],path=inv[name]['path'],pathArgs=re.findall(r'\{(\w+)\}',inv[name]['path']),accept=special[name]['accept'] if name in special else 'application/json' if name==LEGACY else 'application/binary',beta=special[name]['beta'] if name in special else None) for name in ADAPTERS}
 tests=load('BehaviorInventory.json')['tests'];cases={};rows=[];unrendered=[]
 with tarfile.open(archive) as tar:
  graph=g.Graph(tar,1);trees={};signatures={}
  for row in tests:
   key=row['upstream'];parts=key.split('::')
   if row['scope']!='generated-resource' or len(parts)!=3:continue
   f,clsName,name=parts
   if f not in trees:trees[f]=ast.parse(tar.extractfile(audit.Prefix+f).read().decode())
   node=next(n for c in trees[f].body if isinstance(c,ast.ClassDef) and c.name==clsName for n in c.body if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)) and n.name==name)
   calls=[c for c in ast.walk(node) if isinstance(c,ast.Call) and paths.Chain(c.func) in contracts]
   if not calls:continue
   try:
    warning=any(isinstance(c,ast.Call) and ast.unparse(c.func)=='pytest.warns' for c in ast.walk(node))
    if name.startswith('test_path_params_'):
     body=node.body
     if warning:
      if len(body)!=1 or not isinstance(body[0],(ast.With,ast.AsyncWith)) or len(body[0].items)!=1 or ast.unparse(body[0].items[0].context_expr)!='pytest.warns(DeprecationWarning)':raise ValueError('Unexpected warning context')
      node.body=body[0].body
     validations=paths.CallsFor(node)
     node.body=body
     if not validations:raise ValueError('Unsupported binary path assertion')
     sourceCalls=[(r[2],r[3],r[0],r[1]) for r in validations]
    else:
     if len(calls)!=1:raise ValueError('Expected one binary resource call')
     sourceCalls=[(paths.Chain(calls[0].func),calls[0],None,None)]
    identities=[];observed,unknown=ordinary.Assertions(node)
    known=[]
    for expr in unknown:
     if re.fullmatch(r'isinstance\(\w+, _legacy_response\.HttpxBinaryResponseContent\)',expr):observed.append('native binary ownership');continue
     if re.fullmatch(r"\w+\.json\(\) == \{'foo': 'bar'\}",expr):observed.append('binary JSON decode');continue
     known.append(expr)
    for opName,call,field,diagnostic in sourceCalls:
     if opName not in contracts:raise ValueError('Unsupported binary method')
     op=contracts[opName]
     if opName not in signatures:signatures[opName]=paths.Signature(graph,op)
     values={}
     for k,v in zip(signatures[opName],call.args):values[k]=ast.literal_eval(v)
     for kw in call.keywords:
      if kw.arg is None or kw.arg in values:raise ValueError('Expanded/duplicate args')
      values[kw.arg]=ast.literal_eval(kw.value)
     pathValues={k:values.pop(k) for k in op['pathArgs']};variant=values.pop('variant',None) if opName=='client.videos.download_content' else None
     if values or not all(isinstance(v,str) for v in pathValues.values()):raise ValueError('Unsupported binary options')
     if field is not None:
      if pathValues.get(field)!='':raise ValueError('Path case mismatch')
      record=dict(route=opName,pathValues=pathValues,variant=variant,diagnostic=diagnostic,field=field)
     else:
      if not all(pathValues.values()):raise ValueError('Empty positive path')
      if opName!=LEGACY:
       payloads=[ast.literal_eval(k.value) for c in ast.walk(node) if isinstance(c,ast.Call) and g.Last(c.func)=='Response' for k in c.keywords if k.arg=='json']
       if payloads!=[{'foo':'bar'}]:raise ValueError('Unsupported binary response fixture')
      path=op['path']
      for k,v in pathValues.items():path=path.replace('{'+k+'}',quote(v,safe='-._~'))
      record=dict(route=opName,pathValues=pathValues,variant=variant,expectedPath='/v1'+path,query=[('variant',variant)] if variant is not None else [],accept=op['accept'],beta=op['beta'],fixture='fixture legacy content' if opName==LEGACY else {'foo':'bar'})
     ident=hashlib.sha256(audit.Json(record).encode()).hexdigest()[:16];cases[ident]=record;identities.append(ident)
    rows.append(dict(upstream=key,cases=identities,warning=warning,observed=sorted(set(observed)),unmapped=known,boolCompleteCandidate=not warning and not known))
   except (ValueError,TypeError,KeyError,StopIteration,SyntaxError) as ex:unrendered.append(dict(upstream=key,reason=str(ex)))
 lines=['#![allow(deprecated)]','#[allow(dead_code)]#[path="IndexedSupport/mod.rs"]mod IndexedSupport;','use IndexedSupport::*;','use openai::{Client,Config,Error,RawResponse,BinaryStream};','use openai::SpecialResources::VideoDownloadVariant;','use serde_json::{Value,json};']
 for ident,r in sorted(cases.items()):
  resource,direct,prepare,opened=ADAPTERS[r['route']];legacy=r['route']==LEGACY;op=contracts[r['route']]
  arg=', '.join(g.RustString(r['pathValues'][k]) for k in op['pathArgs'])
  if r['route']=='client.videos.download_content':arg+=', '+('None' if r['variant'] is None else 'Some(VideoDownloadVariant::'+g.Pascal(r['variant'])+')')
  test='PinnedBinary'+ident.upper();r['test']=test
  lines += [f'#[tokio::test]async fn {test}()->TestResult {{']
  if 'diagnostic' in r:
   lines+=['let client=Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;']
   want=g.RustString(r['diagnostic'])
   if prepare:lines+=[f'assert!(matches!({resource}.{prepare}({arg}),Err(Error::InvalidRequest(message)) if message=={want}));']
   lines+=[f'assert!(matches!({resource}.{direct}({arg}).await,Err(Error::InvalidRequest(message)) if message=={want}));',f'assert!(matches!({resource}.{opened}({arg}).await,Err(Error::InvalidRequest(message)) if message=={want}));','Ok(())','}'];continue
  fixture=g.RustString(r['fixture']) if legacy else g.Raw(r['fixture']);lines+=[f'let fixture={fixture};']
  wire=f'CheckPinnedWire(mock.Finish()?,"GET",{g.RustString(r["expectedPath"])},serde_json::from_str({g.Raw(r["query"])})?,Value::Null,serde_json::from_str({g.Raw(r["beta"])})?,({g.RustString(r["accept"])},None))?;'
  make='let mock=Mock::New(fixture)?;let client=mock.Client()?;'
  lines+=[make]
  if legacy:lines+=[f'assert_eq!({resource}.{direct}({arg}).await?,fixture);']
  else:lines+=[f'let raw:RawResponse={resource}.{direct}({arg}).await?;', 'assert_eq!(raw.Body(),fixture.as_bytes());assert_eq!(raw.Parse::<Value>()?,json!({"foo":"bar"}));']
  lines += [wire,make]
  if legacy:expr=f'{resource}.RetrieveContentRaw({arg}).await?'
  elif prepare:expr=f'{resource}.{prepare}({arg})?.SendRaw(&client).await?'
  else:expr=f'{resource}.{direct}({arg}).await?'
  lines += [f'let raw:RawResponse={expr};','assert_eq!(raw.Body(),fixture.as_bytes());',wire,make,f'let mut stream:BinaryStream={resource}.{opened}({arg}).await?;','assert!(!stream.IsClosed());let mut bytes=vec![];while let Some(chunk)=stream.Next().await?{bytes.extend(chunk)}assert_eq!(bytes,fixture.as_bytes());assert!(stream.IsClosed());',wire,'Ok(())','}']
 for row in rows:row['tests']=[cases[x]['test'] for x in row['cases']]
 fmt=subprocess.run(['rustfmt','--edition','2024','--emit','stdout','--config','skip_children=true'],cwd=repo,input='\n'.join(lines).encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace('\r\n','\n')
 m=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,eligible=rows,cases=[dict(case=k,**r) for k,r in sorted(cases.items())],unrendered=unrendered,caveat='Native fixtures must execute before credit. Legacy Python deprecation warnings/charset behavior remain partial. Actual binary response bytes, JSON decode, typed/raw/open ownership and field-specific path guards use public native resource entrypoints.')
 return {'tests/PinnedBinaryCases.rs':fmt,'docs/PinnedBinaryCases.json':audit.Json(m)},m

from InstrumentDeprecationFixtures import Apply

def Main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--repo',type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument('--upstream-archive',type=Path,required=True);p.add_argument('--check',action='store_true');p.add_argument('--output',type=Path);p.add_argument('--notice-selection',type=Path);a=p.parse_args();files,m=Generate(a.repo,a.upstream_archive);files=Apply(files,a.repo,a.notice_selection);out=a.output or a.repo
 for rel,text in files.items():
  path=out/rel
  if a.check:
   if path.read_bytes()!=text.encode():raise ValueError('Binary fixture drift '+rel)
  else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
 print('Pinned binary source definitions',len(m['eligible']),'native cases',len(m['cases']),'whole candidates',sum(r['boolCompleteCandidate'] for r in m['eligible']),'unrendered',len(m['unrendered']))
if __name__=='__main__':Main()
