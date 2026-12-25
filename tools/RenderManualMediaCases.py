#!/usr/bin/env python3
"""Render exact source literal fixture candidates from audited pinned AST inputs."""
import base64, collections, hashlib, json, pathlib, re

def Generate(doc, notices):
    Quote = lambda x: json.dumps(x, ensure_ascii=False)
    Literal = lambda x: 'r#"' + json.dumps(x, ensure_ascii=False, separators=(',', ':')) + '"#'
    Body = lambda x: 'serde_json::from_str(' + Literal(x) + ')?'
    Text = lambda x: Quote(x) + '.into()'

    def SourceFile(v):
        assert base64.b64decode(v['$sourceBytesBase64'], validate=True) == b'Example data'
        return 'ExampleFile()'

    def OptionalText(p, k):
        return 'Some(' + Text(p[k]) + ')' if k in p else 'None'

    def CamelName(s):
        x = s.split('_')
        return x[0] + ''.join((y.title() for y in x[1:]))

    def PartsExpression(p, files=(), floats=()):
        parts = []

        def flat(k, v):
            if isinstance(v, dict) and '$sourceBytesBase64' in v:
                assert k in files
                SourceFile(v)
                parts.append(dict(name=k, body='Example data', file=True))
            elif isinstance(v, dict):
                for name, item in v.items():
                    flat(k + '[' + name + ']', item)
            elif isinstance(v, list):
                for item in v:
                    flat(k + '[]', item)
            elif v is not None:
                value = str(v).lower() if type(v) is bool else str(float(v)) if k in floats else str(v)
                parts.append(dict(name=k, body=value, file=False))
        for k, v in p.items():
            flat(k, v)
        return Body(parts)

    def SetFields(p, names, optional):
        result = []
        for k in names:
            if k in p:
                wrapper = 'Optional::Value' if k in optional else 'Some'
                result.append(f'    request.{CamelName(k)}={wrapper}({Body(p[k])});')
        return result
    HEAD = '// Exact manual media fixtures derived from the pinned public SDK literal calls.\n#[allow(dead_code)]\n#[path = "IndexedSupport/mod.rs"]\nmod IndexedSupport;\nuse IndexedSupport::{CheckDecoded,Mock,PinnedWireEqual,Recorded,TestResult};\nuse openai::{BinaryStream,Client,Config,Error,NonStreamingFlag,RawResponse,RequestOptions,SseStream,Models::Optional};\nuse openai::{Audio::*,Embeddings::*,Files::*,Images::*,Uploads::*};\nuse serde::{Deserialize,Serialize,de::DeserializeOwned};\nuse serde_json::{Value,json};\n\n#[derive(Deserialize,PartialEq,Eq,PartialOrd,Ord,Debug)]\nstruct Part { name:String,body:String,file:bool }\nfn ExampleFile()->FileData{FileData::New("upload",b"Example data".to_vec())}\nfn Head(record:&Recorded,path:&str,accept:&str){\n    assert_eq!(record.method,"POST"); assert_eq!(record.target,path);\n    assert_eq!(record.headers.get("accept").map(String::as_str),Some(accept));\n    assert_eq!(record.headers.get("x-stainless-lang").map(String::as_str),Some("rust"));\n    assert_eq!(record.headers.get("authorization").map(String::as_str),Some("Bearer fixture"));\n}\nenum Expected {Json(Value),Multipart(Vec<Part>)}\nfn Wire(record:Recorded,path:&str,accept:&str,expected:&Expected)->TestResult{\n    Head(&record,path,accept);\n    let content=record.headers.get("content-type").ok_or("Missing content type")?;\n    match expected{\n        Expected::Json(value)=>{\n            assert!(content.starts_with("application/json"));\n            assert!(PinnedWireEqual(&serde_json::from_slice::<Value>(&record.body)?,value));\n        }\n        Expected::Multipart(parts)=>{\n            let boundary=content.strip_prefix("multipart/form-data; boundary=").ok_or("Missing multipart boundary")?;\n            let marker=format!("--{}",boundary.trim_matches(\'"\'));\n            let text=std::str::from_utf8(&record.body)?;\n            let mut observed=Vec::new();\n            for part in text.split(&marker){\n                if part.is_empty()||part=="--\\r\\n"||part=="--"{continue}\n                let (headers,value)=part.strip_prefix("\\r\\n").ok_or("Part prefix")?.split_once("\\r\\n\\r\\n").ok_or("Part header")?;\n                let disposition=headers.lines().find(|line|line.to_ascii_lowercase().starts_with("content-disposition:")).ok_or("Missing disposition")?;\n                let name=disposition.split("; ").find_map(|s|s.strip_prefix("name=\\"").and_then(|s|s.strip_suffix(\'"\'))).ok_or("Missing name")?;\n                let file=disposition.contains("filename=");\n                if file{\n                    assert!(disposition.contains("filename=\\"upload\\""));\n                    assert!(headers.to_ascii_lowercase().contains("content-type: application/octet-stream"));\n                }\n                observed.push(Part{name:name.into(),body:value.strip_suffix("\\r\\n").ok_or("Part suffix")?.into(),file});\n            }\n            let mut comparable:Vec<_>=parts.iter().map(|p|(&p.name,&p.body,p.file)).collect(); comparable.sort();\n            let mut actual:Vec<_>=observed.iter().map(|p|(&p.name,&p.body,p.file)).collect(); actual.sort();\n            assert_eq!(actual,comparable);\n        }\n    }\n    Ok(())\n}\nasync fn Read(mut stream:BinaryStream,response:&str)->Result<Vec<u8>,Box<dyn std::error::Error>>{\n    assert!(!stream.IsClosed()); let mut bytes=vec![];\n    while let Some(chunk)=stream.Next().await?{bytes.extend(chunk)}\n    assert!(stream.IsClosed()); assert_eq!(bytes,response.as_bytes()); Ok(bytes)\n}\nfn Typed<T:Serialize>(value:T,response:&str)->TestResult{\n    CheckDecoded(serde_json::to_value(value)?,serde_json::from_str(response)?)\n}\nfn Raw<T:Serialize+DeserializeOwned>(raw:RawResponse,response:&str)->TestResult{\n    assert_eq!(raw.Body(),response.as_bytes()); Typed(raw.Parse::<T>()?,response)\n}\nasync fn OpenTyped<T:Serialize+DeserializeOwned>(opened:BinaryStream,response:&str)->TestResult{\n    Typed(serde_json::from_slice::<T>(&Read(opened,response).await?)?,response)\n}\n'
    lines = [HEAD]
    cases = []
    mapping = {}

    testStart = 0
    observedCases = set()
    def StartTest(c, name):
        nonlocal testStart
        testStart = len(lines)
        lines.extend(['#[tokio::test]', f'async fn {name}()->TestResult{{'])

    def Finish(c, name, kind):
        if c['route'] in notices:
            notice = notices[c['route']]
            block = lines[testStart+2:]
            expected = 1 if kind == 'predispatch' else 3
            actual = sum(line.count('mock.Client()?') for line in block)
            if kind == 'predispatch':
                if actual or sum('assert!(matches!(' in line for line in block)!=1:raise ValueError('Unexpected deprecated path fixture')
                block=[line.replace('Client::New(Config::New("fixture")?.WithBaseUrl(', 'Client::New(config.WithBaseUrl(') for line in block]
            else:
                if actual!=expected:raise ValueError('Unexpected deprecated invocation count')
                block=[line.replace('mock.Client()?','mock.ClientWith(config.clone())?') for line in block]
            lines[testStart+2:]=[
                f'    let notice=*openai::Deprecation::OperationDeprecation({Quote(c["route"])}).expect("exact source notice");',
                f'    assert_eq!(notice.message,{Quote(notice)});',
                '    let observed=std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));',
                '    let captured=observed.clone();',
                '    let config=Config::New("fixture")?.WithDeprecationObserver(move |event|captured.lock().expect("observer lock").push(event));',
                *block,
                f'    assert_eq!(observed.lock().expect("observer lock").as_slice(),&[notice;{expected}]);']
            observedCases.add(c['case'])
        lines.extend(['    Ok(())', '}'])
        cases.append({**c, 'test': name, 'nativeMode': kind, 'deprecationObserverCandidate': c['case'] in observedCases})
        mapping[c['case']] = name

    def Modes(typ, endpoint, path, request, wire, response, direct, buffered, opened, conversion=None):
        lines.extend(request)
        lines.extend([f'    let wire={wire};', f'    let response={Literal(response)};', '    let options=RequestOptions::default();', '    let mock=Mock::New(response)?;let client=mock.Client()?;', f'    let resource=client.{endpoint};', f'    let direct=resource.{direct}.await?;'])
        if conversion:
            lines.append(f'    let {conversion}::Json(direct)=direct else {{return Err("Expected JSON response".into())}};')
        lines.extend([f'    let direct:{typ}=direct; Typed(direct,response)?;', f'    Wire(mock.Finish()?,{Quote(path)},"application/json",&wire)?;', '    let mock=Mock::New(response)?;let client=mock.Client()?;', f'    let resource=client.{endpoint};', f'    Raw::<{typ}>(resource.{buffered}.await?,response)?;', f'    Wire(mock.Finish()?,{Quote(path)},"application/json",&wire)?;', '    let mock=Mock::New(response)?;let client=mock.Client()?;', f'    let resource=client.{endpoint};', f'    OpenTyped::<{typ}>(resource.{opened}.await?,response).await?;', f'    Wire(mock.Finish()?,{Quote(path)},"application/json",&wire)?;'])

    def Sse(endpoint, path, request, wire, call, typ, event):
        lines.extend(request)
        lines.extend([f'    let wire={wire};', f'    let event={Literal(event)};', '    let fixture=format!("data: {event}\\r\\n\\r\\ndata: [DONE]\\r\\n\\r\\n");', '    let mock=Mock::Sse(&fixture)?;let client=mock.Client()?;', f'    let mut stream:SseStream=client.{endpoint}.{call}.await?;', '    assert!(!stream.IsClosed());', f'    let parsed:{typ}=stream.NextJson().await?.ok_or("Missing event")?;', '    Typed(parsed,event)?;', '    stream.Close();assert!(stream.IsClosed());', f'    Wire(mock.Finish()?,{Quote(path)},"text/event-stream",&wire)?;'])
    for c in doc['cases']:
        route = c['route']
        p = c['params']
        name = 'PinnedManualLiteral' + c['case'].upper()
        if c['variant'] == 'path' and route.startswith(('client.responses.', 'client.beta.responses.', 'client.beta.threads.', 'client.uploads.parts.')):
            StartTest(c, name)
            lines.append('    let client=Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;')
            diag = next((k for k, v in p.items() if v == ''))
            diagnostic = Quote('Expected a non-empty value for `' + diag + "` but received ''")
            if route == 'client.uploads.parts.create':
                lines.extend(['    let resource=client.Uploads().Parts();', '    let options=RequestOptions::default();'])
                for call in ['Create("",ExampleFile())', 'CreateRaw("",ExampleFile())', 'OpenCreate("",ExampleFile(),&options)']:
                    lines.append(f'    assert!(matches!(resource.{call}.await,Err(Error::InvalidRequest(message)) if message=={diagnostic}));')
            else:
                if route == 'client.responses.retrieve':
                    module = 'StrictStableResources'
                    typ = 'GenResponsesRetrieveRequest'
                    ep = 'StrictStable().Responses()'
                    method = 'RetrieveStream'
                    args = '""'
                    keys = ['response_id']
                elif route == 'client.beta.responses.retrieve':
                    module = 'IndexedResources'
                    typ = 'GenBetaResponsesRetrieveRequest'
                    ep = 'Beta().Responses()'
                    method = 'RetrieveStream'
                    args = '""'
                    keys = ['response_id']
                elif route == 'client.beta.threads.runs.create':
                    module = 'ExtraResources'
                    typ = 'GenBetaThreadsRunsCreateRequest'
                    ep = 'Beta().Threads().Runs()'
                    method = 'CreateStream'
                    args = Quote(p['thread_id'])
                    keys = ['thread_id']
                elif route == 'client.beta.threads.runs.submit_tool_outputs':
                    module = 'ExtraResources'
                    typ = 'GenBetaThreadsRunsSubmitToolOutputsRequest'
                    ep = 'Beta().Threads().Runs()'
                    method = 'SubmitToolOutputsStream'
                    args = Quote(p['thread_id']) + ',' + Quote(p['run_id'])
                    keys = ['thread_id', 'run_id']
                else:
                    raise ValueError(route)
                payload = {k: v for k, v in p.items() if k not in keys}
                lines.extend([f'    let request:openai::{module}::{typ}={Body(payload)};', f'    assert!(matches!(client.{ep}.{method}({args},&request).await,Err(Error::InvalidRequest(message)) if message=={diagnostic}));'])
            Finish(c, name, 'predispatch')
            continue
        if not route.startswith(('client.audio.', 'client.images.', 'client.files.', 'client.embeddings.', 'client.uploads.parts.')):
            continue
        assert c['variant'] == 'positive', c
        StartTest(c, name)
        if route == 'client.embeddings.create':
            response = {'object': 'list', 'model': p['model'], 'data': [{'object': 'embedding', 'index': 0, 'embedding': [1.0] if 'encoding_format' in p else 'AACAPw=='}], 'usage': {'prompt_tokens': 1, 'total_tokens': 1}}
            expected = {**p, 'encoding_format': p.get('encoding_format', 'base64')}
            lines.extend([f'    let request:EmbeddingCreateRequest={Body(p)};', f'    let response={Literal(response)};', f'    let wire=Expected::Json({Body(expected)});', '    let mock=Mock::New(response)?;let client=mock.Client()?;', '    let direct:EmbeddingResponse=client.Embeddings().Create(&request).await?;', '    assert_eq!(direct.data.len(),1);assert_eq!(direct.data[0].embedding.ToFloats()?,vec![1.0]);', '    Wire(mock.Finish()?,"/v1/embeddings","application/json",&wire)?;', '    let mock=Mock::New(response)?;let client=mock.Client()?;', '    let raw=client.Embeddings().CreateRawParsed(&request).await?;', '    assert_eq!(raw.Raw().Body(),response.as_bytes());let parsed=raw.Parse()?;assert_eq!(parsed,direct);', '    Wire(mock.Finish()?,"/v1/embeddings","application/json",&wire)?;', '    let mock=Mock::New(response)?;let client=mock.Client()?;', '    let mut opened=client.Embeddings().OpenCreate(&request,&RequestOptions::default()).await?;', '    assert!(!opened.Stream().IsClosed());let mut bytes=vec![];while let Some(chunk)=opened.Stream().Next().await?{bytes.extend(chunk)}', '    assert_eq!(bytes,response.as_bytes());assert!(opened.Stream().IsClosed());assert_eq!(opened.ParseBody(&bytes)?,direct);', '    Wire(mock.Finish()?,"/v1/embeddings","application/json",&wire)?;'])
        elif route == 'client.audio.speech.create':
            lines.extend([f'    let request:SpeechRequest={Body(p)};', '    let response=r#"{"foo":"bar"}"#;', f'    let wire=Expected::Json({Body(p)});', '    let mock=Mock::New(response)?;let client=mock.Client()?;', '    let binary:RawResponse=client.Audio().Speech().Create(&request).await?;', '    assert_eq!(binary.Parse::<Value>()?,json!({"foo":"bar"}));assert_eq!(binary.Body(),response.as_bytes());', '    Wire(mock.Finish()?,"/v1/audio/speech","application/octet-stream",&wire)?;', '    let mock=Mock::New(response)?;let client=mock.Client()?;', '    Read(client.Audio().Speech().Open(&request).await?,response).await?;', '    Wire(mock.Finish()?,"/v1/audio/speech","application/octet-stream",&wire)?;'])
        elif route.startswith('client.audio.transcription') or route.startswith('client.audio.translation'):
            trans = 'transcriptions' in route
            SourceFile(p['file'])
            kind = 'Transcription' if trans else 'Translation'
            request = [f"    let {('mut ' if len(p) > 3 else '')}request={kind}Request::New({Quote(p['model'])},ExampleFile());"]
            opts = [k for k in p if k not in ('model', 'file', 'stream')]
            request = [f"    let {('mut ' if opts else '')}request={kind}Request::New({Quote(p['model'])},ExampleFile());"] + SetFields(p, opts, [])
            wire = f"Expected::Multipart({PartsExpression(p, ['file'], ['temperature'])})"
            ep = f'Audio().{kind}s()'
            path = f'/v1/audio/{kind.lower()}s'
            if p.get('stream') is True:
                Sse(ep, path, request, wire, 'CreateStream(request)', 'TranscriptionStreamEvent', {'type': 'transcript.text.delta', 'delta': 'fixture', 'logprobs': None, 'segment_id': None})
                Finish(c, name, 'sse')
                continue
            if trans:
                flag = 'NonStreamingFlag::ExplicitFalse' if p.get('stream') is False else 'NonStreamingFlag::Omitted'
                direct = f'CreateWithFlag(request.clone(),{flag})'
                buffered = f'CreateRawWithFlag(request.clone(),{flag},&options)'
                opened = f'OpenCreate(request,{flag},&options)'
            else:
                direct = 'Create(request.clone())'
                buffered = 'CreateRaw(request.clone(),&options)'
                opened = 'OpenCreate(request,&options)'
            Modes(kind, ep, path, request, wire, {'text': 'fixture'}, direct, buffered, opened, kind + 'Result')
        elif route == 'client.audio.voice_consents.create':
            SourceFile(p['recording'])
            request = [f"    let request=VoiceConsentCreateRequest{{language:{Text(p['language'])},name:{Text(p['name'])},recording:ExampleFile()}};"]
            Modes('VoiceConsent', 'Audio().VoiceConsents()', '/v1/audio/voice_consents', request, f"Expected::Multipart({PartsExpression(p, ['recording'])})", {'id': 'consent', 'created_at': 1, 'language': p['language'], 'name': p['name'], 'object': 'audio.voice_consent'}, 'Create(request.clone())', 'CreateRaw(request.clone(),&options)', 'OpenCreate(request,&options)')
        elif route == 'client.audio.voices.create':
            if 'audio_sample' in p:
                SourceFile(p['audio_sample'])
                request = [f"    let request=VoiceCreateRequest::AudioSample{{audioSample:ExampleFile(),consent:{Text(p['consent'])},name:{Text(p['name'])},includeType:{str('type' in p).lower()}}};"]
                kind = 'audio_sample'
            else:
                request = [f"    let request=VoiceCreateRequest::Prompt{{name:{Text(p['name'])},prompt:{Text(p['prompt'])},model:{OptionalText(p, 'model')},scriptHint:{OptionalText(p, 'script_hint')}}};"]
                kind = 'prompt'
            Modes('Voice', 'Audio().Voices()', '/v1/audio/voices', request, f"Expected::Multipart({PartsExpression(p, ['audio_sample'])})", {'id': 'voice', 'created_at': 1, 'name': p['name'], 'object': 'audio.voice', 'type': kind}, 'Create(request.clone())', 'CreateRaw(request.clone(),&options)', 'OpenCreate(request,&options)')
        elif route == 'client.images.create_variation':
            SourceFile(p['image'])
            opts = [k for k in p if k != 'image']
            request = [f"    let {('mut ' if opts else '')}request=ImageVariationRequest::New(ExampleFile());"] + SetFields(p, opts, ['model', 'n', 'response_format', 'size'])
            Modes('ImagesResponse', 'Images()', '/v1/images/variations', request, f"Expected::Multipart({PartsExpression(p, ['image'])})", {'created': 1, 'data': [{'url': 'https://example.test/image'}]}, 'CreateVariation(request.clone())', 'CreateVariationRaw(request.clone(),&options)', 'OpenVariation(request,&options)')
        elif route == 'client.images.edit':
            settings = ['background', 'complexity', 'frame_count', 'frame_duration_ms', 'model', 'n', 'output_compression', 'output_format', 'partial_images', 'quality', 'response_format', 'safety_identifier', 'size', 'user']
            files = ['image', 'markup', 'mask']
            settingValues = {k: v for k, v in p.items() if k in settings}
            request = [f"    let mut request=ImageEditRequest::New({Quote(p['prompt'])});", f'    request.settings={Body(settingValues)};']
            for k in files:
                if k in p:
                    SourceFile(p[k])
                    request.append('    request.' + k + '=Some(' + ('ImageFiles::Single(ExampleFile())' if k == 'image' else 'ExampleFile()') + ');')
            request += SetFields(p, [k for k in p if k not in settings + files + ['prompt', 'stream']], ['input_fidelity', 'svg'])
            wire = f'Expected::Multipart({PartsExpression(p, files)})' if any((k in p for k in files)) else f'Expected::Json({Body(p)})'
            if p.get('stream') is True:
                Sse('Images()', '/v1/images/edits', request, wire, 'EditStream(request)', 'ImageStreamEvent', {'type': 'image_edit.partial_image', 'b64_json': 'YQ==', 'background': 'transparent', 'created_at': 1, 'output_format': 'png', 'partial_image_index': 0, 'quality': 'high', 'size': '1024x1024'})
                Finish(c, name, 'sse')
                continue
            flag = 'NonStreamingFlag::ExplicitFalse' if p.get('stream') is False else 'NonStreamingFlag::Omitted'
            Modes('ImagesResponse', 'Images()', '/v1/images/edits', request, wire, {'created': 1, 'data': [{'url': 'https://example.test/image'}]}, f'EditWithFlag(request.clone(),{flag})', f'EditRawWithFlag(request.clone(),{flag},&options)', f'OpenEdit(request,{flag},&options)')
        elif route == 'client.files.create':
            SourceFile(p['file'])
            assert p['purpose'] == 'assistants'
            request = [f"    let {('mut ' if 'expires_after' in p else '')}request=FileCreateRequest::New(ExampleFile(),FilePurpose::Assistants);"]
            if 'expires_after' in p:
                assert p['expires_after'] == {'anchor': 'created_at', 'seconds': 3600}
                request.append('    request.expiresAfter=Some(ExpiresAfter::FromCreation(3600));')
            Modes('FileObject', 'Files()', '/v1/files', request, f"Expected::Multipart({PartsExpression(p, ['file'])})", {'id': 'file', 'object': 'file', 'bytes': 12, 'created_at': 1, 'filename': 'upload', 'purpose': 'assistants', 'status': 'processed'}, 'Create(request.clone())', 'CreateRaw(request.clone())', 'OpenCreate(request,&options)')
        elif route == 'client.uploads.parts.create':
            SourceFile(p['data'])
            value = Quote(p['upload_id'])
            Modes('UploadPart', 'Uploads().Parts()', '/v1/uploads/' + p['upload_id'] + '/parts', [], f"Expected::Multipart({PartsExpression({'data': p['data']}, ['data'])})", {'id': 'part', 'object': 'upload.part', 'created_at': 1, 'upload_id': p['upload_id']}, f'Create({value},ExampleFile())', f'CreateRaw({value},ExampleFile())', f'OpenCreate({value},ExampleFile(),&options)')
        else:
            raise ValueError(route)
        Finish(c, name, 'typed/raw/open' if route != 'client.audio.speech.create' else 'binary/raw/open')
    assert len(cases) == 30, len(cases)
    bycase = {c['case']: c for c in cases}
    rows = []
    for row in doc['rows']:
        if not all((c in mapping for c in row['cases'])):
            continue
        warn = 'pytest.warns' in row['source']
        rows.append(dict(upstream=row['upstream'], tests=sorted({mapping[c] for c in row['cases']}), statusCandidate='partial' if warn else 'verified-alternate', modes=sorted({bycase[c]['nativeMode'] for c in row['cases']}), warnings=warn, warningObserverCandidate=warn and all(c in observedCases for c in row['cases']), sourceAssertions=row['observed'], sourceUnmapped=row['unmapped'], limits='Rust explicit typed/raw/owned stream APIs and async-only execution are native alternates, not Python runtime object identity or transport engines. Exact opt-in native notice callbacks are candidate fixtures where mapped; Python warning filter/class behavior remains distinct; multipart temperature uses typed decimal spelling. Candidate only until native verification and per-case review.'))
    return ('\n'.join(lines) + '\n', dict(pin=doc['pin'], archiveSha256=doc['archiveSha256'], cases=cases, rows=rows))
