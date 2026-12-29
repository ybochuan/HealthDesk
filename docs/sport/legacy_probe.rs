// Compiled only by check_native.py --legacy against the frozen library.
// Accepts no filesystem arguments. The harness sets cwd to the child's new Vault.
use healthdesk::{error_codes, Vault};
use std::io::{self, Read};

fn main() {
    let root = std::env::current_dir().unwrap();
    if root.file_name().unwrap() == "sd02-legacy-family" {
        check_family(root);
        return;
    }
    assert!(root
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("sd02-synthetic-"));
    let mut input = String::new();
    io::stdin().take(128).read_to_string(&mut input).unwrap();
    let fields: Vec<_> = input.split_ascii_whitespace().collect();
    let [profile, pass, phase] = fields.as_slice() else {
        panic!("probe input")
    };
    let mut vault = Vault::new(root).unwrap();
    let result = vault.unlock(Some(profile.to_string()), pass);
    match *phase {
        "before" => assert!(result.unwrap().activities.is_empty()),
        "after" => assert_eq!(result.err(), Some(error_codes::RESTORE_SCHEMA_UNSUPPORTED)),
        _ => panic!("probe phase"),
    }
}

// The parent copies the one synthetic archive to a fixed input name. The
// baseline creates a separate, clean owner using its normal account API.
fn check_family(root: std::path::PathBuf) {
    use healthdesk::{Accounts, BackupKind};
    use std::fs;
    let dest = root.join("reader");
    fs::create_dir(&dest).unwrap();
    let mut a = Accounts::new(dest.clone()).unwrap();
    let menu = a
        .authenticate("Baseline family", "Synthetic old owner!", true)
        .unwrap();
    let folder = a.family_backup_folder(&menu.token).unwrap();
    let scoped =
        std::env::var("HEALTHDESK_SD02_READER_CASE").unwrap() == "weather::w12_scoped_mixed_family";
    let name = fs::read_to_string(root.join("family-id")).unwrap();
    assert!(name.len() == 32 && name.bytes().all(|b| b.is_ascii_hexdigit()));
    let id = name.as_str();
    let archive = folder.join(format!("{id}.hdfamily"));
    fs::copy(root.join("input.hdfamily"), &archive).unwrap();
    let entries = || {
        fs::read_dir(dest.join("accounts"))
            .unwrap()
            .map(|v| v.unwrap().file_name())
            .collect::<std::collections::BTreeSet<_>>()
    };
    let registered = entries();
    let before = fs::read(&archive).unwrap();
    let bk = "Synthetic family backup!";
    let single = a
        .current()
        .unwrap()
        .backups()
        .unwrap()
        .join(format!("{id}.hdb"));
    fs::copy(root.join("input.hdb"), &single).unwrap();
    let bytes = fs::read(&single).unwrap();
    assert_eq!(
        a.settings_verify_backup(&menu.token, BackupKind::Member, id, bk)
            .err(),
        Some(error_codes::RESTORE_SCHEMA_UNSUPPORTED)
    );
    assert_eq!(
        a.add_member(&menu.token, "No partial member", "restore", id, bk)
            .err(),
        Some(error_codes::RESTORE_SCHEMA_UNSUPPORTED)
    );
    assert_eq!(bytes, fs::read(&single).unwrap());
    let preview = a.preview_family_backup(&menu.token, id, bk).unwrap();
    assert_eq!(preview.members.len(), if scoped { 4 } else { 2 });
    assert_eq!(
        a.settings_verify_backup(&menu.token, BackupKind::Family, id, bk)
            .err(),
        Some(error_codes::RESTORE_SCHEMA_UNSUPPORTED)
    );
    let result = a.restore_family(
        &menu.token,
        id,
        bk,
        "No partial family",
        "Another synthetic owner!",
        &preview.digest,
    );
    assert_eq!(
        result.err(),
        Some(if scoped {
            error_codes::INPUT_INVALID
        } else {
            error_codes::RESTORE_SCHEMA_UNSUPPORTED
        })
    );
    assert_eq!(before, fs::read(&archive).unwrap());
    assert_eq!(entries(), registered);
    a.logout();
    let again = a
        .authenticate("Baseline family", "Synthetic old owner!", false)
        .unwrap();
    assert_eq!(again.members.len(), 1);
}
