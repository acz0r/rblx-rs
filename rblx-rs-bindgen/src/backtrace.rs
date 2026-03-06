pub fn init() {
    if cfg!(debug_assertions) {
        unsafe { std::env::set_var("RUST_BACKTRACE", "1"); }
    }
}

pub fn handle(callback: impl Fn() -> anyhow::Result<()>) {
    if let Err(err) = callback() {
        clean_panic(err);
    }
}

fn clean_panic(err: anyhow::Error) {
    eprintln!("error: {}", err);
    let mut prev = err.to_string();
    for cause in err.chain().skip(1) {
        let msg = cause.to_string();
        if msg != prev {
            eprintln!("  caused by: {cause}");
        }
        prev = msg;
    }
    if cfg!(debug_assertions) {
        let bt = err.backtrace().to_string();
        let filtered = filter_backtrace(&bt);
        if !filtered.is_empty() {
            eprintln!("\nbacktrace (user frames):\n{filtered}");
        }
    }
    std::process::exit(1);
}

fn filter_backtrace(bt: &str) -> String {
    let mut frames: Vec<Vec<&str>> = Vec::new();

    for line in bt.lines() {
        let trimmed = line.trim_start();
        let is_header = trimmed.chars().next().map_or(false, |c| c.is_ascii_digit())
            && trimmed.contains(": ");

        if is_header {
            frames.push(vec![line]);
        } else if let Some(f) = frames.last_mut() {
            f.push(line);
        }
    }

    let mut include = vec![false; frames.len()];
    for (i, frame) in frames.iter().enumerate() {
        let is_local = frame.iter().any(|l| l.trim().starts_with("at ."));
        if is_local {
            include[i] = true;
            if i > 0 {
                include[i - 1] = true;
            }
        }
    }

    let mut out = String::new();
    for (frame, inc) in frames.iter().zip(include.iter()) {
        if *inc {
            for line in frame {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}
