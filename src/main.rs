use flate2::Compression;
use flate2::write::GzEncoder;
use std::env::args;
use std::fs::{self, File};
use std::io::{self, BufReader, copy};
use std::time::Instant;
fn main() -> io::Result<()> {
    //Collect arguments
    let args: Vec<_> = args().collect();
    //Validate arguments
    if args.len() != 3 {
        eprintln!(" Usage: {} <source> <target>", args[0]);
        std::process::exit(1);
    }

    // Get the paths of the source and target file
    let source_path = &args[1];
    let target_path = &args[2];

    // Get source file size before reading
    let source_size = fs::metadata(source_path)?.len();

    // Read bytes size of the source file and create output file.
    let mut input = BufReader::new(File::open(source_path)?);
    let output = File::create(target_path)?;

    // Start time lapse
    let time_lapse = Instant::now();

    // Encode the file
    let mut encoder = GzEncoder::new(output, Compression::default());
    // copy source to encoder
    copy(&mut input, &mut encoder)?;

    // Final generated file
    let output_file = encoder.finish()?;

    // Stop the time lapsed
    let time_elapsed = time_lapse.elapsed();

    // generated file size
    let compressed_size = output_file.metadata()?.len();

    println!("Source size: {} bytes", source_size);
    println!("Compressed size: {} bytes", compressed_size);
    println!("Elapsed time: {:.2?}", time_elapsed);
    Ok(())
}
