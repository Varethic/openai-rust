// Explicit source-shaped supplemental webhook signature checks; no external calls.
use base64::{Engine, engine::general_purpose::STANDARD};
use openai::{
    Client, Config,
    Webhook::{WebhookError, WebhookVerifier},
};
use ring::hmac;
type TestResult = Result<(), Box<dyn std::error::Error>>;
const NOW: i128 = 1750000000;
const PAYLOAD: &str = "{\"synthetic\": \"café\"}";
const ID: &str = "evt_synthetic";
const RawSecret: &str = "synthetic-webhook-secret";

fn Sign(payload: &[u8], timestamp: &str, key: &[u8]) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    let input = format!("{ID}.{timestamp}.");
    let mut mac = hmac::Context::with_key(&key);
    mac.update(input.as_bytes());
    mac.update(payload);
    STANDARD.encode(mac.sign().as_ref())
}
#[test]
fn PinnedWebhookSignatureHelperAllExactFormsAndSecretVariants() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let resource = client.Webhooks();
    let stamp = NOW.to_string();
    let typed = PAYLOAD.as_bytes().to_vec();
    let prefixed = format!("whsec_{}", STANDARD.encode(RawSecret.as_bytes()));
    for secret in [RawSecret, prefixed.as_str()] {
        for payload in [PAYLOAD.as_bytes(), &typed] {
            let signature = Sign(payload, &stamp, RawSecret.as_bytes());
            for form in [
                format!("v1,{signature}"),
                signature.clone(),
                format!("v1,invalid\t{signature} v1,also-invalid"),
            ] {
                let headers = [
                    ("WEBHOOK-ID", ID),
                    ("WEBHOOK-TIMESTAMP", stamp.as_str()),
                    ("WEBHOOK-SIGNATURE", form.as_str()),
                ];
                assert!(
                    WebhookVerifier::New(secret)?
                        .SignatureMatchesAt(payload, &headers, NOW, 300)?
                );
                resource.VerifySignatureAt(payload, &headers, Some(secret), NOW, 300)?;
            }
        }
    }
    Ok(())
}
#[test]
fn PinnedWebhookSignatureExactHeaderOrderAndDisplay() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let resource = client.Webhooks();
    let stamp = NOW.to_string();
    for (headers, missing) in [
        (&[][..], "webhook-signature"),
        (&[("webhook-signature", "invalid")][..], "webhook-timestamp"),
        (
            &[
                ("webhook-signature", "invalid"),
                ("webhook-timestamp", stamp.as_str()),
            ][..],
            "webhook-id",
        ),
    ] {
        let error = resource
            .VerifySignatureAt(PAYLOAD.as_bytes(), headers, Some(RawSecret), NOW, 300)
            .unwrap_err();
        assert_eq!(error, WebhookError::MissingHeader(missing));
        assert!(
            error
                .to_string()
                .contains(&format!("Could not find {missing} header"))
        );
    }
    Ok(())
}
#[test]
fn PinnedWebhookSignatureEmptyExplicitSecretNeverFallsBack() -> TestResult {
    let prefixed = format!("whsec_{}", STANDARD.encode(RawSecret.as_bytes()));
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithWebhookSecret(&prefixed)?,
    )?;
    let resource = client.Webhooks();
    let stamp = NOW.to_string();
    let signature = format!(
        "v1,{}",
        Sign(PAYLOAD.as_bytes(), &stamp, RawSecret.as_bytes())
    );
    let headers = [
        ("webhook-id", ID),
        ("webhook-timestamp", stamp.as_str()),
        ("webhook-signature", signature.as_str()),
    ];
    resource.VerifySignatureAt(PAYLOAD.as_bytes(), &headers, None, NOW, 300)?;
    let empty = format!("v1,{}", Sign(PAYLOAD.as_bytes(), &stamp, b""));
    let headers = [
        ("webhook-id", ID),
        ("webhook-timestamp", stamp.as_str()),
        ("webhook-signature", empty.as_str()),
    ];
    for secret in ["", "whsec_", "whsec_!!!"] {
        let error = resource
            .VerifySignatureAt(PAYLOAD.as_bytes(), &headers, Some(secret), NOW, 300)
            .unwrap_err();
        assert_eq!(error, WebhookError::InvalidSecret);
        assert!(
            error
                .to_string()
                .contains("webhook secret must not be empty")
        );
    }
    Ok(())
}
