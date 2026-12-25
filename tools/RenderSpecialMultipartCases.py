#!/usr/bin/env python3
"""Render exact source literal fixture candidates from audited pinned AST inputs."""
from pathlib import Path
import json, base64, hashlib, re, sys

def Generate(doc, notices):

    def Quote(s):
        return json.dumps(s, ensure_ascii=False)

    def Literal(v):
        return 'r#"' + json.dumps(v, ensure_ascii=False, separators=(',', ':')) + '"#'

    def SourceFile(v):
        decoded = base64.b64decode(v['$sourceBytesBase64'], validate=True)
        assert decoded == b'Example data'
        return 'FileData::New("upload",b"Example data".to_vec()).WithMimeType("application/octet-stream")'

    def Scalar(name, value):
        return dict(name=name, body=str(value).lower() if isinstance(value, bool) else str(value))

    def Attachment(name, value):
        SourceFile(value)
        return dict(name=name, filename='upload', mime='application/octet-stream', body='Example data')

    def FormExpression(parts):
        return 'ExpectedWire::Multipart(serde_json::from_str(' + Literal(parts) + ')?)'

    def JsonExpression(v):
        return 'ExpectedWire::Json(serde_json::from_str(' + Literal(v) + ')?)'

    def StringExpression(v):
        return Quote(v) + '.into()'
    CONTAINER = {'id': 'fixture', 'bytes': 12, 'container_id': 'container_id', 'created_at': 1, 'object': 'container.file', 'path': '/fixture', 'source': 'user'}
    SKILL = {'created_at': 1, 'default_version': '1', 'description': 'fixture', 'id': 'skill_123', 'latest_version': '1', 'name': 'fixture', 'object': 'skill'}
    VERSION = {'created_at': 1, 'description': 'fixture', 'id': 'version_fixture', 'name': 'fixture', 'object': 'skill.version', 'skill_id': 'skill_123', 'version': '1'}
    VIDEO = {'created_at': 1, 'id': 'fixture', 'model': 'sora-2', 'object': 'video', 'progress': 1, 'seconds': '4', 'size': '720x1280', 'status': 'queued'}
    CHARACTER = {'created_at': 1, 'id': 'fixture', 'name': 'x'}
    PROVENANCE = {'created_at': 1, 'object': 'content_provenance_check', 'results': [{'type': 'c2pa', 'outcome': 'detected', 'validation_state': 'trusted', 'issuer': 'fixture'}, {'type': 'synthid', 'outcome': 'not_detected'}]}
    lines = ['// Exact public pinned source literal special transport candidate.\n#[allow(dead_code)]\n#[path = "IndexedSupport/mod.rs"]\nmod IndexedSupport;\nuse IndexedSupport::{CheckDecoded, CheckAdvancedWire, Mock, PinnedWireEqual, Recorded, TestResult};\nuse openai::{Client, Config, Error, Files::FileData, Models::Optional, SpecialResources::*};\nuse serde::{Deserialize, Serialize, de::DeserializeOwned};\nuse serde_json::{Value, json};\n\n#[derive(Deserialize)]\nstruct ExpectedPart {name:String,filename:Option<String>,mime:Option<String>,body:String}\nenum ExpectedWire {Json(Value),Multipart(Vec<ExpectedPart>),Sdp(String),SdpSession{ sdp:String,session:Value }}\nfn Head(record:&Recorded,path:&str,accept:&str){\n    assert_eq!(record.method,"POST");assert_eq!(record.target,path);\n    assert_eq!(record.headers.get("accept").map(String::as_str),Some(accept));\n    assert_eq!(record.headers.get("authorization").map(String::as_str),Some("Bearer fixture"));\n    assert_eq!(record.headers.get("x-stainless-lang").map(String::as_str),Some("rust"));\n}\nfn Parts(record:&Recorded)->Result<Vec<(String,String)>, Box<dyn std::error::Error>>{\n    let content=record.headers.get("content-type").ok_or("Missing content type")?;\n    let boundary=content.strip_prefix("multipart/form-data; boundary=").ok_or("Missing multipart boundary")?;\n    let text=std::str::from_utf8(&record.body)?;\n    let marker=format!("--{}",boundary.trim_matches(\'"\'));\n    let mut parts=Vec::new();\n    for part in text.split(&marker){\n        if part.is_empty()||part=="--\\r\\n"||part=="--"{continue}\n        let (headers,body)=part.strip_prefix("\\r\\n").ok_or("Missing part prefix")?.split_once("\\r\\n\\r\\n").ok_or("Missing part separator")?;\n        parts.push((headers.to_owned(),body.strip_suffix("\\r\\n").ok_or("Missing part trailer")?.to_owned()));\n    }\n    Ok(parts)\n}\nfn CheckPart(parts:&[(String,String)],expected:&ExpectedPart){\n    let marker=format!("name=\\"{}\\"",expected.name);\n    assert!(parts.iter().any(|(header,body)|\n        header.contains(&marker) && match &expected.filename {\n            Some(f)=>header.contains(&format!("filename=\\"{f}\\"")),\n            None=>!header.contains("filename=")\n        } && expected.mime.as_ref().is_none_or(|m|header.to_ascii_lowercase().contains(&format!("content-type: {}",m.to_ascii_lowercase()))) && body==&expected.body\n    ),"Expected exact multipart field {}",expected.name);\n}\nfn CheckExpected(record:Recorded,path:&str,wire:&ExpectedWire)->TestResult{\n    match wire{\n        ExpectedWire::Json(expected)=>CheckAdvancedWire(record,"POST",path,vec![],expected.clone(),None,("application/json",None)),\n        ExpectedWire::Multipart(expected)=>{\n            Head(&record,path,"application/json");\n            let actual=Parts(&record)?;\n            assert_eq!(actual.len(),expected.len());\n            for part in expected{CheckPart(&actual,part);}\n            Ok(())\n        }\n        ExpectedWire::Sdp(text)=>{\n            Head(&record,path,"application/sdp");\n            assert_eq!(record.headers.get("content-type").map(String::as_str),Some("application/sdp"));\n            assert_eq!(record.body,text.as_bytes());Ok(())\n        }\n        ExpectedWire::SdpSession{sdp,session}=>{\n            Head(&record,path,"application/sdp");\n            let actual=Parts(&record)?;\n            assert_eq!(actual.len(),2);\n            CheckPart(&actual,&ExpectedPart{name:"sdp".into(),filename:None,mime:Some("application/sdp".into()),body:sdp.clone()});\n            let (headers,body)=actual.iter().find(|(h,_)|h.contains("name=\\"session\\"")).ok_or("Missing session")?;\n            assert!(!headers.contains("filename="));\n            assert!(headers.to_ascii_lowercase().contains("content-type: application/json"));\n            assert!(PinnedWireEqual(&serde_json::from_str::<Value>(body)?,session));Ok(())\n        }\n    }\n}\nasync fn RawOpen<T:DeserializeOwned+Serialize>(plan:&UploadRequest<T>,response:&str,path:&str,wire:&ExpectedWire,config:Option<&Config>)->TestResult{\n    let expected:Value=serde_json::from_str(response)?;\n    let mock=Mock::New(response)?;let client=match config { Some(config)=>mock.ClientWith(config.clone())?,None=>mock.Client()? };\n    let raw=plan.SendRaw(&client).await?;\n    assert_eq!(raw.Body(),response.as_bytes());\n    CheckDecoded(serde_json::to_value(raw.Parse::<T>()?)?,expected.clone())?;\n    CheckExpected(mock.Finish()?,path,wire)?;\n    let mock=Mock::New(response)?;let client=match config { Some(config)=>mock.ClientWith(config.clone())?,None=>mock.Client()? };\n    let mut opened=plan.OpenRaw(&client).await?;\n    assert!(!opened.IsClosed());\n    let mut bytes=Vec::new();while let Some(chunk)=opened.Next().await?{bytes.extend(chunk)}\n    assert_eq!(bytes,response.as_bytes());assert!(opened.IsClosed());\n    CheckDecoded(serde_json::to_value(serde_json::from_slice::<T>(&bytes)?)?,expected)?;\n    CheckExpected(mock.Finish()?,path,wire)\n}\nasync fn SdpModes(request:RealtimeCallCreateRequest,wire:ExpectedWire)->TestResult{\n    let answer=r#"{"foo":"bar"}"#;\n    let mock=Mock::New(answer)?;\n    let client=mock.Client()?;let resource=client.Realtime().Calls();\n    let direct=resource.Create(&request).await?;assert_eq!(direct.Body(),answer.as_bytes());assert_eq!(direct.Parse::<Value>()?,json!({"foo":"bar"}));\n    let plan=resource.PrepareCreate(&request)?;\n    CheckExpected(mock.Finish()?,"/v1/realtime/calls",&wire)?;\n    let mock=Mock::New(answer)?;let client=mock.Client()?;\n    let raw=plan.SendRaw(&client).await?;assert_eq!(raw.Body(),answer.as_bytes());assert_eq!(raw.Parse::<Value>()?,json!({"foo":"bar"}));\n    CheckExpected(mock.Finish()?,"/v1/realtime/calls",&wire)?;\n    let mock=Mock::New(answer)?;let client=mock.Client()?;\n    let mut opened=plan.OpenRaw(&client).await?;assert!(!opened.IsClosed());\n    let mut bytes=Vec::new();while let Some(chunk)=opened.Next().await?{bytes.extend(chunk)}\n    assert_eq!(bytes,answer.as_bytes());assert_eq!(serde_json::from_slice::<Value>(&bytes)?,json!({"foo":"bar"}));assert!(opened.IsClosed());\n    CheckExpected(mock.Finish()?,"/v1/realtime/calls",&wire)\n}\n']
    selected = []
    mapping = {}
    for c in doc['cases']:
        route = c['route']
        p = c['params']
        cid = c['case']
        if not route.startswith(('client.containers.files.', 'client.content_provenance_checks.', 'client.skills.', 'client.videos.', 'client.realtime.calls.')):
            continue
        test = 'PinnedSpecialLiteral' + cid.upper()
        if c['variant'] == 'path':
            if route == 'client.containers.files.create':
                resource = 'Containers().Files()'
                arg = '""'
                request = 'ContainerFileCreateRequest::default()'
                field = 'container_id'
            elif route == 'client.skills.versions.create':
                resource = 'Skills().Versions()'
                arg = '""'
                request = 'SkillVersionCreateRequest::default()'
                field = 'skill_id'
            else:
                raise ValueError(route)
            lines += ['#[tokio::test]', f'async fn {test}()->TestResult{{', '    let client=Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;', f'    let request={request};', f'    let resource=client.{resource};', f"""    let diagnostic={Quote('Expected a non-empty value for `' + field + "` but received ''")};""", f'    assert!(matches!(resource.PrepareCreate({arg},&request),Err(Error::InvalidRequest(message)) if message==diagnostic));', f'    assert!(matches!(resource.Create({arg},&request).await,Err(Error::InvalidRequest(message)) if message==diagnostic));', '    Ok(())', '}']
            selected.append(c)
            mapping[cid] = test
            continue
        if route == 'client.realtime.calls.create':
            session = p.get('session')
            if session is None:
                param = f"RealtimeCallCreateRequest{{sdp:{StringExpression(p['sdp'])},session:Optional::Missing}}"
                wire = f"ExpectedWire::Sdp({StringExpression(p['sdp'])})"
            else:
                param = f"RealtimeCallCreateRequest{{sdp:{StringExpression(p['sdp'])},session:Optional::Value(serde_json::from_str({Literal(session)})?)}}"
                wire = f"ExpectedWire::SdpSession{{sdp:{StringExpression(p['sdp'])},session:serde_json::from_str({Literal(session)})?}}"
            lines += ['#[tokio::test]', f'async fn {test}()->TestResult{{', f'    SdpModes({param},{wire}).await', '}']
            selected.append(c)
            mapping[cid] = test
            continue
        resource = ''
        method = 'Create'
        args = '&request'
        response = None
        wire = None
        path = None
        if route == 'client.containers.files.create':
            resource = 'Containers().Files()'
            path = '/v1/containers/' + p['container_id'] + '/files'
            args = Quote(p['container_id']) + ',&request'
            response = CONTAINER
            file = 'Some(' + SourceFile(p['file']) + ')' if 'file' in p else 'None'
            fid = 'Some(' + StringExpression(p['file_id']) + ')' if 'file_id' in p else 'None'
            request = f'ContainerFileCreateRequest{{file:{file},fileId:{fid}}}'
            fields = {k: v for k, v in p.items() if k == 'file_id'}
            wire = FormExpression([*[Scalar(k, v) for k, v in fields.items()], Attachment('file', p['file'])]) if 'file' in p else JsonExpression(fields)
        elif route == 'client.content_provenance_checks.create':
            resource = 'ContentProvenanceChecks()'
            path = '/v1/content_provenance_checks'
            response = PROVENANCE
            request = SourceFile(p['file'])
            wire = FormExpression([Attachment('file', p['file'])])
        elif route.startswith('client.skills.'):
            version = route == 'client.skills.versions.create'
            resource = 'Skills().Versions()' if version else 'Skills()'
            path = '/v1/skills/' + p['skill_id'] + '/versions' if version else '/v1/skills'
            if version:
                args = Quote(p['skill_id']) + ',&request'
            response = VERSION if version else SKILL
            files = p.get('files')
            fileExpr = 'Some(SkillFiles::Many(vec![' + ','.join((SourceFile(v) for v in files)) + ']))' if files else 'None'
            request = f"SkillVersionCreateRequest{{default:{('Some(true)' if p.get('default') else 'None')},files:{fileExpr}}}" if version else f'SkillCreateRequest{{files:{fileExpr}}}'
            fields = {k: v for k, v in p.items() if k == 'default'}
            wire = FormExpression([*[Scalar(k, v) for k, v in fields.items()], *[Attachment('files[]', v) for v in files]]) if files else JsonExpression(fields)
        elif route == 'client.videos.create':
            resource = 'Videos()'
            path = '/v1/videos'
            response = VIDEO
            ref = 'Some(VideoInputReference::File(' + SourceFile(p['input_reference']) + '))' if 'input_reference' in p else 'None'
            model = 'Some(' + StringExpression(p['model']) + ')' if 'model' in p else 'None'
            request = f"VideoCreateRequest{{prompt:{StringExpression(p['prompt'])},inputReference:{ref},model:{model},seconds:{('Some(VideoSeconds::Four)' if 'seconds' in p else 'None')},size:{('Some(VideoSize::Portrait)' if 'size' in p else 'None')}}}"
            wire = FormExpression([Scalar(k, v) for k, v in p.items() if k != 'input_reference'] + ([Attachment('input_reference', p['input_reference'])] if 'input_reference' in p else []))
        elif route == 'client.videos.create_character':
            resource = 'Videos()'
            method = 'CreateCharacter'
            path = '/v1/videos/characters'
            response = CHARACTER
            request = f"VideoCreateCharacterRequest{{name:{StringExpression(p['name'])},video:{SourceFile(p['video'])}}}"
            wire = FormExpression([Scalar('name', p['name']), Attachment('video', p['video'])])
        elif route in ('client.videos.edit', 'client.videos.extend'):
            extend = route.endswith('extend')
            resource = 'Videos()'
            method = 'Extend' if extend else 'Edit'
            path = '/v1/videos/extensions' if extend else '/v1/videos/edits'
            response = VIDEO
            kind = 'VideoExtendRequest' if extend else 'VideoEditRequest'
            request = f"{kind}{{prompt:{StringExpression(p['prompt'])}," + ('seconds:VideoExtensionSeconds::Four,' if extend else '') + f"video:VideoSource::File({SourceFile(p['video'])})}}"
            wire = FormExpression([Scalar(k, v) for k, v in p.items() if k != 'video'] + [Attachment('video', p['video'])])
        else:
            raise ValueError(route)
        lines += ['#[tokio::test]', f'async fn {test}()->TestResult{{']
        notice=notices.get(route)
        if notice is not None:
            lines += [f'    let notice=*openai::Deprecation::OperationDeprecation({Quote(route)}).expect("exact source notice");',f'    assert_eq!(notice.message,{Quote(notice)});','    let observed=std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));','    let captured=observed.clone();','    let config=Config::New("fixture")?.WithDeprecationObserver(move |event|captured.lock().expect("observer lock").push(event));']
        clientSetup='mock.ClientWith(config.clone())?' if notice is not None else 'mock.Client()?'
        lines += [f'    let request={request};', f'    let wire={wire};', f'    let response={Literal(response)};', f'    let mock=Mock::New(response)?;let client={clientSetup};let resource=client.{resource};', f'    let direct=resource.{method}({args}).await?;', '    CheckDecoded(serde_json::to_value(direct)?,serde_json::from_str(response)?)?;', f'    let plan=resource.Prepare{method}({args})?;', f'    CheckExpected(mock.Finish()?,{Quote(path)},&wire)?;']
        if notice is not None:
            lines += ['    assert_eq!(plan.OperationNotice(),Some(notice));',f'    RawOpen(&plan,response,{Quote(path)},&wire,Some(&config)).await?;','    assert_eq!(observed.lock().expect("observer lock").as_slice(),&[notice;3]);','    Ok(())','}']
        else:lines += [f'    RawOpen(&plan,response,{Quote(path)},&wire,None).await','}']
        selected.append(c)
        mapping[cid] = test
    assert len(selected) == 16, len(selected)
    observedCases={c["case"] for c in selected if c["route"] in notices}
    rows = []
    for row in doc['rows']:
        if not all((c in mapping for c in row['cases'])):
            continue
        allowed={"pytest.warns", "call.json() == {'foo': 'bar'}", "isinstance(call, _legacy_response.HttpxBinaryResponseContent)"}
        if set(row["unmapped"])-allowed:
            raise ValueError("Unexpected special source assertion "+row["upstream"])
        rows.append(dict(upstream=row["upstream"],tests=sorted(set(mapping[c] for c in row["cases"])),observed=row["observed"],unmapped=row["unmapped"],
                         statusCandidate="partial" if "pytest.warns" in row["unmapped"] else "verified-alternate", warningObserverCandidate="pytest.warns" in row["unmapped"] and all(c in observedCases for c in row["cases"])))
    return ('\n'.join(lines) + '\n', dict(pin=doc['pin'], archiveSha256=doc['archiveSha256'], cases=selected, rows=rows, caveat='Source-derived candidate classifications; native execution evidence is separate.'))
