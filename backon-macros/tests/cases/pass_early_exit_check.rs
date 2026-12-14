use std::num::ParseIntError;

use backon_macros::backon;

#[backon(context = true)]
async fn parse(value: String) -> Result<u32, ParseIntError> {
    async {
        let parsed = value.parse::<u32>()?;
        Ok(parsed)
    }
    .await
}

#[backon(context = true)]
fn parse_blocking(value: String) -> Result<u32, ParseIntError> {
    (|| {
        if value.is_empty() {
            return Ok(0);
        }
        value.parse()
    })()
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    assert_eq!(parse("7".to_string()).await, Ok(7));
    assert_eq!(parse_blocking(String::new()), Ok(0));
    assert_eq!(parse_blocking("7".to_string()), Ok(7));
}
