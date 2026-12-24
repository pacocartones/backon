use backon_macros::backon;

#[backon]
async fn one(attempts: &mut u32) -> Result<u32, ()> { *attempts += 1; Ok(*attempts) }
fn main() { let mut n = 0; let _ = one(&mut n); }
