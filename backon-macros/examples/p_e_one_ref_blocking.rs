use backon_macros::backon;

#[backon(context = true)]
fn one(x: &mut Vec<u8>) -> Result<usize, ()> { x.push(1); Ok(x.len()) }
fn main() { assert_eq!(one(&mut vec![]), Ok(1)); }
