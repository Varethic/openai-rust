#!/usr/bin/env python3
"""Reconcile exact pinned Agent session SSE-only operation source cases with native fixture identities."""
from __future__ import annotations
import argparse,ast,hashlib,re,tarfile
from pathlib import Path
import AuditParity as audit
from GeneratePinnedPathCases import Chain,CallsFor
from GeneratePinnedOrdinaryCases import Assertions


def Inventory(archive:Path):
 if audit.Sha(archive.read_bytes())!=audit.ArchiveSha:raise ValueError('Archive pin mismatch')
 path='tests/api_resources/beta/agents/sessions/test_events.py';target='client.beta.agents.sessions.events.stream'
 with tarfile.open(archive) as tar:
  source=tar.extractfile(audit.Prefix+path).read();tree=ast.parse(source.decode());rows=[]
  for cls in tree.body:
   if not isinstance(cls,ast.ClassDef):continue
   for node in cls.body:
    if not isinstance(node,(ast.FunctionDef,ast.AsyncFunctionDef)):continue
    calls=[c for c in ast.walk(node) if isinstance(c,ast.Call) and Chain(c.func)==target]
    if not calls:continue
    if len(calls)!=1 or calls[0].args:raise ValueError('Agent SSE source call shape drift')
    values={kw.arg:ast.literal_eval(kw.value) for kw in calls[0].keywords}
    if not set(values)<={'session_id','include_obfuscation'}:raise ValueError('Unmapped source parameter')
    if not values['session_id']:
     assertions=CallsFor(node)
     if not assertions or len(assertions)!=1 or assertions[0][0]!='session_id':raise ValueError('Source path assertion drift')
     fixture='PinnedAgentSessionEventStreamEmptySessionPreflight'
    else:
     if values['session_id']!='session_id' or values.get('include_obfuscation') not in (None,True):raise ValueError('Source literals changed')
     _,unknown=Assertions(node)
     if any(x not in ('isinstance(stream, _Stream)','isinstance(stream, _AsyncStream)') for x in unknown):raise ValueError('Unknown source assertions')
     fixture='PinnedAgentSessionEventStreamActualLiteralQueryAndClose'
    rows.append(dict(upstream=path+'::'+cls.name+'::'+node.name,params=values,fixture=fixture,statusCandidate='verified-alternate'))
  if len(rows)!=10:raise ValueError('Source SSE definition set drift')
  return dict(pin=audit.Pin,archiveSha256=audit.ArchiveSha,sourceSha256=hashlib.sha256(source).hexdigest(),rows=rows,caveat='Candidate only until native actual stream fixture passes; callback/runtime identity not claimed.')

def Main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--repo',type=Path,default=Path(__file__).resolve().parents[1]);p.add_argument('--upstream-archive',type=Path,required=True);p.add_argument('--check',action='store_true');a=p.parse_args();manifest=Inventory(a.upstream_archive);text=audit.Json(manifest);out=a.repo/'docs/PinnedAgentSessionSseCases.json';test=(a.repo/'tests/PinnedAgentSessionSseTests.rs').read_text(encoding='utf8')
 for row in manifest['rows']:
  if not re.search(r'\bfn\s+'+re.escape(row['fixture'])+r'\s*\(',test):raise ValueError('Native fixture missing')
 if a.check:
  if out.read_bytes()!=text.encode():raise ValueError('Agent source manifest drift')
 else:out.write_bytes(text.encode())
 print('Exact Agent session SSE source definitions',len(manifest['rows']))
if __name__=='__main__':Main()
