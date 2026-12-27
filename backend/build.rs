// Biên dịch lại khi có file migration mới, vì sqlx::migrate! nhúng migration vào file chạy.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
