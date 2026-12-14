//! Read-only queries over an existing AGC v12 database.
pub mod reading;
use anyhow::{Result, ensure};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use std::{io::Write, path::Path};
fn open(path: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")?;
    ensure!(
        db.query_row("PRAGMA application_id", [], |r| r.get::<_, i32>(0))? == 1095189297
            && db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? == 12,
        "unexpected database or version"
    );
    Ok(db)
}
pub fn check(path: &Path) -> Result<()> {
    let db = open(path)?;
    ensure!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))? == "ok",
        "integrity failure"
    );
    ensure!(
        !db.prepare("PRAGMA foreign_key_check")?.exists([])?,
        "foreign key failure"
    );
    Ok(())
}
pub enum Request<'a> {
    Traffic(&'a str),
    Inventories,
    Straits(&'a str),
    Tariffs(&'a str),
    TariffChanges,
    CablePrices,
    Quote(&'a str),
    Wages,
    Gazetteer,
    Locate(&'a str),
    Map(&'a str),
    SpatialCoverage,
    Offices(&'a str),
    Sections(&'a str),
    Centrality(&'a str),
    Detours(&'a str),
    Mergers,
    Cables,
    Landings,
    Landing(&'a str),
    Companies,
    CableEvents,
    Reports,
    Local(&'a str),
    Restatements,
    Alignment,
    Regions,
    Routes,
    TrafficIssues,
    Network(&'a str),
    Infrastructure,
    OfficeIssues,
    Annual(&'a str),
    Volume(&'a str),
    Units,
    Links,
    Bridge,
    Panel(&'a str),
    Summary,
    Places,
    Series(&'a str),
    Trace(&'a str, u16, &'a str),
    Overrides,
    Compare(&'a str),
    Changes,
    History(&'a str),
    Issues,
    Reconstruct,
    Evidence(&'a str),
}
pub fn query(path: &Path, request: Request<'_>, issued: u16, mut out: impl Write) -> Result<()> {
    let db = open(path)?;
    let direct = matches!(
        request,
        Request::Offices(_)
            | Request::Sections(_)
            | Request::Centrality(_)
            | Request::Detours(_)
            | Request::Locate(_)
            | Request::Tariffs(_)
            | Request::Straits(_)
            | Request::Quote(_)
            | Request::Map(_)
            | Request::Landing(_)
            | Request::Local(_)
            | Request::Traffic(_)
            | Request::Network(_)
            | Request::Annual(_)
            | Request::Panel(_)
            | Request::Volume(_)
            | Request::History(_)
            | Request::Evidence(_)
    );
    let (sql, id, year, code) = match request {
        Request::Traffic(id) => (
            "SELECT * FROM traffic WHERE unit=?1 ORDER BY reference,volume",
            id,
            0,
            "",
        ),
        Request::Straits(y) => (
            "SELECT * FROM straits WHERE edition=?1 ORDER BY heading,item",
            y,
            0,
            "",
        ),
        Request::Tariffs(y) => (
            "SELECT * FROM tariff_evidence WHERE edition=?1 ORDER BY rule_id",
            y,
            0,
            "",
        ),
        Request::TariffChanges => (
            "SELECT * FROM tariff_change ORDER BY panel,component,edition",
            "",
            0,
            "",
        ),
        Request::CablePrices => ("SELECT * FROM cable_price ORDER BY route_id", "", 0, ""),
        Request::Wages => (
            "SELECT * FROM wage_equivalent ORDER BY words,route_id,wage_source",
            "",
            0,
            "",
        ),
        Request::Quote(w) => {
            let n = w.parse::<u16>()?;
            ensure!(
                (1..=1000).contains(&n) && n.to_string() == w,
                "Use 1 to 1000 charged words"
            );
            (
                "SELECT route_id,market,first_place,second_place,CAST(?1 AS INTEGER) AS words,word_halfpence,fixed_halfpence,word_halfpence*?1+coalesce(fixed_halfpence,0) AS total_halfpence,(word_halfpence*?1+coalesce(fixed_halfpence,0))/2.0 AS total_pence FROM cable_price WHERE status='priced' ORDER BY route_id",
                w,
                0,
                "",
            )
        }
        Request::Gazetteer => ("SELECT * FROM gazetteer ORDER BY label", "", 0, ""),
        Request::Locate(l) => (
            "SELECT * FROM geo_places WHERE label=?1 COLLATE NOCASE OR modern_name=?1 COLLATE NOCASE ORDER BY edition",
            l,
            0,
            "",
        ),
        Request::Map(y) => (
            "SELECT * FROM geo_edges WHERE edition=?1 ORDER BY a,b",
            y,
            0,
            "",
        ),
        Request::SpatialCoverage => (
            "SELECT * FROM geo_coverage ORDER BY edition,region",
            "",
            0,
            "",
        ),
        Request::Inventories => (
            "SELECT * FROM atlas_series ORDER BY edition,sector",
            "",
            0,
            "",
        ),
        Request::Offices(y) => (
            "SELECT * FROM atlas_register WHERE edition=?1 ORDER BY sector,slot",
            y,
            0,
            "",
        ),
        Request::Sections(y) => (
            "SELECT * FROM atlas_sections WHERE edition=?1 ORDER BY heading,item",
            y,
            0,
            "",
        ),
        Request::Centrality(y) => (
            "SELECT * FROM atlas_vertex WHERE edition=?1 ORDER BY separated_pairs DESC,label",
            y,
            0,
            "",
        ),
        Request::Detours(y) => (
            "SELECT * FROM atlas_detour WHERE edition=?1 ORDER BY a,b",
            y,
            0,
            "",
        ),
        Request::Mergers => (
            "SELECT * FROM atlas_mergers ORDER BY formation_date,predecessor",
            "",
            0,
            "",
        ),
        Request::Cables => (
            "SELECT * FROM cable_inventory ORDER BY pdf_page,ordinal",
            "",
            0,
            "",
        ),
        Request::Landings => (
            "SELECT * FROM cable_landings ORDER BY separated_pairs DESC,label",
            "",
            0,
            "",
        ),
        Request::Landing(label) => (
            "SELECT * FROM cable_inventory WHERE ?1 COLLATE NOCASE IN (terminal_a,terminal_b,via1,via2) ORDER BY pdf_page,ordinal",
            label,
            0,
            "",
        ),
        Request::Companies => ("SELECT * FROM cable_totals ORDER BY company_id", "", 0, ""),
        Request::CableEvents => (
            "SELECT * FROM cable_notices ORDER BY event_date,source_id,pdf_page,ordinal",
            "",
            0,
            "",
        ),
        Request::Reports => ("SELECT * FROM report ORDER BY series,edition", "", 0, ""),
        Request::Local(id) => (
            "SELECT * FROM local_returns WHERE series=?1 ORDER BY area,first_year,metric,edition",
            id,
            0,
            "",
        ),
        Request::Restatements => (
            "SELECT * FROM restatements ORDER BY series,area,first_year,metric",
            "",
            0,
            "",
        ),
        Request::Alignment => (
            "SELECT * FROM alignment ORDER BY series,first_year,metric,volume,scenario",
            "",
            0,
            "",
        ),
        Request::Regions => ("SELECT * FROM region_coverage ORDER BY region", "", 0, ""),
        Request::Routes => ("SELECT * FROM routes1958 ORDER BY page,slot", "", 0, ""),
        Request::TrafficIssues => (
            "SELECT * FROM traffic WHERE reconciliation='discrepancy' ORDER BY volume,page,side,slot",
            "",
            0,
            "",
        ),
        Request::Network(id) => (
            "SELECT * FROM network WHERE unit=?1 ORDER BY reference,volume",
            id,
            0,
            "",
        ),
        Request::Infrastructure => ("SELECT * FROM network_coverage ORDER BY volume", "", 0, ""),
        Request::OfficeIssues => (
            "SELECT * FROM network WHERE office_status IN ('disagree','partial') ORDER BY volume,page,side,slot",
            "",
            0,
            "",
        ),
        Request::Units => (
            "SELECT unit,label,kind,min(reference) AS first_year,max(reference) AS last_year,count(domestic) AS totals FROM annual_panel GROUP BY unit,label,kind ORDER BY label",
            "",
            0,
            "",
        ),
        Request::Annual(id) => (
            "SELECT * FROM annual WHERE unit=?1 ORDER BY reference,volume",
            id,
            0,
            "",
        ),
        Request::Volume(y) => (
            "SELECT * FROM annual WHERE volume=?1 ORDER BY page,side,slot",
            y,
            0,
            "",
        ),
        Request::Panel(id) => (
            "SELECT * FROM annual_panel WHERE unit=?1 ORDER BY reference",
            id,
            0,
            "",
        ),
        Request::Links => (
            "SELECT * FROM transition ORDER BY first_volume,prior,successor",
            "",
            0,
            "",
        ),
        Request::Bridge => ("SELECT * FROM continuity ORDER BY historical", "", 0, ""),
        Request::History(id) => (
            "SELECT year,charged,exempt,total,check_total,sum_residual,comparison,page,check_page FROM history WHERE id=?1 ORDER BY year",
            id,
            0,
            "",
        ),
        Request::Issues => (
            "SELECT id,year,total,check_total,sum_residual,comparison,page,check_page FROM history WHERE comparison='discrepancy' OR sum_residual<>0 ORDER BY year,id",
            "",
            0,
            "",
        ),
        Request::Reconstruct => (
            "SELECT * FROM reconstruction ORDER BY id,code,scenario",
            "",
            0,
            "",
        ),
        Request::Evidence(id) => (
            "SELECT * FROM evidence_1958 WHERE id=?1 ORDER BY source,code,page,locator",
            id,
            0,
            "",
        ),
        Request::Changes => (
            "SELECT id,reference,measure,before_messages,after_messages,delta FROM comparison WHERE outcome='changed' ORDER BY id",
            "",
            0,
            "",
        ),
        Request::Compare(id) => (
            "SELECT * FROM comparison WHERE id=coalesce((SELECT id FROM link WHERE prior_id=?2),?2) ORDER BY reference,measure",
            id,
            0,
            "",
        ),
        Request::Summary => (
            "SELECT * FROM coverage WHERE edition=?1 ORDER BY region",
            "",
            0,
            "",
        ),
        Request::Places => (
            "SELECT id,name,region FROM place WHERE edition=?1 ORDER BY id",
            "",
            0,
            "",
        ),
        Request::Series(id) => (
            "SELECT heading,reference,code,measure,raw,messages,status,period,page FROM cell WHERE edition=?1 AND id=?2 ORDER BY heading,code",
            id,
            0,
            "",
        ),
        Request::Trace(id, y, c) => (
            "SELECT * FROM evidence WHERE edition=?1 AND id=?2 AND heading=?3 AND code=?4",
            id,
            y,
            c,
        ),
        Request::Overrides => (
            "SELECT id,page,heading,code,raw,ocr FROM cell WHERE edition=?1 AND review='visual_override' ORDER BY page,id,heading,code",
            "",
            0,
            "",
        ),
    };
    let mut st = db.prepare(sql)?;
    let key = match issued {
        1959 => "un-syb11-t149",
        1960 => "un-syb12-t145",
        _ => anyhow::bail!("unknown edition"),
    };
    let vals: [&dyn rusqlite::ToSql; 4] = [if direct { &id } else { &key }, &id, &year, &code];
    let cols = st.column_count();
    writeln!(out, "{}", st.column_names().collect::<Vec<_>>().join("\t"))?;
    let mut cursor = st.query(&vals[..st.parameter_count()])?;
    let mut count = 0;
    while let Some(row) = cursor.next()? {
        for i in 0..cols {
            if i != 0 {
                write!(out, "\t")?;
            }
            match row.get_ref(i)? {
                ValueRef::Null => (),
                ValueRef::Integer(n) => write!(out, "{n}")?,
                ValueRef::Real(n) => write!(out, "{n}")?,
                ValueRef::Text(t) => write!(
                    out,
                    "{}",
                    std::str::from_utf8(t)?.replace(['\t', '\n', '\r'], " ")
                )?,
                ValueRef::Blob(_) => anyhow::bail!("unexpected binary column"),
            }
        }
        writeln!(out)?;
        count += 1;
    }
    ensure!(
        count > 0,
        "no matching rows. Check the identifier, printed column and combined codes."
    );
    Ok(())
}
