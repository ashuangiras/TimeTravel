//! The `timetravel` program: `timetravel < request.json`.
//!
//! Builds the real streams, calls the runner and exits with its code. It has no
//! flag, environment variable or build option that changes behaviour (NFR10.3).

use std::io;

use timetravel_cli::run;
use timetravel_engine::api::answer_encoded;

fn main() {
    let code = run(
        io::stdin().lock(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
        answer_encoded,
    );
    std::process::exit(code);
}
