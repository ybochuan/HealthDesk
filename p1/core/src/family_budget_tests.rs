// Exercise the exact family manifest gate used by both the writer and the reader.
// No 1 GiB allocation is needed or implied by a manifest-boundary test.
use super::*;

fn envelope(sizes: &[u64]) -> Manifest {
    let ident = |i: usize| format!("{i:032x}");
    Manifest {
        format: FMT.into(),
        complete: true,
        source_account: ident(1024),
        self_source: ident(1),
        ledger_digest: "4".repeat(64),
        members: sizes.iter().enumerate().map(|(i, size)| Packed {
            binding:None,
            member: FamilyMemberPreview {
                source_member_id: ident(i + 1),
                name: format!("Fixture {}", i + 1),
                label: String::new(),
                role: if i == 0 { "selfRole" } else { "child" }.into(),
                state: "active".into(),
            },
            archive_key: "2".repeat(64),
            sha256: "3".repeat(64),
            size: *size,
        }).collect(),
    }
}

#[test]
fn w12_h42_family_manifest_enforces_real_member_total_and_count_limits_separately() {
    let mib = 1024_u64 * 1024;
    assert!(validate_manifest(&envelope(&[256 * mib])).is_ok());
    assert!(validate_manifest(&envelope(&[256 * mib + 1])).is_err());
    assert!(validate_manifest(&envelope(&[16 * mib; 64])).is_ok()); // 64 members, exactly 1 GiB
    let mut oversize = [16 * mib; 64];
    oversize[31] += 1; // each member individually valid, total exceeds limit
    assert!(validate_manifest(&envelope(&oversize)).is_err());
    assert!(validate_manifest(&envelope(&[1; 65])).is_err());
    assert!(validate_manifest(&envelope(&[0])).is_err());
}
