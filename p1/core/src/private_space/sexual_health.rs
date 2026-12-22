//! B2 candidate payload only. No public session projection or IPC entry point.
use crate::{error_codes::INPUT_INVALID, Result};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub(super) const EVENT_BYTES: usize = 16 * 1024;

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Answer {
    Yes,
    No,
    Unknown,
    NotRecorded,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum TestState {
    NotTested,
    Pending,
    Unknown,
    Negative,
    Positive,
    Inconclusive,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Event {
    date: String,
    count: u16,
    duration_minutes: Option<u32>,
    category: Option<String>,
    anonymous_tag: Option<String>,
    protection: Answer,
    consent: Answer,
    discomfort: Answer,
    symptoms: Option<String>,
    test_state: TestState,
    tested_on: Option<String>,
    follow_up: Option<String>,
    medication_note: Option<String>,
    summary: Option<String>,
}

fn date(value: &str) -> Result<NaiveDate> {
    let parsed = NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| INPUT_INVALID)?;
    if value.len() != 10 || parsed.to_string() != value || value.starts_with("0000") {
        return Err(INPUT_INVALID);
    }
    Ok(parsed)
}

impl Event {
    fn seal_record(&self, key: &super::Key, record: &[u8; 16], revision: u64) -> Result<Vec<u8>> {
        let raw = zeroize::Zeroizing::new(serde_json::to_vec(self).map_err(|_| INPUT_INVALID)?);
        super::seal(key, &Self::context(record, revision), &raw)
    }

    fn context(record: &[u8; 16], revision: u64) -> Vec<u8> {
        [
            b"healthdesk/b2/event/v1".as_slice(),
            record,
            &revision.to_be_bytes(),
        ]
        .concat()
    }

    fn read_record(
        key: &super::Key,
        record: &[u8; 16],
        revision: u64,
        bytes: &[u8],
        today: NaiveDate,
    ) -> Result<Self> {
        let raw = super::unseal(key, &Self::context(record, revision), bytes)?;
        Self::decode(&raw, today)
    }

    // The caller supplies the native local day, never a client-provided cutoff.
    pub(super) fn decode(raw: &[u8], today: NaiveDate) -> Result<Self> {
        if raw.len() > EVENT_BYTES {
            return Err(INPUT_INVALID);
        }
        let event: Self = serde_json::from_slice(raw).map_err(|_| INPUT_INVALID)?;
        let start = date(&event.date)?;
        let tested = event.tested_on.as_deref().map(date).transpose()?;
        let follow = event.follow_up.as_deref().map(date).transpose()?;
        if start > today
            || event.count == 0
            || tested
                .is_some_and(|d| d < start || d > today || event.test_state == TestState::NotTested)
            || follow.is_some_and(|d| d < start)
        {
            return Err(INPUT_INVALID);
        }
        for (field, max) in [
            (&event.category, 64),
            (&event.anonymous_tag, 48),
            (&event.symptoms, 500),
            (&event.medication_note, 500),
            (&event.summary, 1000),
        ] {
            if field
                .as_ref()
                .is_some_and(|s| s.trim().is_empty() || s.chars().count() > max || s.contains('\0'))
            {
                return Err(INPUT_INVALID);
            }
        }
        Ok(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encrypted_round_trip_is_bound_to_record_and_revision() -> Result<()> {
        let key = zeroize::Zeroizing::new([7u8; 32]);
        let event = read(&sample())?;
        let id = [8u8; 16];
        let today = date("2024-03-01")?;
        let bytes = event.seal_record(&key, &id, 1)?;
        assert!(event == Event::read_record(&key, &id, 1, &bytes, today)?);
        assert!(Event::read_record(&key, &id, 2, &bytes, today).is_err());
        assert!(Event::read_record(&key, &[9; 16], 1, &bytes, today).is_err());
        Ok(())
    }
    use serde_json::{json, Value};
    #[test]
    fn payload_boundary_and_unicode_fields() {
        let mut v = sample();
        v["summary"] = json!("测".repeat(1000));
        v["symptoms"] = json!("🙂".repeat(500));
        v["medicationNote"] = json!("文".repeat(500));
        let mut raw = serde_json::to_vec(&v).unwrap();
        assert!(raw.len() > super::super::LIMIT && raw.len() < EVENT_BYTES);
        let today = date("2024-03-01").unwrap();
        raw.resize(EVENT_BYTES, b' ');
        assert!(Event::decode(&raw, today).is_ok());
        raw.push(b' ');
        assert!(Event::decode(&raw, today).is_err());
        v["summary"] = json!("测".repeat(1001));
        assert!(read(&v).is_err());
    }

    fn sample() -> Value {
        json!({"date":"2024-02-29","count":1,"anonymousTag":"Synthetic-A","protection":"unknown","consent":"notRecorded","discomfort":"no","testState":"notTested","summary":"  Synthetic\nrecord  "})
    }
    fn read(v: &Value) -> Result<Event> {
        Event::decode(&serde_json::to_vec(v).unwrap(), date("2024-03-01")?)
    }
    #[test]
    fn states_round_trip_without_inference() {
        for state in [
            "notTested",
            "pending",
            "unknown",
            "negative",
            "positive",
            "inconclusive",
        ] {
            let mut v = sample();
            v["testState"] = json!(state);
            let e = read(&v).unwrap();
            let saved = serde_json::to_value(&e).unwrap();
            assert_eq!(saved["testState"], state);
            assert_eq!(saved["summary"], v["summary"]);
            assert!(saved["durationMinutes"].is_null());
            assert!(read(&saved).unwrap() == e);
        }
    }
    #[test]
    fn reject_invalid_dates_implicit_results_and_extra_identity() {
        for (key, value) in [
            ("date", json!("2023-02-29")),
            ("date", json!("2024-03-02")),
            ("date", json!("2024-2-29")),
            ("testedOn", json!("2024-02-29")),
            ("followUp", json!("2024-02-28")),
            ("count", json!(0)),
            ("consent", json!(true)),
            ("testState", Value::Null),
            ("memberId", json!("other")),
            ("anonymousTag", json!("x".repeat(49))),
        ] {
            let mut v = sample();
            v[key] = value;
            assert!(matches!(read(&v), Err(INPUT_INVALID)));
        }
        let mut v = sample();
        v.as_object_mut().unwrap().remove("testState");
        assert!(read(&v).is_err());
    }
    #[test]
    fn pending_test_with_future_follow_up_keeps_explicit_zero() {
        let mut v = sample();
        v["testState"] = json!("pending");
        v["durationMinutes"] = json!(0);
        v["testedOn"] = json!("2024-03-01");
        v["followUp"] = json!("2024-04-01");
        assert_eq!(read(&v).unwrap().duration_minutes, Some(0));
        v["testedOn"] = json!("2024-03-02");
        assert!(read(&v).is_err());
    }
}
