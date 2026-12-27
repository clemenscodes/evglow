mod arguments;
mod composition;
mod report;
mod service;

use arguments::Arguments;
use clap::Parser;
use report::Report;
use std::io::{self, stderr, stdout};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let arguments = Arguments::parse();
    let report = Report::from(arguments);
    report.try_write_text(stdout(), stderr())
}
