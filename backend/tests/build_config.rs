/// Máy mới có database trống: build phải dùng `.sqlx/`, không hỏi database.
#[test]
fn build_checks_sql_without_database() {
    let config = include_str!("../.cargo/config.toml");

    assert!(
        config
            .lines()
            .any(|line| line.trim() == r#"SQLX_OFFLINE = "true""#)
    );
}
