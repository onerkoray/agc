//! Archive of Global Communications, local command line.
use agc::{Request, check, query};
use anyhow::{Result, bail};
use std::{env, io, path::PathBuf};

const HELP: &str = "Archive of Global Communications 0.12.1
agc decode TOKEN
agc [--db FILE] check | summary | places | overrides
agc [--db FILE] series united-kingdom
agc [--db FILE] trace ussr 1953 AC
agc [--db FILE] [--edition 1959|1960] summary | places | overrides | series ID | trace ID YEAR CODE
agc [--db FILE] changes | compare ID
agc [--db FILE] history ID | issues | reconstruct | evidence ID
agc [--db FILE] units | annual UNIT | volume YEAR | panel UNIT | links | bridge
agc [--db FILE] infrastructure | network UNIT | office-issues
agc [--db FILE] traffic UNIT | regions | routes1958 | traffic-issues
agc [--db FILE] reports | local SERIES | restatements | alignment
agc [--db FILE] cables | landings | landing LABEL | companies | cable-events
agc [--db FILE] inventories | offices YEAR | sections YEAR | centrality YEAR | detours YEAR | mergers
agc [--db FILE] gazetteer | locate LABEL | map YEAR | spatial-coverage
agc [--db FILE] straits YEAR | tariffs YEAR | tariff-changes | cable-prices | quote WORDS | wages
Single-edition commands default to 1960. Trace uses the printed column heading. Use places to discover IDs.";

fn run() -> Result<()> {
    let mut a = env::args().skip(1).collect::<Vec<_>>();
    if a.is_empty() || matches!(a[0].as_str(), "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if let [command, token] = &a[..]
        && command == "decode"
    {
        let r = agc::reading::parse(token)?;
        println!(
            "status\tmessages\n{}\t{}",
            r.status,
            r.messages.map(|v| v.to_string()).unwrap_or_default()
        );
        return Ok(());
    }
    let path = if a.first().is_some_and(|s| s == "--db") && a.len() >= 3 {
        let p = PathBuf::from(&a[1]);
        a.drain(..2);
        p
    } else {
        env::current_exe()?.with_file_name("agc.sqlite")
    };
    let issued = if a.first().is_some_and(|s| s == "--edition") && a.len() >= 3 {
        let year = a[1].parse::<u16>()?;
        if !matches!(year, 1959 | 1960)
            || !matches!(
                a[2].as_str(),
                "series" | "trace" | "places" | "summary" | "overrides"
            )
        {
            bail!("{HELP}");
        }
        a.drain(..2);
        year
    } else {
        1960
    };
    let s = a.iter().map(String::as_str).collect::<Vec<_>>();
    let req = match s.as_slice() {
        ["check"] => {
            check(&path)?;
            println!("PASS  AGC format, SQLite integrity and foreign keys.");
            return Ok(());
        }
        ["compare", id] => Request::Compare(id),
        ["history", id] => Request::History(id),
        ["straits", y] => Request::Straits(y),
        ["tariffs", y] => Request::Tariffs(y),
        ["tariff-changes"] => Request::TariffChanges,
        ["cable-prices"] => Request::CablePrices,
        ["quote", w] => Request::Quote(w),
        ["wages"] => Request::Wages,
        ["gazetteer"] => Request::Gazetteer,
        ["locate", label] => Request::Locate(label),
        ["map", y] => Request::Map(y),
        ["spatial-coverage"] => Request::SpatialCoverage,
        ["inventories"] => Request::Inventories,
        ["offices", y] => Request::Offices(y),
        ["sections", y] => Request::Sections(y),
        ["centrality", y] => Request::Centrality(y),
        ["detours", y] => Request::Detours(y),
        ["mergers"] => Request::Mergers,
        ["cables"] => Request::Cables,
        ["landings"] => Request::Landings,
        ["landing", label] => Request::Landing(label),
        ["companies"] => Request::Companies,
        ["cable-events"] => Request::CableEvents,
        ["reports"] => Request::Reports,
        ["local", id] => Request::Local(id),
        ["restatements"] => Request::Restatements,
        ["alignment"] => Request::Alignment,
        ["regions"] => Request::Regions,
        ["traffic", id] => Request::Traffic(id),
        ["traffic-issues"] => Request::TrafficIssues,
        ["routes1958"] => Request::Routes,
        ["infrastructure"] => Request::Infrastructure,
        ["network", id] => Request::Network(id),
        ["office-issues"] => Request::OfficeIssues,
        ["annual", id] => Request::Annual(id),
        ["volume", y] => Request::Volume(y),
        ["panel", id] => Request::Panel(id),
        ["units"] => Request::Units,
        ["bridge"] => Request::Bridge,
        ["links"] => Request::Links,
        ["issues"] => Request::Issues,
        ["reconstruct"] => Request::Reconstruct,
        ["evidence", id] => Request::Evidence(id),
        ["changes"] => Request::Changes,
        ["summary"] => Request::Summary,
        ["places"] => Request::Places,
        ["overrides"] => Request::Overrides,
        ["series", id] => Request::Series(id),
        ["trace", id, y, c] => Request::Trace(id, y.parse()?, c),
        _ => bail!("{HELP}"),
    };
    query(&path, req, issued, io::stdout().lock())
}
fn main() -> Result<()> {
    match run() {
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            Ok(())
        }
        other => other,
    }
}
