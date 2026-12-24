use openai::{Client, Config, Error};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    error::Error as StdError,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub type TestResult = Result<(), Box<dyn StdError>>;

pub struct Recorded {
    pub(crate) method: String,
    pub(crate) target: String,
    pub(crate) headers: BTreeMap<String, String>,
    pub(crate) body: Vec<u8>,
}
pub struct Mock {
    url: String,
    worker: JoinHandle<Result<Recorded, String>>,
}

pub(crate) fn ReadRequest(stream: &mut TcpStream) -> Result<Recorded, String> {
    stream
        .set_nonblocking(false)
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader
        .read_line(&mut first)
        .map_err(|error| error.to_string())?;
    let mut words = first.split_whitespace();
    let method = words.next().ok_or("Missing method")?.to_owned();
    let target = words.next().ok_or("Missing path")?.to_owned();
    let mut headers = BTreeMap::new();
    for _ in 0..128 {
        let mut line = String::new();
        if reader
            .read_line(&mut line)
            .map_err(|error| error.to_string())?
            == 0
        {
            return Err("Unexpected header EOF".into());
        }
        if line == "\r\n" {
            let length = headers
                .get("content-length")
                .map(|value: &String| value.parse::<usize>())
                .transpose()
                .map_err(|error| error.to_string())?
                .unwrap_or(0);
            if length > 4 * 1024 * 1024 {
                return Err("Fixture request exceeds limit".into());
            }
            let mut body = vec![0u8; length];
            reader
                .read_exact(&mut body)
                .map_err(|error| error.to_string())?;
            return Ok(Recorded {
                method,
                target,
                headers,
                body,
            });
        }
        let (name, value) = line.split_once(':').ok_or("Invalid header")?;
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    Err("Too many headers".into())
}

impl Mock {
    pub fn New(response: &str) -> Result<Self, Box<dyn StdError>> {
        Self::WithMime(response, "application/json", None)
    }
    #[allow(dead_code)] // Special transport integration fixtures.
    pub fn Reply(response: &str, mime: &'static str) -> Result<Self, Box<dyn StdError>> {
        Self::WithMime(response, mime, None)
    }
    pub fn Sse(response: &str) -> Result<Self, Box<dyn StdError>> {
        Self::WithMime(response, "text/event-stream", None)
    }
    #[allow(dead_code)] // Exercised in administration-specific fixtures.
    pub fn Status(response: &str, status: &'static str) -> Result<Self, Box<dyn StdError>> {
        Self::WithMime(response, "application/json", Some(status))
    }
    fn WithMime(
        response: &str,
        mime: &'static str,
        status: Option<&'static str>,
    ) -> Result<Self, Box<dyn StdError>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let response = response.to_owned();
        let worker = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(error) => return Err(error.to_string()),
                }
            };
            let record = ReadRequest(&mut stream)?;
            stream
                .set_write_timeout(Some(Duration::from_secs(5)))
                .map_err(|error| error.to_string())?;
            let status = status.unwrap_or(if response.is_empty() {
                "204 No Content"
            } else {
                "200 OK"
            });
            write!(stream,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nRetry-After: 0\r\nX-Request-ID: fixture\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",response.len()).map_err(|error|error.to_string())?;
            stream
                .write_all(response.as_bytes())
                .map_err(|error| error.to_string())?;
            stream.flush().map_err(|error| error.to_string())?;
            Ok(record)
        });
        Ok(Self {
            url: format!("http://{address}/v1"),
            worker,
        })
    }
    #[allow(dead_code)]
    pub fn BaseUrl(&self) -> &str {
        &self.url
    }
    pub fn Client(&self) -> Result<Client, Error> {
        self.ClientWith(Config::New("fixture")?)
    }
    pub fn ClientWith(&self, config: Config) -> Result<Client, Error> {
        Client::New(config.WithBaseUrl(&self.url)?.WithMaxRetries(0)?)
    }
    pub fn Finish(self) -> Result<Recorded, Box<dyn StdError>> {
        self.worker
            .join()
            .map_err(|_| "Fixture worker panicked")?
            .map_err(Into::into)
    }
}

pub fn CheckWire(
    record: Recorded,
    method: &str,
    path: &str,
    query: Vec<(String, String)>,
    body: Value,
    beta: Option<String>,
) -> TestResult {
    CheckWireMode(
        record,
        method,
        path,
        query,
        body,
        beta,
        ("application/json", false),
    )
}
pub fn CheckEventWire(
    record: Recorded,
    method: &str,
    path: &str,
    query: Vec<(String, String)>,
    body: Value,
    beta: Option<String>,
) -> TestResult {
    CheckWireMode(
        record,
        method,
        path,
        query,
        body,
        beta,
        ("text/event-stream", false),
    )
}
#[allow(dead_code)] // Used by the extended transport-specific integration fixtures.
pub fn CheckAdvancedWire(
    record: Recorded,
    method: &str,
    path: &str,
    query: Vec<(String, String)>,
    body: Value,
    beta: Option<String>,
    mode: (&str, Option<String>),
) -> TestResult {
    let (accept, idempotency) = mode;
    assert_eq!(record.headers.get("idempotency-key"), idempotency.as_ref());
    CheckWireMode(record, method, path, query, body, beta, (accept, false))
}
fn CheckWireMode(
    record: Recorded,
    method: &str,
    path: &str,
    query: Vec<(String, String)>,
    body: Value,
    beta: Option<String>,
    mode: (&str, bool),
) -> TestResult {
    let (accept, numeric_literals) = mode;
    let url = reqwest::Url::parse(&format!("http://fixture{}", record.target))?;
    assert_eq!(record.method, method);
    assert_eq!(url.path(), path);
    assert_eq!(url.query_pairs().into_owned().collect::<Vec<_>>(), query);
    assert_eq!(
        record.headers.get("authorization").map(String::as_str),
        Some("Bearer fixture")
    );
    assert_eq!(
        record.headers.get("accept").map(String::as_str),
        Some(accept)
    );
    assert_eq!(record.headers.get("openai-beta"), beta.as_ref());
    assert_eq!(
        record.headers.get("x-stainless-lang").map(String::as_str),
        Some("rust")
    );
    if body.is_null() {
        assert!(record.body.is_empty());
    } else {
        let actual = serde_json::from_slice::<Value>(&record.body)?;
        if numeric_literals {
            assert!(
                PinnedWireEqual(&actual, &body),
                "Source literal JSON mismatch: {actual:?} vs {body:?}"
            );
        } else {
            assert_eq!(actual, body);
        }
    }
    Ok(())
}

#[allow(dead_code)] // Pinned literal source matrix only.
pub fn CheckPinnedWire(
    record: Recorded,
    method: &str,
    path: &str,
    query: Vec<(String, String)>,
    body: Value,
    beta: Option<String>,
    mode: (&str, Option<String>),
) -> TestResult {
    let (accept, idempotency) = mode;
    assert_eq!(record.headers.get("idempotency-key"), idempotency.as_ref());
    CheckWireMode(record, method, path, query, body, beta, (accept, true))
}

// JSON numbers 1 and 1.0 are the same mathematical value. Never compare
// two distinct integers via f64 or equate rounded integers outside IEEE safe range.
pub fn PinnedWireEqual(a: &Value, b: &Value) -> bool {
    if a == b {
        return true;
    }
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, x)| b.get(key).is_some_and(|y| PinnedWireEqual(x, y)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| PinnedWireEqual(x, y))
        }
        (Value::Number(a), Value::Number(b)) => {
            let (integer, float) = if a.is_f64() && !b.is_f64() {
                (b, a)
            } else if b.is_f64() && !a.is_f64() {
                (a, b)
            } else {
                return false;
            };
            let exact = integer
                .as_i64()
                .map(i128::from)
                .or_else(|| integer.as_u64().map(i128::from));
            exact.is_some_and(|n| {
                n.unsigned_abs() <= 9_007_199_254_740_992 && float.as_f64() == Some(n as f64)
            })
        }
        _ => false,
    }
}

pub fn CheckDecoded(actual: Value, expected: Value) -> TestResult {
    fn subset(actual: &Value, expected: &Value) -> bool {
        match expected {
            Value::Object(map) => actual.as_object().is_some_and(|value| {
                map.iter()
                    .all(|(k, e)| value.get(k).is_some_and(|a| subset(a, e)))
            }),
            Value::Array(items) => actual.as_array().is_some_and(|a| {
                a.len() == items.len() && a.iter().zip(items).all(|(a, e)| subset(a, e))
            }),
            _ => actual == expected,
        }
    }
    assert!(
        subset(&actual, &expected),
        "typed projection lost an expected wire field"
    );
    Ok(())
}
