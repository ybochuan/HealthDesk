pub(super) fn with_files(check_files: impl FnOnce(&std::path::Path)) {
    // Candidate cargo test must work without a pre-populated file directory.
    if let Some(path) = std::env::var_os("SPORT_FIXTURES") {
        check_files(std::path::Path::new(&path));
        return;
    }
    let folder = std::env::temp_dir().join(format!(
        "healthdesk-sport-v1-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let result = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args([
            "-I",
            "-B",
            "-c",
            include_str!("../../../../fixtures/sport-contract/v1/encode.py"),
        ])
        .arg(&folder)
        .output()
        .expect("Python 3 synthetic fixture encoder");
    assert!(result.status.success());
    check_files(&folder);
    for line in include_str!("../../../../fixtures/sport-contract/v1/vectors.tsv").lines() {
        std::fs::remove_file(folder.join(line.split_once('\t').unwrap().0)).unwrap();
    }
    std::fs::remove_dir(folder).unwrap();
}
