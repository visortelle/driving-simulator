//! The district generator's command: `district-gen <description.toml> <network pack>` writes the network pack of a
//! described district (creating its folder) and prints what it holds and its fingerprint.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [description, out] = args.as_slice() else {
        eprintln!("usage: district-gen <description.toml> <network pack>");
        return ExitCode::FAILURE;
    };
    let result = std::fs::read_to_string(description)
        .map_err(|e| format!("cannot read {description}: {e}"))
        .and_then(|text| district_gen::generate_from_toml(&text))
        .and_then(|network| {
            if let Some(folder) = std::path::Path::new(out).parent() {
                std::fs::create_dir_all(folder)
                    .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
            }
            std::fs::write(out, road_network::pack::pack(&network))
                .map_err(|e| format!("cannot write {out}: {e}"))?;
            Ok(network)
        });
    match result {
        Ok(network) => {
            println!(
                "{out}: {} lanes, {} junction paths in {} junctions, {} signs, {} routes; fingerprint {:016x}",
                network.lanes.len(),
                network.connectors.len(),
                network.junctions.len(),
                network.signs.len(),
                network.routes.len(),
                road_network::pack::fingerprint(&network)
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("district-gen: {description}: {error}");
            ExitCode::FAILURE
        }
    }
}
