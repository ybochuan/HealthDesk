// Compiled only by check_native.py --legacy against the frozen library.
// Accepts no filesystem arguments. The harness sets cwd to the child's new Vault.
use healthdesk::{error_codes, Vault};
use std::io::{self, Read};

fn main() {
    let root = std::env::current_dir().unwrap();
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
