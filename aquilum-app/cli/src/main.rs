fn main() {
    let args = std::env::args().skip(1).collect();
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    if let Err(error) = milly_cli::execute(args, &mut input, &mut output) {
        eprintln!("milly-cli: {error}");
        std::process::exit(1);
    }
}
