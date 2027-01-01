use std::io;

fn main() -> io::Result<()> {
    octarine::uci::run(io::BufReader::new(io::stdin()), io::stdout().lock())
}
