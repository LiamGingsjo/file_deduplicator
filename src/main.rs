use std::{env, error::Error, path::PathBuf};
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    
    let args: Vec<String> = env::args().collect();

    dbg!(&args);

    let working_directory: PathBuf = if args.len() > 1 {
        PathBuf::from(&args[1])
    } else {
        env::current_dir()?
    };

    println!("Working in: {}", working_directory.display());

    let files = fs::read_dir(working_directory)?;

    Ok(())

}


