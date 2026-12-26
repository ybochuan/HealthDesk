use super::grants::{decide, test_request, Purpose};
use super::error_codes as ec;

#[test]
fn default_shared_mode_rejects_even_valid_old_public_weather_grant() {
    let (s, r) = test_request(Purpose::WeatherQuery);
    assert_eq!(decide(&s, &r).err(), Some(ec::AI_PERMISSION_DENIED));
}

#[test]
fn default_shared_mode_rejects_even_confirmed_old_keyed_weather_grant() {
    let (s, r) = test_request(Purpose::WeatherCredentialedQuery);
    assert_eq!(decide(&s, &r).err(), Some(ec::AI_PERMISSION_DENIED));
}

#[test]
fn legitimate_local_weather_location_and_ai_policy_remain_independent() {
    for purpose in [Purpose::WeatherLocation, Purpose::WeatherAlertNotification, Purpose::AiModelTest, Purpose::AiAnalysis] {
        let (s, r) = test_request(purpose);
        assert!(decide(&s, &r).is_ok());
    }
}

use super::{
    grants::{check_stamp, test_request_for, PolicySnapshot, RequestStamp},
    jobs::{Job, JobIssuer},
    weather_access::{legacy_fixture_scope, require_legacy_credential_scope},
};
use std::time::Instant;

fn job_with_grant(purpose: Purpose) -> (Job, PolicySnapshot, RequestStamp) {
    let mut job=JobIssuer::new().unwrap().create(purpose,Instant::now()).unwrap();
    let (snapshot,stamp)=test_request_for(purpose,job.id());
    job.authorize(decide(&snapshot,&stamp).unwrap(),&snapshot).unwrap();
    (job,snapshot,stamp)
}
#[test]
fn retiring_compatibility_scope_rejects_old_grant_dispatch_and_key_permits() {
    let fixture=legacy_fixture_scope();
    let (s,r)=test_request(Purpose::WeatherQuery);
    let g=decide(&s,&r).unwrap();
    let (mut job,p,stamp)=job_with_grant(Purpose::WeatherQuery);
    let dispatch=job.dispatch(&p,&stamp).unwrap();
    let (mut key_job,kp,ks)=job_with_grant(Purpose::WeatherCredentialedQuery);
    let (_,permit)=key_job.dispatch(&kp,&ks).unwrap().test_weather_permit(&ks).unwrap();
    let (mut pending_job,pp,ps)=job_with_grant(Purpose::WeatherCredentialedQuery);
    let (_,pending)=pending_job.dispatch(&pp,&ps).unwrap().consume_weather_for(&ps).unwrap();
    let (mut delivery_job, dp, ds) = job_with_grant(Purpose::WeatherQuery);
    let attempt = delivery_job.dispatch(&dp,&ds).unwrap().consume_for(&ds).unwrap();
    delivery_job.begin_validation(attempt,&dp).unwrap();
    drop(fixture);
    assert!(check_stamp(&g,&s).is_err());
    assert!(g.verify_request(&r).is_err());
    assert!(dispatch.consume_for(&stamp).is_err());
    assert!(permit.consume_for(&ks).is_err());
    assert!(pending.after_connect(&ps).is_err());
    assert!(delivery_job.publish(attempt,Ok(17),&dp).is_err());
}

#[test]
fn fixture_control_is_thread_local_nested_and_never_enables_another_scope() {
    assert!(!crate::legacy_weather_access_available());
    let outer=legacy_fixture_scope();
    assert!(crate::legacy_weather_access_available());
    let inner=legacy_fixture_scope();
    assert!(crate::legacy_weather_access_available());
    assert!(!std::thread::spawn(crate::legacy_weather_access_available).join().unwrap());
    drop(inner);
    assert!(crate::legacy_weather_access_available());
    drop(outer);
    assert!(!crate::legacy_weather_access_available());
}

#[test]
fn both_reserved_credential_services_closed_without_blocking_ordinary_ai_scope() {
    for service in [u128::from_be_bytes(*b"weather-qw-v1   "),u128::from_be_bytes(*b"weather-api-v1  ")] {
        let id=format!("{service:032x}");
        assert_eq!(require_legacy_credential_scope(&id),Err(ec::INTERNAL_UNAVAILABLE));
        let _fixture=legacy_fixture_scope();
        assert!(require_legacy_credential_scope(&id).is_ok());
    }
    assert!(require_legacy_credential_scope("00000000000000000000000000000003").is_ok());
    let (mut job,s,stamp)=job_with_grant(Purpose::AiModelTest);
    assert!(job.dispatch(&s,&stamp).unwrap().consume_for(&stamp).is_ok());
}
