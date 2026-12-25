use std::env;
use std::process;

use ch12_grep::Config;

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("err while getting arguments: {err}");
        process::exit(1);
    });

    println!("search: {}", config.query);
    println!("target file: {}", config.file_path);

    if let Err(e) = ch12_grep::run(config) {
        eprintln!("app error: {e}");
        process::exit(1);
    }
}
