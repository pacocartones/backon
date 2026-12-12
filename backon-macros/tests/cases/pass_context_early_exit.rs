use backon_macros::backon;

fn parse(value: &str) -> Result<u32, &'static str> {
    value.parse().map_err(|_| "not a number")
}

#[backon(context = true)]
async fn attempt_async(value: String) -> Result<u32, &'static str> {
    if value.is_empty() {
        return Err("empty");
    }
    let parsed = parse(&value)?;
    Ok(parsed)
}

#[backon(context = true)]
fn attempt_blocking(value: String) -> Result<u32, &'static str> {
    if value.is_empty() {
        return Err("empty");
    }
    let parsed = parse(&value)?;
    Ok(parsed)
}

fn main() {
    let _ = attempt_async("1".to_string());
    assert_eq!(attempt_blocking("1".to_string()), Ok(1));
}
