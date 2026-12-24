use std::borrow::Cow;
use std::fmt::Display;
use backon_macros::backon;

#[backon(context = true)]
async fn many(c: Cow<'_, str>, o: Option<&str>, d: &dyn Display, b: &[u8], s: String) -> Result<usize, ()> {
    tokio::task::yield_now().await;
    Ok(c.len() + o.map_or(0, str::len) + d.to_string().len() + b.len() + s.len())
}
#[backon(context = true)]
async fn returned(x: &str) -> Result<&str, ()> { Ok(x) }
#[tokio::main(flavor = "current_thread")]
async fn main() {
    assert_eq!(many(Cow::Borrowed("a"), Some("b"), &1, b"c", "d".into()).await, Ok(5));
    assert_eq!(returned("a").await, Ok("a"));
}
