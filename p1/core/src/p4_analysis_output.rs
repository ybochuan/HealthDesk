//! E3b-1: decode one complete provider JSON payload against its original frozen
//! native job. This is not a transport, command, renderer, or publish authority.
//! Returning native borrows prevents re-interpreting an index in a different bundle.
use crate::{
    error_codes as ec,
    p4_evidence::{EvidenceComparison, EvidenceFact, EvidenceScope, FactBundleV1},
};
use serde::{
    de::{self, value::MapAccessDeserializer, MapAccess, SeqAccess, Visitor},
    Deserialize, Deserializer,
};
use std::{fmt, marker::PhantomData};

const MAX_BODY_BYTES: usize = 16 * 1024;
const MAX_OBSERVATIONS: usize = 32;
const MAX_COMPARISONS: usize = 16;

#[derive(Debug, PartialEq, Eq)]
struct EvidenceRejected;

/// Typed local rendering inputs only; the renderer must not interpolate provider prose.
/// Observation template = reported value; comparison template = native side-by-side,
/// never directional, diagnostic, scored, or interpreted as comparable by the model.
pub(crate) struct ValidatedAnalysis<'a> {
    pub(crate) observations: Vec<&'a EvidenceFact>,
    pub(crate) comparisons: Vec<&'a EvidenceComparison>,
    pub(crate) limitations: Vec<Limitation>,
    pub(crate) clinician_questions: Vec<ClinicianQuestion>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Limitation {
    SelectedRecordsOnly,
    NotDiagnostic,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClinicianQuestion {
    MeasurementConditions,
    ReferenceApplicability,
}

// Derived Serde structs also accept positional arrays. Every object in this schema
// must have named, non-duplicate keys. Do not deserialize via Value (it loses duplicates).
struct Object<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct MapOnly<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for MapOnly<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a named object")
            }
            fn visit_map<A: MapAccess<'de>>(self, a: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(a)).map(Object)
            }
        }
        d.deserialize_map(MapOnly(PhantomData))
    }
}
struct List<T, const N: usize>(Vec<T>);
impl<'de, T: Deserialize<'de>, const N: usize> Deserialize<'de> for List<T, N> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Items<T, const N: usize>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for Items<T, N> {
            type Value = List<T, N>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a bounded list")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
                let mut v = Vec::new();
                while let Some(item) = a.next_element()? {
                    if v.len() == N {
                        return Err(de::Error::custom("too many items"));
                    }
                    v.push(item);
                }
                Ok(List(v))
            }
        }
        d.deserialize_seq(Items::<T, N>(PhantomData))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Reply<'a> {
    schema: &'a str,
    #[serde(borrow)]
    observations: List<Object<Reading<'a>>, MAX_OBSERVATIONS>,
    #[serde(borrow)]
    comparisons: List<Object<Pair<'a>>, MAX_COMPARISONS>,
    #[serde(borrow)]
    limitations: List<&'a str, 2>,
    #[serde(borrow)]
    clinician_questions: List<&'a str, 2>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Reading<'a> {
    template: &'a str,
    evidence_id: &'a str,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Pair<'a> {
    template: &'a str,
    comparison_id: &'a str,
}

fn one<'a, T>(mut iter: impl Iterator<Item = &'a T>) -> Result<&'a T, EvidenceRejected> {
    let value = iter.next().ok_or(EvidenceRejected)?;
    if iter.next().is_some() {
        return Err(EvidenceRejected);
    }
    Ok(value)
}
fn add_unique<T: PartialEq>(v: &mut Vec<T>, x: T) -> Result<(), EvidenceRejected> {
    if v.contains(&x) {
        return Err(EvidenceRejected);
    }
    v.push(x);
    Ok(())
}

pub(crate) fn validate_output<'a>(
    raw: &[u8],
    frozen: &'a FactBundleV1,
) -> Result<ValidatedAnalysis<'a>, &'static str> {
    if frozen.schema != 1 {
        return Err(ec::AI_EVIDENCE_REJECTED);
    }
    check(raw, &frozen.scope, &frozen.facts, &frozen.comparisons)
        .map_err(|_| ec::AI_EVIDENCE_REJECTED)
}
fn check<'a>(
    raw: &[u8],
    scope: &EvidenceScope,
    facts: &'a [EvidenceFact],
    pairs: &'a [EvidenceComparison],
) -> Result<ValidatedAnalysis<'a>, EvidenceRejected> {
    if raw.len() > MAX_BODY_BYTES {
        return Err(EvidenceRejected);
    }
    let Object(v) = serde_json::from_slice::<Object<Reply>>(raw).map_err(|_| EvidenceRejected)?;
    if v.schema != "analysisObservationsV1" || v.observations.0.is_empty() {
        return Err(EvidenceRejected);
    }
    let mut observations: Vec<&EvidenceFact> = Vec::new();
    for Object(o) in v.observations.0 {
        if o.template != "reportedValue"
            || observations.iter().any(|x| x.evidence_id == o.evidence_id)
        {
            return Err(EvidenceRejected);
        }
        observations.push(one(facts
            .iter()
            .filter(|x| x.evidence_id == o.evidence_id))?);
    }
    let mut comparisons: Vec<&EvidenceComparison> = Vec::new();
    for Object(p) in v.comparisons.0 {
        if !matches!(scope, EvidenceScope::CompareReports)
            || p.template != "sideBySide"
            || comparisons
                .iter()
                .any(|x| x.comparison_id == p.comparison_id)
        {
            return Err(EvidenceRejected);
        }
        // Only a native pair certifies eligibility. Matching metric/unit is a necessary
        // defense-in-depth condition, never a substitute for a pair in this frozen job.
        let pair = one(pairs.iter().filter(|x| x.comparison_id == p.comparison_id))?;
        let from = one(observations
            .iter()
            .copied()
            .filter(|x| x.evidence_id == pair.from_evidence_id))?;
        let to = one(observations
            .iter()
            .copied()
            .filter(|x| x.evidence_id == pair.to_evidence_id))?;
        if from.source_alias == to.source_alias
            || from.metric_code != to.metric_code
            || from.unit != to.unit
        {
            return Err(EvidenceRejected);
        }
        comparisons.push(pair);
    }
    let mut limitations = Vec::new();
    for k in v.limitations.0 {
        add_unique(
            &mut limitations,
            match k {
                "selectedRecordsOnly" => Limitation::SelectedRecordsOnly,
                "notDiagnostic" => Limitation::NotDiagnostic,
                _ => return Err(EvidenceRejected),
            },
        )?;
    }
    // These are program-owned notices. A response cannot omit, reword or reorder them.
    let limitations = vec![Limitation::SelectedRecordsOnly, Limitation::NotDiagnostic];
    let mut clinician_questions = Vec::new();
    for k in v.clinician_questions.0 {
        add_unique(
            &mut clinician_questions,
            match k {
                "measurementConditions" => ClinicianQuestion::MeasurementConditions,
                "referenceApplicability" => ClinicianQuestion::ReferenceApplicability,
                _ => return Err(EvidenceRejected),
            },
        )?;
    }
    Ok(ValidatedAnalysis {
        observations,
        comparisons,
        limitations,
        clinician_questions,
    })
}
#[cfg(test)]
#[path = "p4_analysis_output/tests.rs"]
mod tests;
