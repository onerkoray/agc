use agc::{Request, check, query};
use rusqlite::Connection;
use std::{fs, path::PathBuf, process::Command};

struct Fixture(PathBuf);
impl Fixture {
    fn new(label: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("agc-test-{}-{label}.sqlite", std::process::id()));
        fs::File::create_new(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_file(&self.0).unwrap();
    }
}

#[test]
fn edition_filter_and_read_only_access() {
    let file = Fixture::new("edition");
    Connection::open(&file.0)
        .unwrap()
        .execute_batch(include_str!("../examples/demo.sql"))
        .unwrap();
    let before = fs::read(&file.0).unwrap();
    check(&file.0).unwrap();
    let mut result = Vec::new();
    query(&file.0, Request::Places, 1960, &mut result).unwrap();
    assert_eq!(result, b"id\tname\tregion\ndemo\tSignal Bay\tExample\n");
    assert!(query(&file.0, Request::Places, 1900, Vec::new()).is_err());
    assert!(query(&file.0, Request::Series("' OR 1=1 --"), 1960, Vec::new()).is_err());
    let result = Command::new(env!("CARGO_BIN_EXE_agc"))
        .arg("--db")
        .arg(&file.0)
        .args(["series", "demo"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8(result.stdout).unwrap().contains("42000"));
    assert_eq!(fs::read(&file.0).unwrap(), before);
}

#[test]
fn reject_other_databases() {
    let file = Fixture::new("unrelated");
    Connection::open(&file.0)
        .unwrap()
        .execute_batch("CREATE TABLE unrelated(x);")
        .unwrap();
    assert!(check(&file.0).is_err());
}
#[test]
fn reject_orphaned_keys() {
    let file = Fixture::new("keys");
    Connection::open(&file.0).unwrap().execute_batch("PRAGMA application_id=1095189297;PRAGMA user_version=12;PRAGMA foreign_keys=OFF;CREATE TABLE a(x INTEGER PRIMARY KEY);CREATE TABLE b(y REFERENCES a(x));INSERT INTO b VALUES(1);").unwrap();
    assert!(
        check(&file.0)
            .unwrap_err()
            .to_string()
            .contains("foreign key")
    );
}
#[test]
fn decode_without_database() {
    let output = Command::new(env!("CARGO_BIN_EXE_agc"))
        .args(["decode", "*42"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"status\tmessages\nprovisional_or_estimated\t42000\n"
    );
}
