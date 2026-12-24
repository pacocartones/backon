use backon_macros::backon;

#[backon(context = true)]
async fn named<'a>(x: &'a str, s: String) -> Result<&'a str, String> { if s.is_empty() { Err(s.clone()) } else { Ok(x) } }
#[backon(context = true)]
fn named_blocking<'a>(x: &'a mut Vec<u8>, s: String) -> Result<usize, String> { x.push(1); Ok(x.len() + s.len()) }
#[tokio::main(flavor = "current_thread")]
async fn main() {
    assert_eq!(named("a", "b".into()).await, Ok("a"));
    assert_eq!(named_blocking(&mut vec![], "b".into()), Ok(2));
}
