use super::*;
use crate::{Change, Decision, LabRow, Session};
use serde_json::json;
use std::{fs, path::PathBuf};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn setup() -> Result<(Scratch, Accounts, Session)> {
    let dir = Scratch(std::env::temp_dir().join(format!("hd-p4-facts-{}", crate::id()?)));
    let mut accounts = Accounts::new(dir.0.clone())?;
    let f = accounts.authenticate("Synthetic account", "Synthetic password 123!", true)?;
    let s = accounts.enter(&f.token, &f.self_member_id)?;
    Ok((dir, accounts, s))
}
fn row(metric: &str, unit: &str, value: &str) -> LabRow {
    LabRow {
        page: 1,
        rect: [12, 23, 34, 45],
        metric: metric.into(),
        date: "2025-12-01".into(),
        value: value.into(),
        unit: unit.into(),
        context: "SECRET-purpose".into(),
        range: "SECRET-range".into(),
        flag: "SECRET-flag".into(),
        confidence: Some(0.9),
    }
}
fn report(a: &mut Accounts, t: &str, rows: &[LabRow]) -> Result<String> {
    Ok(a.current()?
        .import_pdf(
            t,
            "SECRET-source.pdf".into(),
            1,
            format!("%PDF-1.4\nSECRET-original{}\n%%EOF", crate::id()?).into_bytes(),
            rows.to_vec(),
            Default::default(),
        )?
        .id)
}
fn approve(a: &mut Accounts, t: &str, r: &str, i: usize, row: &LabRow, skip: bool) -> Result<()> {
    a.current()?.review(
        t,
        r,
        Decision {
            index: i,
            row: row.clone(),
            skip,
        },
    )?;
    Ok(())
}
fn pick(r: &str, i: usize, ver: usize) -> EvidenceRowRef {
    EvidenceRowRef {
        report_id: r.into(),
        index: i,
        expected_revision: ver,
    }
}
fn sel(rows: Vec<EvidenceRowRef>) -> EvidenceSelection {
    EvidenceSelection {
        scope: EvidenceScope::SingleReport,
        rows,
    }
}
#[test]
fn projected_payload_does_not_leak_unselected_or_free_text_and_aliases_rotate() -> Result<()> {
    let (_dir, mut a, s) = setup()?;
    let t = &s.token;
    let rows = [
        row("LDL-C", "mmol/L", "3.40"),
        row("SECRET-metric", "mmol/L", "9.5921"),
        row("ALT", "SECRET-unit", "8.1111"),
        row("TC", "mmol/L", "4.7079"),
    ];
    let r = report(&mut a, t, &rows)?;
    for (i, x) in rows.iter().enumerate() {
        approve(&mut a, t, &r, i, x, false)?;
    }
    let selection = sel(vec![pick(&r, 0, 1), pick(&r, 1, 1), pick(&r, 2, 1)]);
    let collected = a.collect_p4_evidence(t, &selection)?;
    let f = collected.freeze()?;
    let g = collected.freeze()?;
    let v = serde_json::to_value(&f.bundle).unwrap();
    let js = v.to_string();
    for forbidden in [
        "SECRET",
        &r,
        &s.profile,
        t,
        "9.5921",
        "8.1111",
        "4.7079",
        "rect",
        "page",
        "confidence",
        "context",
        "range",
        "flag",
        "revision",
        "reportId",
    ] {
        assert!(!js.contains(forbidden), "{forbidden}");
    }
    assert_eq!(v["facts"].as_array().unwrap().len(), 1);
    let only = &v["facts"][0];
    assert_eq!(only["metricCode"], "ldl-c");
    assert_eq!(only["value"], "3.40");
    assert_eq!(only["unit"], "mmol/L");
    assert_eq!(only["date"], "2025-12-01");
    assert_ne!(f.bundle.facts[0].evidence_id, g.bundle.facts[0].evidence_id);
    assert_ne!(
        f.bundle.sources[0].source_alias,
        g.bundle.sources[0].source_alias
    );
    assert_eq!(f.origins[0].report_id, r);
    assert_eq!(f.origins[0].rect, [12, 23, 34, 45]);
    assert_eq!(f.origins[0].revision, 1);
    assert_eq!(f.origins[0].evidence_id, f.bundle.facts[0].evidence_id);
    let omissions = serde_json::to_value(&f.omitted).unwrap();
    assert_eq!(
        omissions,
        json!([{"reason":"unsupportedMetric","count":1},{"reason":"unsupportedUnit","count":1}])
    );
    assert!(collected == a.collect_p4_evidence(t, &selection)?);
    Ok(())
}
#[test]
fn current_confirmed_only_revision_checked_and_member_bound() -> Result<()> {
    let (_dir, mut a, s) = setup()?;
    let t = &s.token;
    let x = row("LDL-C", "mmol/L", "3.40");
    let r = report(&mut a, t, &[x.clone(), x.clone()])?;
    let selection = sel(vec![pick(&r, 0, 1)]);
    assert!(a.collect_p4_evidence(t, &selection).is_err());
    approve(&mut a, t, &r, 1, &x, true)?;
    assert!(a
        .collect_p4_evidence(t, &sel(vec![pick(&r, 1, 1)]))
        .is_err());
    approve(&mut a, t, &r, 0, &x, false)?;
    a.current()?.revise(
        t,
        &r,
        Change {
            operation: crate::id()?,
            index: 0,
            expected: 1,
            action: "voidResult".into(),
            row: None,
            reason: "test".into(),
        },
    )?;
    assert!(a
        .collect_p4_evidence(t, &sel(vec![pick(&r, 0, 2)]))
        .is_err());
    a.current()?.revise(
        t,
        &r,
        Change {
            operation: crate::id()?,
            index: 0,
            expected: 2,
            action: "reinstate".into(),
            row: None,
            reason: "test".into(),
        },
    )?;
    assert!(a.collect_p4_evidence(t, &selection).is_err());
    let newest = sel(vec![pick(&r, 0, 3)]);
    assert!(a.collect_p4_evidence(t, &newest).is_ok());
    let menu = a.leave(t)?;
    let f = a.add_member(&menu.token, "Synthetic child", "child", "", "")?;
    let other = a.enter(&f.token, &f.members[1].id)?;
    assert!(a.collect_p4_evidence(t, &newest).is_err());
    assert!(a.collect_p4_evidence(&other.token, &newest).is_err());
    Ok(())
}
#[test]
fn comparative_request_stays_side_by_side_and_has_no_delta() -> Result<()> {
    let (_dir, mut a, s) = setup()?;
    let t = &s.token;
    let x = row("LDL-C", "mmol/L", "3.40");
    let y = row("低密度脂蛋白胆固醇", "mmol/L", "4.50");
    let r = report(&mut a, t, std::slice::from_ref(&x))?;
    let q = report(&mut a, t, std::slice::from_ref(&y))?;
    approve(&mut a, t, &r, 0, &x, false)?;
    approve(&mut a, t, &q, 0, &y, false)?;
    let v = EvidenceSelection {
        scope: EvidenceScope::CompareReports,
        rows: vec![pick(&q, 0, 1), pick(&r, 0, 1)],
    };
    let bag = a.collect_p4_evidence(t, &v)?.freeze()?.bundle;
    assert_eq!(bag.sources.len(), 2);
    assert_eq!(bag.facts.len(), 2);
    assert!(bag.comparisons.is_empty());
    assert_eq!(bag.facts[0].value, "4.50");
    assert_eq!(bag.facts[1].value, "3.40");
    assert_ne!(bag.facts[0].source_alias, bag.facts[1].source_alias);
    assert!(serde_json::to_value(&bag).unwrap().get("delta").is_none());
    for bad in [
        sel(vec![]),
        sel(vec![pick(&q, 0, 1), pick(&q, 0, 1)]),
        sel(vec![pick(&q, 0, 1), pick(&r, 0, 1)]),
        EvidenceSelection {
            scope: EvidenceScope::CompareReports,
            rows: vec![pick(&r, 0, 1)],
        },
        sel(vec![pick(&r, 0, 0)]),
    ] {
        assert!(a.collect_p4_evidence(t, &bad).is_err());
    }
    let bad = serde_json::from_value::<EvidenceSelection>(
        json!({"scope":"singleReport","rows":[{"reportId":r,"index":0,"expectedRevision":1,"memberId":"other"}]}),
    );
    assert!(bad.is_err());
    Ok(())
}

#[test]
fn known_zero_omission_gates_and_only_explicit_reports_are_read() -> Result<()> {
    let (_dir, mut a, s) = setup()?;
    let t = &s.token;
    let x = row("ALT", "U/L", "0.00");
    let y = row("ALT", "Other Unit", "0.00");
    let r = report(&mut a, t, std::slice::from_ref(&x))?;
    let q = report(&mut a, t, std::slice::from_ref(&y))?;
    approve(&mut a, t, &r, 0, &x, false)?;
    approve(&mut a, t, &q, 0, &y, false)?;
    let partial = EvidenceSelection {
        scope: EvidenceScope::CompareReports,
        rows: vec![pick(&r, 0, 1), pick(&q, 0, 1)],
    };
    let c = a.collect_p4_evidence(t, &partial)?;
    assert_eq!(c.omissions()[0].count, 1);
    let incomplete = c.freeze()?;
    assert!(!incomplete.can_confirm);
    assert_eq!(incomplete.bundle.facts.len(), 1);
    assert_eq!(incomplete.bundle.sources.len(), 1);
    assert_eq!(incomplete.omitted[0].count, 1);
    let empty = a
        .collect_p4_evidence(t, &sel(vec![pick(&q, 0, 1)]))?
        .freeze()?;
    assert!(!empty.can_confirm);
    assert!(empty.bundle.sources.is_empty() && empty.bundle.facts.is_empty());
    assert_eq!(empty.omitted[0].count, 1);
    // The report detail/PDF outside the selection is irrelevant; an enumerate-all
    // implementation would fail even on the first, intact report in this fixture.
    a.current()?
        .db(t)?
        .execute(
            "UPDATE reports SET metadata='invalid fixture' WHERE id=?",
            [&q],
        )
        .storage()?;
    let deadline_base = a.current()?.checked(t)?.last;
    let snap = a.collect_p4_evidence(t, &sel(vec![pick(&r, 0, 1)]))?;
    assert_eq!(a.current()?.checked(t)?.last, deadline_base);
    let f = snap.freeze()?;
    assert!(f.can_confirm);
    assert_eq!(f.bundle.facts[0].value, "0.00");
    assert!(a.collect_p4_evidence(t, &partial).is_err());
    let altered = LabRow {
        context: "updated, still not outbound".into(),
        ..x.clone()
    };
    a.current()?.revise(
        t,
        &r,
        Change {
            operation: crate::id()?,
            index: 0,
            expected: 1,
            action: "correct".into(),
            row: Some(altered),
            reason: "synthetic correction".into(),
        },
    )?;
    a.current()?.revise(
        t,
        &r,
        Change {
            operation: crate::id()?,
            index: 0,
            expected: 2,
            action: "correct".into(),
            row: Some(x),
            reason: "synthetic reversal".into(),
        },
    )?;
    let reverted = a.collect_p4_evidence(t, &sel(vec![pick(&r, 0, 3)]))?;
    assert_ne!(snap.native_fingerprint()?, reverted.native_fingerprint()?);
    assert_eq!(snap.native_fingerprint()?, snap.native_fingerprint()?);
    Ok(())
}
#[test]
fn disclosure_allowlist_names_and_units_stay_in_the_bundled_public_dictionary() {
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../medical-reference/catalog.json")).unwrap();
    let mut unique = std::collections::BTreeSet::new();
    for &(id, unit, names) in METRICS {
        let entry = catalog["indicators"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap();
        assert_eq!(entry["unit"], unit);
        assert!(unique.insert(id));
        for name in names {
            assert!(unique.insert(*name));
            assert!(
                entry["nameZh"] == *name
                    || entry["nameEn"] == *name
                    || entry["aliases"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|a| a == name),
                "{id} label {name}"
            );
        }
    }
}

#[test]
fn selection_wire_codec_rejects_excess_before_reading_its_value() {
    let row = json!({"reportId":"0".repeat(32),"index":0,"expectedRevision":1});
    let array = vec![row; MAX_SELECTED];
    let full = json!({"scope":"singleReport","rows":array});
    assert!(serde_json::from_value::<EvidenceSelection>(full.clone()).is_ok());
    let mut extra = full["rows"].as_array().unwrap().clone();
    extra.push(json!({"reportId":"x".repeat(50_000)}));
    let raw = json!({"scope":"singleReport","rows":extra}).to_string();
    let err = serde_json::from_str::<EvidenceSelection>(&raw)
        .err()
        .expect("too many rows");
    assert!(err.to_string().contains("too many evidence rows"));
    let huge_id = json!({"scope":"singleReport","rows":[{"reportId":"x".repeat(50_000),"index":0,"expectedRevision":1}]});
    assert!(serde_json::from_value::<EvidenceSelection>(huge_id).is_err());
}

#[test]
fn generic_blood_metric_does_not_claim_serum_specimen() -> Result<()> {
    let (_dir, mut a, s) = setup()?;
    let t = &s.token;
    let rows = [
        row("血尿酸", "µmol/L", "200"),
        row("Blood uric acid", "µmol/L", "201"),
        row("血清尿酸", "µmol/L", "202"),
    ];
    let r = report(&mut a, t, &rows)?;
    for (i, x) in rows.iter().enumerate() {
        approve(&mut a, t, &r, i, x, false)?;
    }
    let frozen = a
        .collect_p4_evidence(t, &sel((0..3).map(|i| pick(&r, i, 1)).collect()))?
        .freeze()?;
    assert!(frozen.can_confirm);
    assert_eq!(frozen.bundle.facts.len(), 1);
    assert_eq!(frozen.bundle.facts[0].metric_code, "uric-acid-serum");
    assert_eq!(frozen.bundle.facts[0].value, "202");
    assert_eq!(frozen.omitted[0].count, 2);
    Ok(())
}
