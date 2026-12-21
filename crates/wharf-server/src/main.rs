use std::process::ExitCode;

use wharf_server::ServerProgram;

fn main() -> ExitCode {
    ServerProgram::run()
}
