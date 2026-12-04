use std::env;
use std::io::{self, BufRead, Write};

use polyglot_stream_heal::{IncrementalTransducer, TransducerConfig};

fn main() -> io::Result<()> {
    let mut sse_mode = false;
    let mut json_out = false;

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--sse" => sse_mode = true,
            "--json" => json_out = true,
            "-V" | "--version" => {
                println!("polyglot-heal {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-h" | "--help" => {
                println!(
                    "polyglot-heal {} — O(n) incremental LLM stream healer\n\n\
                     USAGE:\n  polyglot-heal [--sse] [--json]\n\n\
                     OPTIONS:\n  --sse      Parse OpenAI / Anthropic / Gemini Server-Sent Event lines\n  \
                     --json     Emit full StreamSnapshot JSON instead of healed Markdown\n  \
                     -V, --version  Print version\n  -h, --help     Print help",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            other => {
                eprintln!("Unknown option: {other} (try --help)");
                std::process::exit(2);
            }
        }
    }

    let mut transducer = IncrementalTransducer::new(TransducerConfig::default());
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        if sse_mode {
            transducer.push_sse_line(&line);
        } else {
            transducer.push_chunk(&line);
            transducer.push_chunk("\n");
        }
    }

    let snap = transducer.snapshot();
    let mut stdout = io::stdout().lock();
    if json_out {
        writeln!(
            stdout,
            "{}",
            serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_string())
        )?;
    } else {
        write!(stdout, "{}", snap.reconstructed_markdown)?;
    }
    Ok(())
}
