#!/usr/bin/env python3
"""Instrument existing exact source-literal fixtures without replacing material assertions."""
import hashlib,json,re,subprocess
from pathlib import Path


def Instrument(source,rows):
    for row in rows:
        name=row['test'];pattern=r'(?m)^async fn '+re.escape(name)+r'\(\) -> TestResult \{\n';matches=list(re.finditer(pattern,source))
        if len(matches)!=1:raise ValueError(('Native fixture declaration drift',name))
        start=matches[0].end();end=source.index('\n}',start);body=source[start:end]
        if hashlib.sha256(body.encode()).hexdigest()!=row['bodySha256']:raise ValueError(('Native fixture source body drift',name))
        expected=row['expectedInvocations'];message=json.dumps(row['message'],ensure_ascii=False);operation=json.dumps(row['operation'],ensure_ascii=False)
        configType='Config' if row['mode']=='predispatch' or re.search(r'(?m)^use openai::\{[^\n]*\bConfig\b',source) else 'openai::Config'
        prefix=[f'    let notice = *openai::Deprecation::OperationDeprecation({operation}).expect("exact source notice");',f'    assert_eq!(notice.message, {message});','    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));','    let captured = observed.clone();',f'    let config = {configType}::New("fixture")?.WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));']
        if row['mode']=='predispatch':
            old='Client::New(Config::New("fixture")?.WithBaseUrl('
            if body.count(old)!=1 or body.count('matches!(')!=expected:raise ValueError(('Predispatch shape drift',name))
            result=body.replace(old,'Client::New(config.WithBaseUrl(')
        else:
            regex=r'mock\.Client(?:With\(openai::Config::New\("fixture"\)\?\)|\(\))\?'
            calls=list(re.finditer(regex,body))
            if len(calls)!=expected:raise ValueError(('Mock invocation drift',name,len(calls),expected))
            result=body
            for i,call in reversed(list(enumerate(calls))):
                config='config' if i==len(calls)-1 else 'config.clone()'
                result=result[:call.start()]+f'mock.ClientWith({config})?'+result[call.end():]
        suffix=f'    assert_eq!(observed.lock().expect("observer lock").as_slice(), &[notice; {expected}]);\n'
        if result.count('    Ok(())')!=1:raise ValueError(('Fixture end drift',name))
        result=result.replace('    Ok(())',suffix+'    Ok(())')
        source=source[:start]+'\n'.join(prefix)+'\n'+result+source[end:]
    return source


def Apply(files,repo,selection=None):
    p=selection or repo/'docs/DeprecationFixtureSelection.json';data=json.loads(p.read_text(encoding='utf8'))
    if data['pin']!='3e432ed070623e8b2ea7e131d06b297ca0d36b73' or len(data['fixtures'])!=157:raise ValueError('Notice fixture scope drift')
    for file,source in list(files.items()):
        rows=[r for r in data['fixtures'] if r['file']==file]
        if not rows:continue
        updated=Instrument(source,rows)
        files[file]=subprocess.run(['rustfmt','--edition','2024','--emit','stdout','--config','skip_children=true'],cwd=repo,input=updated.encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True).stdout.decode().replace('\r\n','\n')
    return files
