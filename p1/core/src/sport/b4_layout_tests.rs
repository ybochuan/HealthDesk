//! T03-B4 fixture-only marker and layout rejection proof, never a production gate.
use super::*;
use std::collections::BTreeSet;

const BAD:&str=error_codes::RESTORE_SCHEMA_UNSUPPORTED;

fn raw(db:&Connection)->Result<i64>{
    db.pragma_query_value(None,"user_version",|r|r.get(0)).storage()
}

// Reproduce the existing opener's marker predicate exactly. Not a formal
// sport marker assignment or a second production schema policy.
fn fixture_marker_known(v:i64)->bool {
    (1..=15).contains(&v)||(111..=115).contains(&v)||(211..=215).contains(&v)
        ||(311..=315).contains(&v)||ingest_ledger::marked(v)
}
fn fixture_layout_gate(db:&Connection)->Result<()> {
    let v=raw(db)?;
    if !fixture_marker_known(v){return Err(BAD);}
    // Only the known synthetic main connection; no shadow or attached schema.
    if db.prepare("SELECT 1 FROM temp.sqlite_schema").storage()?.exists([]).storage()?
        ||db.prepare("SELECT 1 FROM pragma_database_list WHERE name NOT IN ('main','temp')").storage()?.exists([]).storage()?{
        return Err(BAD);
    }
    p4_weather_history::scope_v2::reject_legacy_header(db)?;
    p4_weather_history::layout(db)?;
    member_records::check_schema(db,v)?;
    cabinet_links::check_schema(db,v)?;
    ingest_ledger::check_schema(db,v)?;
    // The old opener does not yet recognize this reserved namespace. A
    // strict precommit fixture proof must refuse any unmarked sport object
    // regardless of case, kind, content, or attached owner.
    if schema_objects(db)?.iter().any(|(_,name,table,_)|
        name.to_ascii_lowercase().starts_with("sport_")||table.to_ascii_lowercase().starts_with("sport_")){
        return Err(BAD);
    }
    Ok(())
}

#[test]
fn t03_b4_marker_inventory_is_exact_and_nonoverlapping() -> Result<()> {
    let db=Connection::open_in_memory().storage()?;
    let mut expected:BTreeSet<i64>=(1..=10).collect();
    for base in 11..=15 {
        for records in [0,100] {
            for cabinet in [0,200] {
                for ingest in [0,400,1200,2800] {
                    let v=base+records+cabinet+ingest;
                    assert!(expected.insert(v));
                    db.pragma_update(None,"user_version",v).storage()?;
                    assert_eq!(member_records::base_version(&db)?,base);
                    assert_eq!(cabinet_links::marked(v),cabinet!=0);
                    assert_eq!(ingest_ledger::marked(v),ingest!=0);
                    assert_eq!(ingest_ledger::device_marked(v),ingest>=1200);
                    assert_eq!(ingest_ledger::manual_marked(v),ingest==2800);
                }
            }
        }
    }
    assert_eq!(expected.len(),90);
    let actual:BTreeSet<_>=(-1..=6400).filter(|v|fixture_marker_known(*v)).collect();
    assert_eq!(actual,expected);
    for v in expected.iter() {
        // A proposed +3200 namespace is only a non-collision check. Do not allocate it.
        assert!(!fixture_marker_known(v+3200));
    }
    for invalid in [i64::MIN, i64::MAX,0,16,110,216,811,1611,2411,3200,3211] {
        assert!(!fixture_marker_known(invalid));
    }
    Ok(())
}

#[test]
fn t03_b4_unmarked_sport_layout_is_a_known_live_open_gap_not_copy_permission() -> Result<()> {
    let path=std::env::temp_dir().join(format!("healthdesk-b4-{}",id()?));
    let pass="B4 synthetic password";
    let result=(||{
        let mut db=open(&path,pass,true,false)?;
        assert_eq!(raw(&db)?,11);
        let clean=profile_schema(Connection::open_in_memory().storage()?,true,false)?;
        fixture_layout_gate(&db)?;
        // Intentionally malformed isolated fixture: even empty unmarked draft
        // tables and a case-varied reserved object must block future sport commit.
        let tx=db.transaction().storage()?;
        tx.execute_batch(PROPOSAL).storage()?;
        tx.execute_batch("CREATE TABLE SpOrT_unmarked_fixture(value TEXT); INSERT INTO SpOrT_unmarked_fixture VALUES('synthetic sentinel');").storage()?;
        assert_eq!(raw(&tx)?,11);
        tx.commit().storage()?;
        let before_schema=schema_objects(&db)?;
        assert_eq!(fixture_layout_gate(&db).err(),Some(BAD));
        assert_eq!(same_layout(&db,&clean).err(),Some(BAD));
        assert_eq!(db.query_row("SELECT value FROM SpOrT_unmarked_fixture",[],|r|r.get::<_,String>(0)).storage()?,"synthetic sentinel");
        drop(db);
        let before=fs::read(&path).storage()?;
        // Record the legacy live-open gap honestly: the present old opener
        // trusts the old marker and does not reject an unmarked sport namespace.
        let check=open(&path,pass,false,true)?;
        assert_eq!(raw(&check)?,11);
        assert_eq!(schema_objects(&check)?,before_schema);
        assert_eq!(fixture_layout_gate(&check).err(),Some(BAD));
        assert_eq!(same_layout(&check,&clean).err(),Some(BAD));
        drop(check);
        assert_eq!(fs::read(&path).storage()?,before);
        Ok(())
    })();
    discard_created(&path);
    result
}

#[test]
fn t03_b4_incomplete_layout_and_unknown_marker_are_refused_without_fixture_writes() -> Result<()> {
    let mut db=profile_schema(Connection::open_in_memory().storage()?,true,false)?;
    let before=schema_objects(&db)?;
    fixture_layout_gate(&db)?;
    for marker in [111,211,311,411,1211,2811,3211,6411] {
        let tx=db.transaction().storage()?;
        tx.pragma_update(None,"user_version",marker).storage()?;
        let tampered=schema_objects(&tx)?;
        assert!(fixture_layout_gate(&tx).is_err(),"marker {marker}");
        assert_eq!(raw(&tx)?,marker);
        assert_eq!(schema_objects(&tx)?,tampered);
        tx.rollback().storage()?;
    }
    // Real existing member-record layout and marker are compatible.
    let tx=db.transaction().storage()?;
    member_records::ensure(&tx)?;
    assert_eq!(raw(&tx)?,111);
    fixture_layout_gate(&tx)?;
    tx.rollback().storage()?;
    for ddl in ["CREATE VIEW SpOrT_fixture_view AS SELECT 1",
                "CREATE TEMP TABLE sport_hidden_fixture(value TEXT)",
                "CREATE TEMP VIEW member_archive_scope_hidden AS SELECT 1"] {
        let tx=db.transaction().storage()?;
        tx.execute_batch(ddl).storage()?;
        assert_eq!(fixture_layout_gate(&tx).err(),Some(BAD));
        tx.rollback().storage()?;
    }
    assert_eq!(schema_objects(&db)?,before);
    assert_eq!(raw(&db)?,11);
    fixture_layout_gate(&db)?;
    Ok(())
}

#[test]
fn t03_b4_w12_live_layout_and_archive_scope_are_not_interchangeable() -> Result<()> {
    let mut db=profile_schema(Connection::open_in_memory().storage()?,true,false)?;
    assert_eq!(raw(&db)?,11);
    let tx=db.transaction().storage()?;
    p4_weather_history::create(&tx)?;
    assert!(p4_weather_history::layout(&tx)?);
    assert_eq!(raw(&tx)?,11);
    fixture_layout_gate(&tx)?;
    tx.commit().storage()?;
    let before=schema_objects(&db)?;
    let tx=db.transaction().storage()?;
    tx.execute_batch("DROP TABLE weather_context_link_v1").storage()?;
    assert!(fixture_layout_gate(&tx).is_err());
    tx.rollback().storage()?;
    let tx=db.transaction().storage()?;
    tx.execute_batch("CREATE TABLE MeMbEr_ArChIvE_sCoPe_future(slot INTEGER)") .storage()?;
    assert_eq!(p4_weather_history::scope_v2::reject_legacy_header(&tx).err(),Some(BAD));
    assert_eq!(fixture_layout_gate(&tx).err(),Some(BAD));
    tx.rollback().storage()?;
    assert_eq!(schema_objects(&db)?,before);
    fixture_layout_gate(&db)?;
    Ok(())
}
