use backon_macros::backon;

#[backon(context = true)]
async fn one(x: &str) -> Result<usize, ()> { Ok(x.len()) }
fn require_send(_: impl Send) {}
#[tokio::main(flavor = "current_thread")]
async fn main() { let s = String::from("ab"); require_send(one(&s)); assert_eq!(one(&s).await, Ok(2)); }
