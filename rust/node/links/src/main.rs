//! CIRISServer's own command line, for the three things an owner does in the measurements F1 and F2 of
//! `design/briefs/NODE.md`, part 6: `owner identity create ...`, `owner claim ...` and `owner login ...`.
//!
//! The arguments are handed to the server's `cli_entry::run_cli` as they are. Every other first word is refused
//! here, so this program never starts a node: `harness/links_node.py` starts the nodes, with the program of the
//! module.

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !matches!(args.first().map(String::as_str), Some("identity" | "claim" | "login")) {
        anyhow::bail!("owner identity create ...|claim ...|login ...: CIRISServer's own words for each, and no other");
    }
    let runtime = ciris_server::node_runtime::build("study-node-owner")?;
    let workers = ciris_server::node_runtime::worker_threads();
    let result = runtime.block_on(ciris_server::cli_entry::run_cli(args, workers));
    // As the server's own `main` ends: a thread parked in a read does not hold the process open.
    runtime.shutdown_timeout(std::time::Duration::from_secs(5));
    result
}
