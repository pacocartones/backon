use backon_macros::backon;

#[backon]
async fn one(x: &str, body: String) -> Result<String, ()> { let owned = body; Ok(format!("{x}{owned}")) }
fn main() { let _ = one("a", "b".into()); }
