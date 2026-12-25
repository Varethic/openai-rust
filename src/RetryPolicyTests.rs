use super::*;
use serde_json::Value;
use std::time::UNIX_EPOCH;

fn Cases() -> Value {
    serde_json::from_str(include_str!("../tests/fixtures/RetryPolicyCases.json")).unwrap()
}
fn Headers(value: &Value) -> Result<HeaderMap, reqwest::header::InvalidHeaderValue> {
    let mut headers = HeaderMap::new();
    for (key, value) in value.as_object().unwrap() {
        let name = reqwest::header::HeaderName::from_bytes(key.as_bytes()).unwrap();
        headers.insert(
            name,
            HeaderValue::from_bytes(value.as_str().unwrap().as_bytes())?,
        );
    }
    Ok(headers)
}

#[test]
fn PinnedRetryAfterOverflowMatrix() {
    let all = Cases();
    let now = UNIX_EPOCH + Duration::from_secs(all["overflowNowSeconds"].as_u64().unwrap());
    let mut native = 0;
    let mut refusedWire = 0;
    for case in all["cases"].as_array().unwrap() {
        let status = StatusCode::from_u16(case[0].as_u64().unwrap().try_into().unwrap()).unwrap();
        let Ok(headers) = Headers(&case[1]) else {
            assert_eq!(case[1]["retry-after"], "45\u{000c}");
            refusedWire += 1;
            continue;
        };
        let expected = case[2].as_f64();
        let actual = Plan(status, &headers, 0, now, 0.0);
        match (actual, expected) {
            (Advice::Stop(_), None) => {}
            (Advice::Wait { duration, .. }, Some(seconds)) => {
                assert_eq!(duration, Duration::from_secs_f64(seconds), "{case}")
            }
            (other, expected) => panic!("Pinned hint {case}: {other:?} vs {expected:?}"),
        }
        native += 1;
    }
    assert_eq!((native, refusedWire), (47, 1));
}
#[test]
fn PinnedRetryAfterCalculationAndAdmission() {
    let all = Cases();
    let now = UNIX_EPOCH + Duration::from_secs(all["clientNowSeconds"].as_u64().unwrap());
    for case in all["calculation"].as_array().unwrap() {
        let attempt: u32 = (3 - case[0].as_i64().unwrap()).try_into().unwrap();
        let headers = Headers(&serde_json::json!({"retry-after":case[1]})).unwrap();
        let (actual, _) = Suggested(RetryHint(&headers, now), attempt, 0.0);
        assert_eq!(
            actual,
            Duration::from_secs_f64(case[2].as_f64().unwrap()),
            "{case}"
        );
    }
    for case in all["admission"].as_array().unwrap() {
        let headers = Headers(&case[0]).unwrap();
        assert_eq!(
            matches!(
                Plan(StatusCode::TOO_MANY_REQUESTS, &headers, 0, now, 0.0),
                Advice::Wait { .. }
            ),
            case[1].as_bool().unwrap(),
            "{case}"
        );
    }
}
#[test]
fn ExplicitStopAndLongHintNeverBecomeShortBackoff() {
    let now = SystemTime::now();
    for headers in [
        serde_json::json!({"x-should-retry":"false","retry-after":"2"}),
        serde_json::json!({"x-should-retry":"true","retry-after":"121"}),
        serde_json::json!({"retry-after-ms":"1e999","retry-after":"0"}),
        serde_json::json!({"retry-after":"\u{0967}\u{0968}\u{0967}"}),
    ] {
        assert!(matches!(
            Plan(
                StatusCode::TOO_MANY_REQUESTS,
                &Headers(&headers).unwrap(),
                0,
                now,
                0.0,
            ),
            Advice::Stop(_)
        ));
    }
    for (attempt, expected) in [
        (0, 0.5),
        (1, 1.0),
        (2, 2.0),
        (3, 4.0),
        (4, 8.0),
        (1000, 8.0),
    ] {
        assert_eq!(
            ConnectionDelay(attempt, 0.0),
            Duration::from_secs_f64(expected)
        );
        assert_eq!(
            ConnectionDelay(attempt, 1.0),
            Duration::from_secs_f64(expected * 0.75)
        );
    }
}
