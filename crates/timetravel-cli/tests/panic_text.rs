//! The real standard error of a run whose engine call panics (NFR10.3).
//!
//! Injected writers cannot show that the default panic text is not printed,
//! because the default hook writes to the process's real standard error. So this
//! test target is also its own helper program: when started with `--helper`, it
//! calls the runner with a panicking engine call on the real streams and exits
//! with the runner's code; otherwise it starts itself that way and checks what
//! reached the real standard error. It is built only for the test target and is
//! not part of the shipped tool, which has no switch of this kind.
//!
//! The target has no libtest harness (`harness = false` in the manifest) so the
//! helper's real standard error holds nothing but what the runner and the
//! panics write.

use std::io;
use std::panic;
use std::process::{self, Command, Output, Stdio};

use timetravel_cli::run;
use timetravel_contract::{ContractError, GridResult, encode_error};

/// The helper: the runner on the real streams with a panicking engine call.
/// With `after_run`, it then panics once more, outside the runner.
fn helper(after_run: bool) -> ! {
    let code = run(
        io::stdin().lock(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
        |_: &[u8]| -> Result<GridResult, ContractError> { panic!("injected engine panic") },
    );
    if after_run {
        // Caught here so the process still exits with the runner's code; the
        // hook that prints is whichever hook the runner left installed.
        let _ = panic::catch_unwind(|| panic!("panic after the run"));
    }
    process::exit(code)
}

fn run_helper(mode: &str) -> Output {
    let program = std::env::current_exe().expect("the path of this test program");
    Command::new(program)
        .args(["--helper", mode])
        .stdin(Stdio::null())
        .output()
        .expect("the helper starts")
}

fn structured_line() -> String {
    format!("{}\n", encode_error(&ContractError::engine_failure()))
}

fn real_standard_error_holds_only_the_structured_error() {
    let output = run_helper("during");
    let stderr = String::from_utf8(output.stderr).expect("text on standard error");

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(output.stdout.is_empty());
    assert!(!stderr.contains("panicked"), "default panic text: {stderr}");
    assert!(!stderr.contains("injected engine panic"), "{stderr}");
    assert_eq!(stderr, structured_line());
}

fn the_default_panic_hook_is_back_after_the_run() {
    let output = run_helper("after");
    let stderr = String::from_utf8(output.stderr).expect("text on standard error");

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(output.stdout.is_empty());
    // The structured error first, as before...
    let rest = stderr
        .strip_prefix(&structured_line())
        .unwrap_or_else(|| panic!("the structured error comes first: {stderr}"));
    // ...and the later panic is printed by the restored default hook.
    assert!(rest.contains("panicked at"), "hook not restored: {stderr}");
    assert!(rest.contains("panic after the run"), "{stderr}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--helper") {
        helper(args.get(1).map(String::as_str) == Some("after"));
    }

    real_standard_error_holds_only_the_structured_error();
    println!("test real_standard_error_holds_only_the_structured_error ... ok");
    the_default_panic_hook_is_back_after_the_run();
    println!("test the_default_panic_hook_is_back_after_the_run ... ok");
    println!("\ntest result: ok. 2 passed; 0 failed");
}
