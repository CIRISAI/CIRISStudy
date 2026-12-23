//! The program: a CIRISServer node with the Study adapter, as CIRISStatus is a node with its own.
//!
//! `ciris-study-node [--home <path>] [--key-id <name>] [--listen <host:port>] [--bootstrap <host:port>[,...]|none]`.
//! The flags are CIRISServer's own and are read by its own parser. With `--bootstrap none` the node dials no one.

use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let runtime = ciris_server::node_runtime::build("ciris-study-node")?;
    runtime.block_on(async move {
        ciris_server::init_tracing_with(Some(&ciris_server::log_dir_from_args(&args)));
        let (home, key_id, _diagnostics) = ciris_server::parse_serve_flags(None, args.into_iter())?;
        let cfg = ciris_server::ServerConfig::from_home(home, key_id)?;
        ciris_server::serve_with_adapter(cfg, Arc::new(ciris_study_node::Study::new())).await
    })
}
