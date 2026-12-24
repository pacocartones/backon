use backon_macros::backon;

#[backon(context = true)]
async fn one(x: impl AsRef<str>) -> Result<usize, ()> { Ok(x.as_ref().len()) }
fn main() { let _ = one("a"); }
