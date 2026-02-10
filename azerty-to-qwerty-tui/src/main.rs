use anyhow::Result;
use std::io;

fn main() -> Result<()> {
    println!("AZERTY → QWERTY + Vim Trainer");
    println!("Version 0.1.0");
    println!("Press Enter to exit...");
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    Ok(())
}
