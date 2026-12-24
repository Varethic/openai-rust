#!/usr/bin/env python3
"""Source-derived strict ordinary plans for existing hand-written REST routes."""
from __future__ import annotations
import argparse,json,re,subprocess,sys,tarfile
from pathlib import Path
import AuditParity as audit
import GenerateIndexedResources as g

# Eleven previously identified special transports plus the deprecated plain
# text file-content alias; a typed JSON plan would be wrong for those routes.
EXCLUDE={
 'client.audio.speech.create':'Binary/SSE speech',
 'client.audio.transcriptions.create':'Multipart and polymorphic text/JSON/SSE',
 'client.audio.translations.create':'Multipart/text/JSON',
 'client.audio.voice_consents.create':'Multipart',
 'client.audio.voices.create':'Multipart',
 'client.embeddings.create':'Compatibility default base64 projection and response normalizer',
 'client.files.content':'Binary',
 'client.files.create':'Multipart',
 'client.files.retrieve_content':'Deprecated plain text response, not JSON',
 'client.images.create_variation':'Multipart',
 'client.images.edit':'Conditional multipart/JSON/SSE',
 'client.uploads.parts.create':'Multipart',
}

def Generate(repo,archive):
 if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError('Archive pin mismatch')
 def j(p):return json.loads((repo/'docs'/p).read_text(encoding='utf8'))
 other=set()
 for group in ('Indexed','Admin','Extra','Special'):
  other|={op['upstream'] for op in j(group+'RouteContracts.json')['operations']}
 candidates=[op for op in j('ApiInventory.json')['routes'] if op['upstream'] not in other]
 if len(other)!=354 or len(candidates)!=75 or not set(EXCLUDE)<={op['upstream'] for op in candidates}:raise ValueError('Pinned manual route partition drift')
 with tarfile.open(archive) as tar:
  graph=g.Graph(tar,2)
  ops=[g.ExtractOperation(graph,op,extra=True) for op in candidates if op['upstream'] not in EXCLUDE]
  if len(ops)!=63:raise ValueError('Ordinary plan coverage drift')
  source=g.Render(graph,ops,extra=True)
  source=source.replace('docs/ExtraRouteContracts.json','docs/StrictStableRouteContracts.json').replace('use crate::IndexedResources::GenBetaResource;\n','')
  # Render uses Client for canonical generated resource accessors. Keep all
  # these existing manual names behind a dedicated explicit alternate facade.
  header='impl Client {'
  if source.count(header)!=1:raise ValueError('Unexpected root render')
  source=source.replace(header,"pub struct StrictStable<'a>{client:&'a Client}\nimpl Client{pub fn StrictStable(&self)->StrictStable<'_>{StrictStable{client:self}}}\nimpl StrictStable<'_> {",1)
  groups={op['group'].split('.')[0] for op in ops}
  if 'beta' in groups:raise ValueError('Unexpected beta partition')
  source=source.replace(' {client:self} }',' {client:self.client} }')
  if ' {client:self} }' in source:raise ValueError('Wrong strict accessor receiver')
  tests=g.RenderTests(ops,extra=True).replace('openai::ExtraResources','openai::StrictStableResources')
  tests=tests.replace('#[path="IndexedSupport/ExtraChecks.rs"] mod ExtraChecks;\n','')
  for group in groups:
   tests=tests.replace('client.'+g.Pascal(group)+'()', 'client.StrictStable().'+g.Pascal(group)+'()')
  def rustfmt(s):return subprocess.run(['rustfmt','--edition','2024','--emit','stdout','--config','skip_children=true'],cwd=repo,input=s.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace('\r\n','\n')
  manifest=dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,depth=graph.depth,operations=[dict(**{k:v for k,v in op.items() if k!='fields'},fields=[g.CleanField(f) for f in op['fields']]) for op in ops],excluded=[dict(upstream=x,reason=EXCLUDE[x]) for x in sorted(EXCLUDE)],records=[dict(rustType=r['name'],canonical=r['file']+':'+r['canonical'],fieldShapes=[g.CleanField(f) for f in r['fields']],allMappedAnnotations=r['exact']) for r in sorted(graph.records.values(),key=lambda x:x['name'])],recordCount=len(graph.records),enumCount=len(graph.enums),unionCount=len(graph.unions),dynamicFallbacks=graph.fallback,caveat='Alternate existing ordinary route plans, not extra indexed operation coverage; bounded source-derived shapes and synthetic response samples, not full semantic/runtime parity.')
  return {'src/StrictStableResources.rs':rustfmt(source),'tests/StrictStableRouteTests.rs':rustfmt(tests),'docs/StrictStableRouteContracts.json':audit.Json(manifest)},manifest

def Main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--repo',type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument('--upstream-archive',type=Path,required=True);p.add_argument('--output',type=Path);p.add_argument('--check',action='store_true');a=p.parse_args()
 files,m=Generate(a.repo,a.upstream_archive);out=a.output or a.repo
 for rel,text in files.items():
  path=out/rel
  if a.check:
   if path.read_bytes()!=text.encode():raise ValueError('Source drift '+rel)
  else:
   path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(text.encode())
 print('Stable alternate route contracts:',len(m['operations']),'excluded transport',len(m['excluded']),'records',m['recordCount'],'dynamic paths',len(m['dynamicFallbacks']))
if __name__=='__main__':Main()
