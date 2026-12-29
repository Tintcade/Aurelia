//! `aurelia accounts` reads Steam's `loginusers.vdf`, without a login.

use std::fs;
use std::process::Command;
use tempfile::tempdir;

#[test]
fn accounts_come_from_the_given_steam_folder() {
    let tmp = tempdir().unwrap();
    let steam = tmp.path().join("Steam");
    fs::create_dir_all(steam.join("config")).unwrap();
    fs::write(
        steam.join("config/loginusers.vdf"),
        "\"users\"\n{\n\t\"76561198000000001\"\n\t{\n\t\t\"AccountName\"\t\t\"tester\"\n\t\t\"PersonaName\"\t\t\"Tester\"\n\t\t\"MostRecent\"\t\t\"1\"\n\t}\n}\n",
    )
    .unwrap();
    let run = |json: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_aurelia"));
        cmd.args(["accounts", "--steam-dir"]).arg(&steam);
        if json {
            cmd.arg("--json");
        }
        let out = cmd
            .env("AURELIA_CONFIG_DIR", tmp.path().join("config"))
            .output()
            .expect("failed running the aurelia binary");
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    assert_eq!(run(false), "* 76561198000000001  tester  Tester\n");
    let users: serde_json::Value = serde_json::from_str(&run(true)).unwrap();
    assert_eq!(users[0]["steam_id"], 76_561_198_000_000_001_u64);
    assert_eq!(users[0]["account_name"], "tester");
    assert_eq!(users[0]["most_recent"], true);
}
