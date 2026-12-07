//! The `timetravel` program: `timetravel < request.json`.
//!
//! Builds the real streams, passes the program's arguments (without its name,
//! undecoded) to the runner and exits with its code. The program answers a
//! request of any operation of contract 0.1, 0.2 or 0.3 (`answer_any_encoded`): a
//! 0.1 request is a grid request and is answered exactly as before. The tool
//! takes no arguments: any argument is refused before standard input is read
//! (BR1.1). It has no flag, environment variable or build option that changes
//! behaviour (NFR10.3).

use std::io;

use timetravel_cli::run_with_args;
use timetravel_engine::api::answer_any_encoded;

fn main() {
    let code = run_with_args(
        std::env::args_os().skip(1),
        io::stdin().lock(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
        answer_any_encoded,
    );
    std::process::exit(code);
}
