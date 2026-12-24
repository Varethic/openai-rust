// Explicit selected file snapshots and native staged Agent uploads.
use crate::ExtraResources::{
    GenBetaAgentsEnvironmentsEnvironmentFile, GenBetaAgentsEnvironmentsFilesCreateRequest,
    GenBetaAgentsEnvironmentsFilesResource,
};
use crate::{
    Client, EncodeSegment, Error,
    Files::{FileCreateRequest, FileData, FileObject, FilePurpose},
    MultipartBody, RequestOptions,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    fs::{self, Metadata, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct AgentFileSelection {
    pub destination: String,
    pub file: FileData,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct PreparedAgentFile {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub path: String,
}
#[derive(Clone, Default, PartialEq)]
pub struct PreparedAgentFiles {
    pub uploadedFileIds: Vec<String>,
    pub files: Vec<PreparedAgentFile>,
}
impl fmt::Debug for PreparedAgentFiles {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("PreparedAgentFiles")
            .field("uploadedCount", &self.uploadedFileIds.len())
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentFileStage {
    Validate,
    Upload,
    Attach,
}
pub struct AgentFileFailure {
    pub stage: AgentFileStage,
    pub prepared: PreparedAgentFiles,
    pub error: Error,
}
impl fmt::Debug for AgentFileFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("AgentFileFailure")
            .field("stage", &self.stage)
            .field("prepared", &self.prepared)
            .field("error", &self.error)
            .finish()
    }
}
impl fmt::Display for AgentFileFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "Agent file {:?} failed: {}", self.stage, self.error)
    }
}
impl std::error::Error for AgentFileFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
fn Failure(stage: AgentFileStage, prepared: PreparedAgentFiles, error: Error) -> AgentFileFailure {
    AgentFileFailure {
        stage,
        prepared,
        error,
    }
}
pub struct StagedAgentFile {
    pub uploadedFileId: String,
    pub file: GenBetaAgentsEnvironmentsEnvironmentFile,
}
impl fmt::Debug for StagedAgentFile {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("StagedAgentFile { .. }")
    }
}

fn Invalid() -> Error {
    Error::InvalidRequest("Invalid or unsafe Agent file selection".into())
}
fn CheckDestination(value: &str) -> Result<(), Error> {
    if value.len() > 4096 || value.contains('\\') || value.chars().any(char::is_control) {
        return Err(Invalid());
    }
    let Some(rest) = value.strip_prefix("/workspace/") else {
        return Err(Invalid());
    };
    let parts = rest.split('/').collect::<Vec<_>>();
    if parts
        .iter()
        .any(|part| part.is_empty() || *part == "." || *part == "..")
        || matches!(parts[0], ".codex" | ".managed-agents")
        || parts[0].starts_with(".managed-agents-")
        || value == "/workspace/outputs"
    {
        return Err(Invalid());
    }
    Ok(())
}
fn BuildForms(
    client: &Client,
    files: Vec<AgentFileSelection>,
    options: &RequestOptions,
) -> Result<Vec<(String, MultipartBody)>, Error> {
    if files.is_empty() || files.len() > 256 || (files.len() > 1 && options.HasIdempotencyKey()) {
        return Err(Invalid());
    }
    let mut destinations = BTreeSet::new();
    let mut total = 0usize;
    for file in &files {
        CheckDestination(&file.destination)?;
        if !destinations.insert(file.destination.as_str()) {
            return Err(Invalid());
        }
        total = total
            .checked_add(file.file.bytes.len())
            .ok_or_else(Invalid)?;
        if total > 64 * 1024 * 1024 {
            return Err(Invalid());
        }
    }
    for destination in &destinations {
        let mut cut = destination.rfind('/');
        while let Some(at) = cut {
            if destinations.contains(&destination[..at]) {
                return Err(Invalid());
            }
            cut = destination[..at].rfind('/');
        }
    }
    let mut forms = Vec::with_capacity(files.len());
    for item in files {
        let form = FileCreateRequest::New(item.file, FilePurpose::UserData).Multipart()?;
        client.ValidateMultipart(&form, options)?;
        forms.push((item.destination, form));
    }
    Ok(forms)
}
async fn Upload(
    client: &Client,
    form: &MultipartBody,
    options: &RequestOptions,
) -> Result<FileObject, Error> {
    let file: FileObject = client
        .RequestMultipartWithOptions(Method::POST, "files", &[], form, options)
        .await?;
    EncodeSegment(&file.id)?;
    Ok(file)
}
impl GenBetaAgentsEnvironmentsFilesResource<'_> {
    pub async fn Prepare(
        &self,
        files: Vec<AgentFileSelection>,
        options: RequestOptions,
    ) -> Result<PreparedAgentFiles, AgentFileFailure> {
        let forms = BuildForms(self.client, files, &options).map_err(|error| {
            Failure(
                AgentFileStage::Validate,
                PreparedAgentFiles::default(),
                error,
            )
        })?;
        let mut prepared = PreparedAgentFiles::default();
        for (path, form) in forms {
            match Upload(self.client, &form, &options).await {
                Ok(file) => {
                    prepared.uploadedFileIds.push(file.id.clone());
                    prepared.files.push(PreparedAgentFile {
                        kind: "file_id".into(),
                        fileId: file.id,
                        path,
                    });
                }
                Err(error) => return Err(Failure(AgentFileStage::Upload, prepared, error)),
            }
        }
        Ok(prepared)
    }
    pub async fn PrepareDirectory(
        &self,
        root: &Path,
        destination: &str,
        include: &[String],
        options: RequestOptions,
    ) -> Result<PreparedAgentFiles, AgentFileFailure> {
        let selected = SelectAgentDirectory(root, destination, include).map_err(|error| {
            Failure(
                AgentFileStage::Validate,
                PreparedAgentFiles::default(),
                error,
            )
        })?;
        self.Prepare(selected, options).await
    }
    pub async fn Upload(
        &self,
        environmentId: &str,
        selection: AgentFileSelection,
        options: RequestOptions,
    ) -> Result<StagedAgentFile, AgentFileFailure> {
        if environmentId.is_empty() {
            return Err(Failure(
                AgentFileStage::Validate,
                PreparedAgentFiles::default(),
                Error::InvalidRequest("Expected a non-empty environment_id".into()),
            ));
        }
        EncodeSegment(environmentId).map_err(|error| {
            Failure(
                AgentFileStage::Validate,
                PreparedAgentFiles::default(),
                error,
            )
        })?;
        let prepared = self.Prepare(vec![selection], options.clone()).await?;
        let item = prepared
            .files
            .first()
            .ok_or_else(|| Failure(AgentFileStage::Upload, prepared.clone(), Invalid()))?;
        let params: GenBetaAgentsEnvironmentsFilesCreateRequest = serde_json::from_value(
            json!({"type":"file_id","file_id":item.fileId,"path":item.path}),
        )
        .map_err(|error| Failure(AgentFileStage::Attach, prepared.clone(), error.into()))?;
        let result = self
            .PrepareCreate(environmentId, &params)
            .map_err(|error| Failure(AgentFileStage::Attach, prepared.clone(), error))?
            .WithOptions(options)
            .Send(self.client)
            .await
            .map_err(|error| Failure(AgentFileStage::Attach, prepared.clone(), error))?;
        if result.environmentId != environmentId || result.path != item.path {
            return Err(Failure(
                AgentFileStage::Attach,
                prepared,
                Error::InvalidResponse("Agent staged file identity mismatch"),
            ));
        }
        Ok(StagedAgentFile {
            uploadedFileId: item.fileId.clone(),
            file: result,
        })
    }
}

fn PrivateName(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == ".env"
        || lower.starts_with(".env.")
        || matches!(
            lower.as_str(),
            ".git" | ".codex" | ".managed-agents" | ".ssh" | ".aws"
        )
        || lower.starts_with(".managed-agents-")
}
fn IsLink(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_type().is_symlink() || meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}
fn SameFile(before: &Metadata, after: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        before.dev() == after.dev()
            && before.ino() == after.ino()
            && before.len() == after.len()
            && before.modified().ok() == after.modified().ok()
    }
    #[cfg(not(unix))]
    {
        before.len() == after.len() && before.modified().ok() == after.modified().ok()
    }
}
fn ReadSnapshot(root: &Path, path: &Path) -> Result<Vec<u8>, Error> {
    let before = fs::symlink_metadata(path).map_err(|_| Invalid())?;
    if !before.is_file() || IsLink(&before) || before.len() > 64 * 1024 * 1024 {
        return Err(Invalid());
    }
    let canonical = path.canonicalize().map_err(|_| Invalid())?;
    if !canonical.starts_with(root) {
        return Err(Invalid());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // Open reparse point itself; do not follow final link.
    }
    let mut file = options.open(&canonical).map_err(|_| Invalid())?;
    let opened = file.metadata().map_err(|_| Invalid())?;
    if !opened.is_file() || IsLink(&opened) || !SameFile(&before, &opened) {
        return Err(Invalid());
    }
    let mut bytes = Vec::new();
    (&mut file)
        .take(before.len() + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Invalid())?;
    let after = file.metadata().map_err(|_| Invalid())?;
    if bytes.len() as u64 != before.len()
        || !SameFile(&before, &after)
        || path.canonicalize().map_err(|_| Invalid())? != canonical
    {
        return Err(Invalid());
    }
    Ok(bytes)
}
fn SegmentMatch(pattern: &str, component: &str) -> bool {
    let p = pattern.chars().collect::<Vec<_>>();
    let c = component.chars().collect::<Vec<_>>();
    let mut row = vec![false; c.len() + 1];
    row[0] = true;
    for token in p {
        let mut next = vec![false; c.len() + 1];
        if token == '*' {
            next[0] = row[0];
            for i in 1..=c.len() {
                next[i] = row[i] || next[i - 1];
            }
        } else {
            for i in 1..=c.len() {
                next[i] = row[i - 1] && (token == '?' || token == c[i - 1]);
            }
        }
        row = next;
    }
    row[c.len()]
}
fn GlobMatch(pattern: &[&str], path: &[String]) -> bool {
    let mut row = vec![false; path.len() + 1];
    row[0] = true;
    for p in pattern {
        let mut next = vec![false; path.len() + 1];
        if *p == "**" {
            next[0] = row[0];
            for i in 1..=path.len() {
                next[i] = row[i] || next[i - 1];
            }
        } else {
            for i in 1..=path.len() {
                next[i] = row[i - 1] && SegmentMatch(p, &path[i - 1]);
            }
        }
        row = next;
    }
    row[path.len()]
}
/// Review-only explicit snapshot selection. Supports literal path components,
/// *, ? and **; no symlinks/reparse points, secrets or parent traversal. This
/// bounded helper is intended for a trusted explicitly selected directory,
/// not an adversarial filesystem changing ancestor directories concurrently.
pub fn SelectAgentDirectory(
    root: &Path,
    destination: &str,
    include: &[String],
) -> Result<Vec<AgentFileSelection>, Error> {
    CheckDestination(&format!("{destination}/a"))?;
    if include.is_empty() || include.len() > 128 {
        return Err(Invalid());
    }
    let pattern = include
        .iter()
        .map(|p| {
            if p.len() > 512 || p.contains(['\\', '[', ']']) || p.chars().any(char::is_control) {
                return Err(Invalid());
            }
            let segments = p.split('/').collect::<Vec<_>>();
            if segments
                .iter()
                .any(|x| x.is_empty() || *x == "." || *x == ".." || x.contains(':'))
            {
                return Err(Invalid());
            }
            Ok(segments)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let meta = fs::symlink_metadata(root).map_err(|_| Invalid())?;
    if !meta.is_dir() || IsLink(&meta) {
        return Err(Invalid());
    }
    let canonical = root.canonicalize().map_err(|_| Invalid())?;
    let mut pending = vec![(canonical.clone(), Vec::<String>::new())];
    let mut chosen = BTreeMap::<String, PathBuf>::new();
    let mut visits = 0usize;
    while let Some((dir, parts)) = pending.pop() {
        if parts.len() > 32 {
            return Err(Invalid());
        }
        for entry in fs::read_dir(&dir).map_err(|_| Invalid())? {
            visits += 1;
            if visits > 8192 {
                return Err(Invalid());
            }
            let entry = entry.map_err(|_| Invalid())?;
            let name = entry.file_name().into_string().map_err(|_| Invalid())?;
            let mut path = parts.clone();
            path.push(name);
            let selected = pattern.iter().any(|p| GlobMatch(p, &path));
            let meta = fs::symlink_metadata(entry.path()).map_err(|_| Invalid())?;
            if IsLink(&meta) {
                if selected {
                    return Err(Invalid());
                }
                continue;
            }
            if path.iter().any(|name| PrivateName(name)) {
                if selected {
                    return Err(Invalid());
                }
                continue;
            }
            if meta.is_dir() {
                pending.push((entry.path(), path));
                continue;
            }
            if !selected {
                continue;
            }
            if !meta.is_file() {
                return Err(Invalid());
            }
            let target = format!("{destination}/{}", path.join("/"));
            CheckDestination(&target)?;
            chosen.insert(target, entry.path());
            if chosen.len() > 256 {
                return Err(Invalid());
            }
        }
    }
    if chosen.is_empty() {
        return Err(Invalid());
    }
    let mut items = Vec::new();
    let mut total = 0usize;
    for (destination, path) in chosen {
        let bytes = ReadSnapshot(&canonical, &path)?;
        total = total.checked_add(bytes.len()).ok_or_else(Invalid)?;
        if total > 64 * 1024 * 1024 {
            return Err(Invalid());
        }
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(Invalid)?;
        items.push(AgentFileSelection {
            destination,
            file: FileData::New(filename, bytes),
        });
    }
    Ok(items)
}
