use anyhow::Result;
use Pdaily::{utils::utils::{input_from_stdin, save_line_to_file}};
fn main() -> Result<()> {
    let line = input_from_stdin();
    save_line_to_file(line)?; 

    Ok(())
}
