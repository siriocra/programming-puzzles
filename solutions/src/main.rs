//! Called by the `puzzle` CLI; you normally don't run this yourself.
use std::process::ExitCode;

fn main() -> ExitCode {
    // Unfinished parts use todo!(); don't print a panic trace for those.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !info.payload().downcast_ref::<&str>().is_some_and(|m| m.starts_with("not yet implemented")) {
            default_hook(info);
        }
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["test", puzzle, rest @ ..] => {
            let only = rest.first().and_then(|p| p.parse().ok());
            let mut r = solutions::Report::default();
            solutions::test_puzzle(puzzle, only, &mut r);
            println!("{} passed, {} failed, {} skipped, {} known failures", r.passed, r.failed, r.skipped, r.known);
            if r.failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        ["solve", puzzle, part, input] => {
            let Some(solve) = part.parse().ok().and_then(|p| solutions::lookup(puzzle, p)) else {
                eprintln!("no solution for {puzzle}, run `new` first");
                return ExitCode::FAILURE;
            };
            let Ok(input) = solutions::read_input(input.as_ref()) else {
                eprintln!("cannot read {input}");
                return ExitCode::FAILURE;
            };
            // \u{1} separates the answer from anything the solution printed.
            let answer = solve(&input);
            print!("\u{1}{answer}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("use `cargo puzzle`");
            ExitCode::FAILURE
        }
    }
}
