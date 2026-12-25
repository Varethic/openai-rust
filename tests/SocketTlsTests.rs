use futures_util::{SinkExt, StreamExt};
use openai::Socket::{SocketOptions, SocketTarget};
use openai::{Client, Config, Error};
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair},
};
use rustls::{
    ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::{
    net::TcpListener,
    time::{Duration, timeout},
};
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::{
    accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
    },
};
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn Der(tag: u8, parts: &[&[u8]]) -> Vec<u8> {
    let count: usize = parts.iter().map(|part| part.len()).sum();
    let mut out = vec![tag];
    if count < 128 {
        out.push(count as u8);
    } else {
        let bytes = count.to_be_bytes();
        let first = bytes
            .iter()
            .position(|n| *n != 0)
            .expect("nonzero fixture length");
        let len = &bytes[first..];
        out.push(0x80 | len.len() as u8);
        out.extend_from_slice(len);
    }
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}
fn Seq(parts: &[&[u8]]) -> Vec<u8> {
    Der(0x30, parts)
}
fn Oid(bytes: &[u8]) -> Vec<u8> {
    Der(0x06, &[bytes])
}
fn Name(value: &str) -> Vec<u8> {
    Seq(&[&Der(
        0x31,
        &[&Seq(&[
            &Oid(&[0x55, 0x04, 0x03]),
            &Der(0x0c, &[value.as_bytes()]),
        ])],
    )])
}
fn Algorithm() -> Vec<u8> {
    Seq(&[&Oid(&[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02])])
}
fn Extension(oid: &[u8], critical: bool, data: &[u8]) -> Vec<u8> {
    let id = Oid(oid);
    let wrapped = Der(0x04, &[data]);
    if critical {
        Seq(&[&id, &Der(0x01, &[&[0xff]]), &wrapped])
    } else {
        Seq(&[&id, &wrapped])
    }
}

// Keys are generated in test process memory and are never committed or installed in the OS trust store.
fn Certificate(
    subject: &str,
    issuer: &str,
    key: &EcdsaKeyPair,
    signer: &EcdsaKeyPair,
    ca: bool,
    random: &SystemRandom,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let algorithm = Algorithm();
    let pubAlgorithm = Seq(&[
        &Oid(&[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01]),
        &Oid(&[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07]),
    ]);
    let public = Seq(&[
        &pubAlgorithm,
        &Der(0x03, &[&[0], key.public_key().as_ref()]),
    ]);
    let validity = Seq(&[
        &Der(0x17, &[b"200101000000Z"]),
        &Der(0x17, &[b"490101000000Z"]),
    ]);
    let basic = Extension(
        &[0x55, 0x1d, 0x13],
        true,
        &if ca {
            Seq(&[&Der(0x01, &[&[0xff]])])
        } else {
            Seq(&[])
        },
    );
    let usage = Extension(
        &[0x55, 0x1d, 0x0f],
        true,
        &Der(0x03, &[if ca { &[1, 0x06] } else { &[7, 0x80] }]),
    );
    let extensions = if ca {
        Seq(&[&basic, &usage])
    } else {
        let names = Extension(
            &[0x55, 0x1d, 0x11],
            false,
            &Seq(&[&Der(0x82, &[b"localhost"])]),
        );
        let extended = Extension(
            &[0x55, 0x1d, 0x25],
            false,
            &Seq(&[&Oid(&[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01])]),
        );
        Seq(&[&basic, &usage, &names, &extended])
    };
    let serial = if ca { 1 } else { 2 };
    let tbs = Seq(&[
        &Der(0xa0, &[&Der(0x02, &[&[2]])]),
        &Der(0x02, &[&[serial]]),
        &algorithm,
        &Name(issuer),
        &validity,
        &Name(subject),
        &public,
        &Der(0xa3, &[&extensions]),
    ]);
    let signature = signer
        .sign(random, &tbs)
        .map_err(|_| "Synthetic certificate signing failed")?;
    Ok(Seq(&[
        &tbs,
        &algorithm,
        &Der(0x03, &[&[0], signature.as_ref()]),
    ]))
}
fn MakeServer() -> Result<(Vec<u8>, Arc<ServerConfig>), Box<dyn std::error::Error>> {
    let random = SystemRandom::new();
    let caDoc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &random)
        .map_err(|_| "Synthetic CA generation failed")?;
    let ca = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, caDoc.as_ref(), &random)
        .map_err(|_| "Synthetic CA key failed")?;
    let leafDoc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &random)
        .map_err(|_| "Synthetic leaf generation failed")?;
    let leaf = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, leafDoc.as_ref(), &random)
        .map_err(|_| "Synthetic leaf key failed")?;
    let root = Certificate(
        "Synthetic SDK Root",
        "Synthetic SDK Root",
        &ca,
        &ca,
        true,
        &random,
    )?;
    let leafCert = Certificate(
        "localhost",
        "Synthetic SDK Root",
        &leaf,
        &ca,
        false,
        &random,
    )?;
    let config = ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_safe_default_protocol_versions()?
    .with_no_client_auth()
    .with_single_cert(
        vec![
            CertificateDer::from(leafCert),
            CertificateDer::from(root.clone()),
        ],
        PrivateKeyDer::from(PrivatePkcs8KeyDer::from(leafDoc.as_ref().to_vec())),
    )?;
    Ok((root, Arc::new(config)))
}

#[tokio::test]
async fn ExplicitTrustedRootValidatesHostnameAndRealSocketWire() -> TestResult {
    let (root, server) = MakeServer()?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let addr = listener.local_addr()?;
    let task = tokio::spawn(async move {
        let (tcp, _) = timeout(Duration::from_secs(5), listener.accept())
            .await
            .map_err(|_| "TLS accept timeout")?
            .map_err(|_| "TLS accept failed")?;
        let tls = timeout(
            Duration::from_secs(5),
            TlsAcceptor::from(server).accept(tcp),
        )
        .await
        .map_err(|_| "TLS handshake timeout")?
        .map_err(|_| "TLS handshake refused")?;
        let mut stream = accept_hdr_async(tls, |req: &Request, res: Response| {
            assert_eq!(req.uri().path(), "/v1/responses");
            assert_eq!(
                req.headers()
                    .get("authorization")
                    .and_then(|x| x.to_str().ok()),
                Some("Bearer synthetic-fixture")
            );
            Ok(res)
        })
        .await
        .map_err(|_| "WSS handshake failed")?;
        stream
            .send(Message::Text(r#"{"type":"fixture.ready"}"#.into()))
            .await
            .map_err(|_| "WSS fixture send failed")?;
        let close = timeout(Duration::from_secs(5), stream.next())
            .await
            .map_err(|_| "WSS close timeout")?
            .ok_or("WSS close missing")?
            .map_err(|_| "WSS close failed")?;
        if !matches!(close, Message::Close(_)) {
            return Err("WSS expected close");
        }
        Ok::<(), &'static str>(())
    });
    let client = Client::New(
        Config::New("synthetic-fixture")?
            .WithBaseUrl(&format!("https://localhost:{}/v1", addr.port()))?,
    )?;
    let options = SocketOptions::New()
        .WithTrustedRootDer(&root)?
        .WithTimeout(Duration::from_secs(5))?;
    let mut stream = client
        .ConnectSocket(SocketTarget::Responses, options)
        .await?;
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"type":"fixture.ready"}))
    );
    stream.Close().await?;
    task.await??;
    Ok(())
}

#[tokio::test]
async fn UntrustedRootAndWrongHostnameRefuseBeforeCredentialWire() -> TestResult {
    for trustWrongHost in [false, true] {
        let (root, server) = MakeServer()?;
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let addr = listener.local_addr()?;
        let accepted = Arc::new(AtomicUsize::new(0));
        let count = accepted.clone();
        let task = tokio::spawn(async move {
            let (tcp, _) = timeout(Duration::from_secs(5), listener.accept())
                .await
                .map_err(|_| "TLS accept timeout")?
                .map_err(|_| "TLS accept failed")?;
            count.fetch_add(1, Ordering::SeqCst);
            let result = timeout(
                Duration::from_secs(5),
                TlsAcceptor::from(server).accept(tcp),
            )
            .await
            .map_err(|_| "TLS handshake timeout")?;
            if result.is_ok() {
                return Err("Unexpected authenticated TLS connection");
            }
            if timeout(Duration::from_millis(200), listener.accept())
                .await
                .is_ok()
            {
                return Err("Unexpected insecure fallback/replay");
            }
            Ok::<(), &'static str>(())
        });
        let host = if trustWrongHost {
            "127.0.0.1"
        } else {
            "localhost"
        };
        let client = Client::New(
            Config::New("synthetic-fixture")?
                .WithBaseUrl(&format!("https://{host}:{}/v1", addr.port()))?,
        )?;
        let options = SocketOptions::New().WithTimeout(Duration::from_secs(5))?;
        let options = if trustWrongHost {
            options.WithTrustedRootDer(&root)?
        } else {
            options
        };
        assert!(
            client
                .ConnectSocket(SocketTarget::Responses, options)
                .await
                .is_err()
        );
        task.await??;
        assert_eq!(accepted.load(Ordering::SeqCst), 1);
    }
    Ok(())
}

#[tokio::test]
async fn ExplicitSocketTrustIsBoundedAndRefusesPlainTransport() -> TestResult {
    assert!(SocketOptions::New().WithTrustedRootDer(&[]).is_err());
    assert!(SocketOptions::New().WithTrustedRootDer(&[1, 2, 3]).is_err());
    assert!(
        SocketOptions::New()
            .WithTrustedRootDer(&vec![0; 65_537])
            .is_err()
    );
    let (root, _) = MakeServer()?;
    let mut options = SocketOptions::New();
    for _ in 0..16 {
        options = options.WithTrustedRootDer(&root)?;
    }
    assert!(options.clone().WithTrustedRootDer(&root).is_err());
    let client =
        Client::New(Config::New("synthetic-fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    match client.ConnectSocket(SocketTarget::Responses, options).await {
        Err(Error::InvalidRequest(message)) => {
            assert_eq!(message, "Explicit socket trust requires WSS")
        }
        _ => panic!("Expected predispatch WSS-only rejection"),
    }
    Ok(())
}
