use std::io;

fn main() -> io::Result<()> {
    octarine::uci::run(io::stdin().lock(), io::stdout().lock())
}
