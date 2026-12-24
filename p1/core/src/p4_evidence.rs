//! Selected, confirmed report facts only. No HTTP, provider, medical interpretation or writes.
use crate::{error_codes as ec, is_id, reports, Accounts, Result, Storage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_SELECTED: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EvidenceScope {
    SingleReport,
    CompareReports,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceSelection {
    pub scope: EvidenceScope,
    #[serde(deserialize_with = "bounded_rows")]
    pub rows: Vec<EvidenceRowRef>,
}
#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceRowRef {
    #[serde(deserialize_with = "bounded_id")]
    pub report_id: String,
    pub index: usize,
    pub expected_revision: usize,
}

// Bound the typed IPC projection while decoding, not just after materializing a Vec.
// A 33rd item fails as soon as its presence is known; its fields are never read.
fn bounded_rows<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<EvidenceRowRef>, D::Error> {
    use serde::de::{DeserializeSeed, Error, SeqAccess, Visitor};
    struct NoExtra;
    impl<'de> DeserializeSeed<'de> for NoExtra {
        type Value = ();
        fn deserialize<D: serde::Deserializer<'de>>(
            self,
            _: D,
        ) -> std::result::Result<(), D::Error> {
            Err(Error::custom("too many evidence rows"))
        }
    }
    struct Rows;
    impl<'de> Visitor<'de> for Rows {
        type Value = Vec<EvidenceRowRef>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("one to 32 selected report rows")
        }
        fn visit_seq<A: SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            if seq.size_hint().is_some_and(|n| n > MAX_SELECTED) {
                return Err(Error::custom("too many evidence rows"));
            }
            let mut rows = Vec::with_capacity(seq.size_hint().unwrap_or(1).min(MAX_SELECTED));
            while rows.len() < MAX_SELECTED {
                match seq.next_element()? {
                    Some(row) => rows.push(row),
                    None if rows.is_empty() => {
                        return Err(Error::custom("no selected evidence rows"))
                    }
                    None => return Ok(rows),
                }
            }
            seq.next_element_seed(NoExtra)?;
            Ok(rows)
        }
    }
    d.deserialize_seq(Rows)
}
fn bounded_id<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<String, D::Error> {
    struct Id;
    impl serde::de::Visitor<'_> for Id {
        type Value = String;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a 32 character report id")
        }
        fn visit_str<E: serde::de::Error>(self, value: &str) -> std::result::Result<String, E> {
            if !is_id(value) {
                return Err(E::custom("invalid evidence report id"));
            }
            Ok(value.to_owned())
        }
    }
    d.deserialize_str(Id)
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OmissionReason {
    UnsupportedMetric,
    UnsupportedUnit,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceOmission {
    pub reason: OmissionReason,
    pub count: usize,
}
#[derive(Clone, PartialEq, Eq, Serialize)]
struct Reading {
    metric_code: &'static str,
    date: String,
    value: String,
    unit: &'static str,
}
#[derive(Clone, PartialEq, Eq, Serialize)]
struct BoundRow {
    key: EvidenceRowRef,
    page: u16,
    rect: [u16; 4],
    reading: std::result::Result<Reading, OmissionReason>,
}
/// Native only. The session is independently bound by the preview coordinator.
/// Source revisions remain part of this fingerprint even for excluded/unchanged values.
#[derive(Clone, PartialEq, Eq)]
pub struct CollectedEvidence {
    member_id: String,
    scope: EvidenceScope,
    rows: Vec<BoundRow>,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceFact {
    pub evidence_id: String,
    pub source_alias: String,
    pub metric_code: String,
    pub date: String,
    pub value: String,
    pub unit: String,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceSource {
    pub source_alias: String,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceComparison {
    pub comparison_id: String,
    pub from_evidence_id: String,
    pub to_evidence_id: String,
}
/// Only this closed projection can be serialized for the proposed payload.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FactBundleV1 {
    pub schema: u8,
    pub scope: EvidenceScope,
    pub sources: Vec<EvidenceSource>,
    pub facts: Vec<EvidenceFact>,
    pub comparisons: Vec<EvidenceComparison>,
}
/// Local preview/locator only, deliberately not embedded in FactBundleV1.
#[derive(Clone, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceOrigin {
    pub evidence_id: String,
    pub report_id: String,
    pub index: usize,
    pub revision: usize,
    pub page: u16,
    pub rect: [u16; 4],
}
pub struct FrozenEvidence {
    /// False when any required report contributes no allowlisted facts. The local
    /// preview may show reasons, but must not issue a confirmation/dispatch permit.
    pub can_confirm: bool,
    pub bundle: FactBundleV1,
    pub origins: Vec<EvidenceOrigin>,
    pub omitted: Vec<EvidenceOmission>,
}

// Closed disclosure allowlist from the bundled public catalog. No runtime edits,
// model strings, fuzzy search or clinical thresholds. Compare the exact source
// unit; a different unit is omitted, never converted, renamed or guessed.
// A canonical code identifies the confirmed report label only. It is not a
// separately confirmed specimen, collection context or assertion of comparability.
// Do not promote equipment/assay shorthand if it would assert an unrecorded specimen.
const METRICS: &[(&str, &str, &[&str])] = &[
    (
        "ldl-c",
        "mmol/L",
        &["LDL-C", "低密度脂蛋白胆固醇", "LDL cholesterol"],
    ),
    (
        "hdl-c",
        "mmol/L",
        &["HDL-C", "高密度脂蛋白胆固醇", "HDL cholesterol"],
    ),
    (
        "non-hdl-c",
        "mmol/L",
        &["non-HDL-C", "非高密度脂蛋白胆固醇", "Non-HDL cholesterol"],
    ),
    (
        "total-cholesterol",
        "mmol/L",
        &["TC", "总胆固醇", "Total cholesterol"],
    ),
    (
        "triglycerides",
        "mmol/L",
        &["TG", "甘油三酯", "Triglycerides"],
    ),
    (
        "hba1c",
        "%",
        &["HbA1c", "A1C", "糖化血红蛋白", "Hemoglobin A1c"],
    ),
    (
        "fasting-glucose",
        "mmol/L",
        &["FPG", "空腹血浆葡萄糖", "Fasting plasma glucose"],
    ),
    (
        "alt",
        "U/L",
        &[
            "ALT",
            "丙氨酸氨基转移酶",
            "谷丙转氨酶",
            "Alanine aminotransferase",
        ],
    ),
    (
        "ast",
        "U/L",
        &[
            "AST",
            "天门冬氨酸氨基转移酶",
            "谷草转氨酶",
            "Aspartate aminotransferase",
        ],
    ),
    (
        "ggt",
        "U/L",
        &["GGT", "γ-谷氨酰转移酶", "Gamma-glutamyl transferase"],
    ),
    ("albumin-serum", "g/L", &["血清白蛋白", "Serum albumin"]),
    (
        "bilirubin-total",
        "µmol/L",
        &["TBIL", "总胆红素", "Total bilirubin"],
    ),
    (
        "creatinine-serum",
        "µmol/L",
        &["SCr", "血清肌酐", "Serum creatinine"],
    ),
    (
        "uric-acid-serum",
        "µmol/L",
        &["SUA", "血清尿酸", "serum urate"],
    ),
    (
        "egfr",
        "mL/min/1.73 m²",
        &[
            "eGFR",
            "估算肾小球滤过率",
            "Estimated glomerular filtration rate",
        ],
    ),
    (
        "urine-acr",
        "mg/g",
        &[
            "UACR",
            "尿白蛋白／肌酐比",
            "Urine albumin-to-creatinine ratio",
        ],
    ),
    (
        "urine-sg",
        "ratio",
        &["USG", "尿比重", "Urine specific gravity"],
    ),
    ("hemoglobin", "g/L", &["HGB", "血红蛋白", "Hemoglobin"]),
    (
        "wbc",
        "10⁹/L",
        &["WBC", "白细胞计数", "White blood cell count"],
    ),
    (
        "platelets",
        "10⁹/L",
        &["PLT", "血小板计数", "Platelet count"],
    ),
    (
        "rbc",
        "10¹²/L",
        &["RBC", "红细胞计数", "Red blood cell count"],
    ),
    (
        "hematocrit",
        "%",
        &["HCT", "血细胞比容", "红细胞压积", "Hematocrit"],
    ),
];
/// Exact native catalog projection, not a fuzzy metric lookup or free-form label.
pub(crate) fn analysis_metric_unit(code: &str, unit: &str) -> bool {
    METRICS.iter().any(|(c, u, _)| code == *c && unit == *u)
}
impl Accounts {
    pub fn collect_p4_evidence(
        &mut self,
        token: &str,
        selection: &EvidenceSelection,
    ) -> Result<CollectedEvidence> {
        let authority = self.capture_member(token)?;
        if !(1..=MAX_SELECTED).contains(&selection.rows.len()) {
            return Err(ec::INPUT_INVALID);
        }
        let mut unique = BTreeSet::new();
        let mut selected_sources = BTreeSet::new();
        for item in &selection.rows {
            if !is_id(&item.report_id)
                || item.index >= 500
                || item.expected_revision == 0
                || !unique.insert((&item.report_id, item.index))
            {
                return Err(ec::INPUT_INVALID);
            }
            selected_sources.insert(&item.report_id);
        }
        let wanted = match selection.scope {
            EvidenceScope::SingleReport => 1,
            EvidenceScope::CompareReports => 2,
        };
        if selected_sources.len() != wanted {
            return Err(ec::INPUT_INVALID);
        }
        let opened = self.current()?.checked(token)?;
        let member_id = opened.profile.clone();
        let tx = opened.db.transaction().storage()?;
        let mut reports = BTreeMap::new();
        for key in selected_sources {
            authority.check()?;
            reports.insert(key, reports::selected_metadata(&tx, key)?);
        }
        let mut rows = Vec::with_capacity(selection.rows.len());
        for item in &selection.rows {
            let (ver, voided, row) = reports
                .get(&item.report_id)
                .and_then(|r| r.result(item.index))
                .ok_or(ec::RECORD_STATE_CONFLICT)?;
            if voided {
                return Err(ec::RECORD_STATE_CONFLICT);
            }
            if ver != item.expected_revision {
                return Err(ec::RECORD_REVISION_CONFLICT);
            }
            let reading = match METRICS.iter().find(|(code, _, names)| {
                *code == row.metric || names.contains(&row.metric.as_str())
            }) {
                Some((code, unit, _)) if *unit == row.unit => Ok(Reading {
                    metric_code: code,
                    unit,
                    date: row.date.clone(),
                    value: row.value.clone(),
                }),
                Some(_) => Err(OmissionReason::UnsupportedUnit),
                None => Err(OmissionReason::UnsupportedMetric),
            };
            rows.push(BoundRow {
                key: item.clone(),
                page: row.page,
                rect: row.rect,
                reading,
            });
        }
        tx.commit().storage()?;
        self.revalidate_member(&authority)?;
        Ok(CollectedEvidence {
            member_id,
            scope: selection.scope,
            rows,
        })
    }
}

impl CollectedEvidence {
    pub fn native_fingerprint(&self) -> Result<[u8; 32]> {
        let bytes = zeroize::Zeroizing::new(
            serde_json::to_vec(&(1u8, &self.member_id, self.scope, &self.rows)).storage()?,
        );
        Ok(Sha256::digest(&*bytes).into())
    }
    pub fn omissions(&self) -> Vec<EvidenceOmission> {
        [
            OmissionReason::UnsupportedMetric,
            OmissionReason::UnsupportedUnit,
        ]
        .into_iter()
        .filter_map(|reason| {
            let count = self
                .rows
                .iter()
                .filter(|r| r.reading.as_ref().err() == Some(&reason))
                .count();
            (count > 0).then_some(EvidenceOmission { reason, count })
        })
        .collect()
    }
    /// Freeze once per new preview. The mapping back to a report never leaves the desktop.
    pub fn freeze(&self) -> Result<FrozenEvidence> {
        let mut aliases = BTreeMap::new();
        let mut sources = Vec::new();
        let mut facts = Vec::new();
        let mut origins = Vec::new();
        for src in &self.rows {
            let Ok(reading) = &src.reading else { continue };
            let source_alias = if let Some(alias) = aliases.get(&src.key.report_id) {
                String::clone(alias)
            } else {
                let alias = crate::id()?;
                aliases.insert(&src.key.report_id, alias.clone());
                sources.push(EvidenceSource {
                    source_alias: alias.clone(),
                });
                alias
            };
            let evidence_id = crate::id()?;
            facts.push(EvidenceFact {
                evidence_id: evidence_id.clone(),
                source_alias,
                metric_code: reading.metric_code.to_string(),
                date: reading.date.clone(),
                value: reading.value.clone(),
                unit: reading.unit.to_string(),
            });
            origins.push(EvidenceOrigin {
                evidence_id,
                report_id: src.key.report_id.clone(),
                index: src.key.index,
                revision: src.key.expected_revision,
                page: src.page,
                rect: src.rect,
            });
        }
        let can_confirm = sources.len()
            == match self.scope {
                EvidenceScope::SingleReport => 1,
                EvidenceScope::CompareReports => 2,
            };
        // Existing LabRow has no typed specimen/method/population/scene. Equal text,
        // units, or dates do not establish comparability; no delta/ordering is offered.
        Ok(FrozenEvidence {
            can_confirm,
            bundle: FactBundleV1 {
                schema: 1,
                scope: self.scope,
                sources,
                facts,
                comparisons: vec![],
            },
            origins,
            omitted: self.omissions(),
        })
    }
}
#[cfg(test)]
mod tests;
