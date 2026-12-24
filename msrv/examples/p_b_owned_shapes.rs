use std::fmt::Debug;
use backon_macros::backon;

#[backon(context = true)]
async fn noargs() -> Result<u32, ()> { Ok(1) }
#[backon(context = true)]
fn noargs_blocking() -> Result<u32, ()> { Ok(1) }
#[backon(context = true)]
async fn generic<T: AsRef<str>, const N: usize>(x: T, y: [u8; N]) -> Result<usize, ()> { Ok(x.as_ref().len() + y.len()) }
#[backon(context = true)]
fn where_clause<T>(x: Vec<T>) -> Result<usize, String> where T: Debug + Clone { Ok(x.iter().map(|v| format!("{v:?}").len()).sum()) }
#[backon(context = true)]
async fn fns(f: Box<dyn Fn(&str) -> bool>, g: fn(&str) -> usize, s: &'static str) -> Result<usize, ()> { if f(s) { Ok(g(s)) } else { Err(()) } }
#[backon(context = true)]
fn tuple(x: (i32, i32), o: Option<String>) -> Result<i32, ()> { Ok(x.0 + x.1 + o.as_ref().map_or(0, |s| s.len() as i32)) }
#[backon(context = true)]
async fn ints(x: u64, mut v: Vec<u8>) -> Result<u64, ()> { v.push(1); Ok(x + v.len() as u64) }
#[tokio::main(flavor = "current_thread")]
async fn main() {
    assert_eq!(noargs().await, Ok(1));
    assert_eq!(noargs_blocking(), Ok(1));
    assert_eq!(generic("ab", [0u8; 3]).await, Ok(5));
    assert_eq!(where_clause(vec![1, 2]), Ok(2));
    assert_eq!(fns(Box::new(|s| s.len() == 2), str::len, "ab").await, Ok(2));
    let _ = tuple((1, 2), None);
    assert_eq!(ints(1, vec![]).await, Ok(2));
}
