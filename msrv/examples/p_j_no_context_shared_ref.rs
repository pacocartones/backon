use backon_macros::backon;

#[backon]
async fn one(path: &str) -> Result<usize, ()> { Ok(path.len()) }
#[backon]
fn two(attempts: &mut u32) -> Result<u32, ()> { *attempts += 1; Ok(*attempts) }
#[tokio::main(flavor = "current_thread")]
async fn main() { let mut n = 0; assert_eq!(two(&mut n), Ok(1)); assert_eq!(one("ab").await, Ok(2)); }
