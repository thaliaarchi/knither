use std::{fs, process::Command};

#[test]
fn delicate_arch_w320_matches_golden() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");
    let out = Command::new(env!("CARGO_BIN_EXE_knither"))
        .arg(format!("{dir}/delicate-arch-w320.txt"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let expected = fs::read(format!("{dir}/delicate-arch-w320.k")).unwrap();
    assert!(
        out.stdout == expected,
        "output differs from tests/golden/delicate-arch-w320.k"
    );
}
