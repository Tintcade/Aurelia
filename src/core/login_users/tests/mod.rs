use super::*;

const TWO: &str = r#""users"
{
	"76561198000000001"
	{
		"AccountName"		"first"
		"PersonaName"		"The \"First\" {1}"
		"RememberPassword"		"1"
		"WantsOfflineMode"		"0"
		"AllowAutoLogin"		"0"
		"MostRecent"		"0"
		"Timestamp"		"1700000000"
	}
	"76561198000000002"
	{
		"AccountName"		"second"
		"PersonaName"		"İkinci"
		"RememberPassword"		"1"
		"AllowAutoLogin"		"1"
		"mostrecent"		"1"
		"Timestamp"		"0"
	}
}
"#;

#[test]
fn accounts_keep_their_own_fields() {
    assert_eq!(
        parse(TWO),
        [
            LoginUser {
                steam_id: 76_561_198_000_000_001,
                account_name: "first".into(),
                persona_name: "The \"First\" {1}".into(),
                remember_password: true,
                last_login: Some(1_700_000_000),
                ..LoginUser::default()
            },
            LoginUser {
                steam_id: 76_561_198_000_000_002,
                account_name: "second".into(),
                persona_name: "İkinci".into(),
                most_recent: true,
                remember_password: true,
                auto_login: true,
                last_login: None,
            },
        ]
    );
}

#[test]
fn the_most_recent_account_is_active() {
    let mut users = parse(TWO);
    assert_eq!(active(&users).unwrap().account_name, "second");
    users[1].most_recent = false;
    assert_eq!(active(&users).unwrap().account_name, "first");
    assert_eq!(active(&[]), None);
}

#[test]
fn damaged_files_do_not_panic() {
    for text in [
        "",
        "\"users\"",
        "}}{",
        "\"users\" { \"x\" { \"AccountName\" \"a\" } }",
    ] {
        assert!(parse(text).is_empty(), "{text}");
    }
    let cut = &TWO[..TWO.find("\"RememberPassword\"").unwrap()];
    assert_eq!(parse(cut)[0].account_name, "first");
}

#[tokio::test]
async fn a_missing_file_means_no_accounts() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read(dir.path()).await.unwrap().is_empty());
    std::fs::create_dir(dir.path().join("config")).unwrap();
    std::fs::write(dir.path().join("config/loginusers.vdf"), TWO).unwrap();
    assert_eq!(read(dir.path()).await.unwrap().len(), 2);
}
