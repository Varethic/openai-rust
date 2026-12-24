use base64::{Engine, engine::general_purpose::STANDARD};
use openai::Webhook::{WebhookError, WebhookVerifier};
use openai::{Client, Config};
use ring::hmac;
type TestResult = Result<(), Box<dyn std::error::Error>>;
const NOW: i128 = 1_750_000_000;
const PAYLOAD: &str = "{\"synthetic\": \"caf\u{00e9}\"}";
const ID: &str = "evt_synthetic";
const SECRET: &str = "synthetic-webhook-secret";
const FIXED: &str = "qzuLCtHIXTcfJr8yxIcKC07cOqyNSgdmZRut6AFa+RA=";
fn Signature(payload: &[u8], timestamp: &str, secret: &[u8]) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret);
    let mut mac = hmac::Context::with_key(&key);
    mac.update(ID.as_bytes());
    mac.update(b".");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(payload);
    STANDARD.encode(mac.sign().as_ref())
}
fn Headers<'a>(timestamp: &'a str, signature: &'a str) -> [(&'a str, &'a str); 3] {
    [
        ("WEBHOOK-ID", ID),
        ("WEBHOOK-TIMESTAMP", timestamp),
        ("WEBHOOK-SIGNATURE", signature),
    ]
}
fn ClientFixture() -> Result<Client, openai::Error> {
    Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)
}

#[test]
fn SignatureFormsAndSecretEncodings() -> TestResult {
    assert_eq!(
        Signature(PAYLOAD.as_bytes(), "1750000000", SECRET.as_bytes()),
        FIXED
    );
    let client = ClientFixture()?;
    let resource = client.Webhooks();
    let prefixed = format!("whsec_{}", STANDARD.encode(SECRET.as_bytes()));
    for secret in [SECRET, prefixed.as_str()] {
        let owned = PAYLOAD.as_bytes().to_vec();
        for payload in [PAYLOAD.as_bytes(), owned.as_slice()] {
            for signature in [
                format!("v1,{FIXED}"),
                FIXED.to_owned(),
                format!("v1,invalid\t{FIXED} v1,also-invalid"),
            ] {
                let headers = Headers("1750000000", &signature);
                WebhookVerifier::New(secret)?.VerifySignatureAt(payload, &headers, NOW, 300)?;
                resource.VerifySignatureAt(payload, &headers, Some(secret), NOW, 300)?;
            }
        }
    }
    Ok(())
}
#[test]
fn ReplayWindowAndOriginalTimestampText() -> TestResult {
    let resource = ClientFixture()?;
    let resource = resource.Webhooks();
    for (delta, tolerance, error) in [
        (0, 0, None),
        (-300, 300, None),
        (300, 300, None),
        (-301, 300, Some(WebhookError::TooOld)),
        (301, 300, Some(WebhookError::TooNew)),
        (-1, 0, Some(WebhookError::TooOld)),
        (1, 0, Some(WebhookError::TooNew)),
        (0, -1, Some(WebhookError::TooOld)),
    ] {
        let stamp = (NOW + delta).to_string();
        let signature = Signature(PAYLOAD.as_bytes(), &stamp, SECRET.as_bytes());
        assert_eq!(
            resource.VerifySignatureAt(
                PAYLOAD.as_bytes(),
                &Headers(&stamp, &signature),
                Some(SECRET),
                NOW,
                tolerance
            ),
            error.map_or(Ok(()), Err)
        );
    }
    for stamp in ["01750000000", "+1750000000", " 1750000000 "] {
        let signature = Signature(PAYLOAD.as_bytes(), stamp, SECRET.as_bytes());
        resource.VerifySignatureAt(
            PAYLOAD.as_bytes(),
            &Headers(stamp, &signature),
            Some(SECRET),
            NOW,
            300,
        )?;
    }
    Ok(())
}
#[test]
fn RequiredHeaderOrderAndInvalidTimestamp() -> TestResult {
    let v = WebhookVerifier::New(SECRET)?;
    for (headers, name) in [
        (&[][..], "webhook-signature"),
        (&[("webhook-signature", "invalid")][..], "webhook-timestamp"),
        (
            &[
                ("webhook-signature", "invalid"),
                ("webhook-timestamp", "1750000000"),
            ][..],
            "webhook-id",
        ),
    ] {
        assert_eq!(
            v.VerifySignatureAt(PAYLOAD.as_bytes(), headers, NOW, 300),
            Err(WebhookError::MissingHeader(name))
        );
    }
    for timestamp in ["", "not-a-timestamp", "1.5"] {
        let signature = Signature(PAYLOAD.as_bytes(), timestamp, SECRET.as_bytes());
        assert_eq!(
            v.VerifySignatureAt(
                PAYLOAD.as_bytes(),
                &Headers(timestamp, &signature),
                NOW,
                300
            ),
            Err(WebhookError::InvalidTimestamp)
        );
    }
    let mut duplicate = Headers("1750000000", FIXED).to_vec();
    duplicate.push(("webhook-signature", "invalid"));
    assert_eq!(
        v.VerifySignatureAt(PAYLOAD.as_bytes(), &duplicate, NOW, 300),
        Err(WebhookError::DuplicateHeader("webhook-signature"))
    );
    Ok(())
}
#[test]
fn SecretPrecedenceInvalidUtf8AndErrorRedaction() -> TestResult {
    let prefixed = format!("whsec_{}", STANDARD.encode(SECRET.as_bytes()));
    let client = Client::New(
        Config::New("fixture")?
            .WithWebhookSecret(&prefixed)?
            .WithBaseUrl("http://127.0.0.1:1/v1")?,
    )?;
    let resource = client.Webhooks();
    resource.VerifySignatureAt(
        PAYLOAD.as_bytes(),
        &Headers("1750000000", FIXED),
        None,
        NOW,
        300,
    )?;
    for secret in ["", "whsec_", "whsec_!!!", "whsec_a"] {
        assert_eq!(
            resource.VerifySignatureAt(
                PAYLOAD.as_bytes(),
                &Headers("1750000000", FIXED),
                Some(secret),
                NOW,
                300
            ),
            Err(WebhookError::InvalidSecret)
        );
    }
    let missing = ClientFixture()?;
    assert_eq!(
        missing
            .Webhooks()
            .VerifySignatureAt(PAYLOAD.as_bytes(), &[], None, NOW, 300),
        Err(WebhookError::MissingSecret)
    );
    for payload in [&[0xff][..], &[0xc3][..]] {
        assert_eq!(
            resource.VerifySignatureAt(payload, &Headers("1750000000", FIXED), None, NOW, 300),
            Err(WebhookError::InvalidUtf8)
        );
    }
    let error = resource
        .VerifySignatureAt(
            PAYLOAD.as_bytes(),
            &Headers("1750000000", "v1,invalid"),
            None,
            NOW,
            300,
        )
        .unwrap_err();
    assert_eq!(error, WebhookError::Mismatch);
    let display = format!("{error} {error:?} {client:?}");
    assert!(!display.contains(SECRET));
    assert!(!display.contains(PAYLOAD));
    assert!(!display.contains("v1,invalid"));
    assert!(!display.contains(&prefixed));
    Ok(())
}
#[test]
fn BigUtf8AndMultipleCandidateComparison() -> TestResult {
    let v = WebhookVerifier::New(SECRET)?;
    let text = format!("a{}", "\u{00e9}".repeat(2 * 1024 * 1024));
    let sign = Signature(text.as_bytes(), "1750000000", SECRET.as_bytes());
    v.VerifySignatureAt(text.as_bytes(), &Headers("1750000000", &sign), NOW, 300)?;
    for mismatch in ["", "v1,invalid", "invalid v1,also-invalid"] {
        assert!(!v.SignatureMatchesAt(
            PAYLOAD.as_bytes(),
            &Headers("1750000000", mismatch),
            NOW,
            300
        )?);
    }
    assert_eq!(
        v.VerifySignatureAt(
            PAYLOAD.as_bytes(),
            &Headers("1750000000", "v1,\u{00e9}"),
            NOW,
            300
        ),
        Err(WebhookError::NonAsciiSignature)
    );
    let multiple = format!("v1,invalid v1,{FIXED} v1,unused");
    v.VerifySignatureAt(
        PAYLOAD.as_bytes(),
        &Headers("1750000000", &multiple),
        NOW,
        300,
    )?;
    Ok(())
}
#[test]
fn VerifiedEnvelopeAndUnknownRawDecode() -> TestResult {
    let v = WebhookVerifier::New(SECRET)?;
    let payload=br#"{"id":"evt_fixture","created_at":1,"type":"response.completed","data":{"id":"resp_fixture"},"object":"event"}"#;
    let sig = Signature(payload, "1750000000", SECRET.as_bytes());
    let typed = v.UnwrapAt(payload, &Headers("1750000000", &sig), NOW)?;
    assert!(matches!(
        typed,
        openai::WebhookTypes::UnwrapWebhookEvent::ResponseCompleted(_)
    ));
    let unknown = br#"{"type":"not-yet-modeled","data":{}}"#;
    let sig = Signature(unknown, "1750000000", SECRET.as_bytes());
    assert_eq!(
        v.UnwrapRawAt(unknown, &Headers("1750000000", &sig), NOW)?["type"],
        "not-yet-modeled"
    );
    assert!(matches!(
        v.UnwrapAt(unknown, &Headers("1750000000", &sig), NOW),
        Err(WebhookError::InvalidPayload)
    ));
    assert!(matches!(
        v.UnwrapAt(payload, &Headers("1750000000", "bad"), NOW),
        Err(WebhookError::Mismatch)
    ));
    Ok(())
}
