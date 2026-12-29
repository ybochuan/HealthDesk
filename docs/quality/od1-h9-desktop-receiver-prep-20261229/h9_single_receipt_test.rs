// Appended only to an isolated copy of p1/core/src/r3_delivery/tests.rs.
// No new product schema, IPC, network, credential or historical grant.

struct H9SyntheticRoot(std::path::PathBuf);
impl H9SyntheticRoot {
    fn new() -> Result<Self> {
        let root=std::env::temp_dir().join(format!("hd-h9-single-receiver-{}",crate::id()?));
        std::fs::create_dir(&root).storage()?;
        Ok(Self(root))
    }
}
impl Drop for H9SyntheticRoot {
    fn drop(&mut self) { let _=std::fs::remove_dir_all(&self.0); }
}

#[test]
fn h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt() -> Result<()> {
    let scratch=H9SyntheticRoot::new()?;
    let root=scratch.0.join("vault");
    let pass="Synthetic H9 receiver password!";
    let actor="e".repeat(32);
    // Copy the original M3 gram shape into one synthetic manual value/time
    // matching the H9 Android fixture's display input, not its random native
    // identity. The wire is still R0 v1, not OD1. It HAS source revision 1
    // but has NO native operation UUID.
    let mut batch:Value=serde_json::from_slice(include_bytes!("../ingest_contract/m3.json")).unwrap();
    let mut selected=batch["events"][1].clone();
    selected["identity"]["external_id"]=json!("h9-synthetic-record");
    selected["payload"]["value"]=json!("61000.0");
    selected["payload"]["at"]=json!({"utc":"2026-12-29T00:15:00.000Z","offset_min":480,"zone":"Asia/Shanghai"});
    batch["events"]=json!([selected.clone()]);
    batch["batch_id"]=json!("h9-single-gram-fixture");
    let raw=ingest_contract::canonical_bytes(&batch);
    let (canonical,projections,digest)=ingest_contract::validate_device(&raw)?;
    assert_eq!(canonical,batch);
    assert_eq!(selected["payload"]["value"],json!("61000.0"));
    assert_eq!(selected["payload"]["unit"],json!("g"));
    assert_eq!(projections[0]["view"]["kilograms"],json!("61"));
    assert_eq!(projections[0]["view"]["date"],json!("2026-12-29"));
    assert_eq!(selected["revision"],json!(1));
    assert!(selected.get("operationId").is_none());
    let bid=batch["batch_id"].as_str().unwrap();
    let (profile,old_token,gr,tail,original_history,original_receipt)={
        let mut vault=crate::Vault::new(root.clone())?;
        let session=vault.unlock(None,pass)?;
        let guard=vault.operation_guard(&session.token)?;
        let mut grant=grant(&session.profile);
        grant.capture="manual".into();
        grant.source_namespace=ingest_contract::MANUAL_WEIGHT.into();
        assert!(grant.once);
        let db=vault.db(&session.token)?;
        let mut inbox=R3Inbox::default();
        let win=R3Window::new(Duration::from_secs(60))?;
        inbox.bind(win.clone());
        let pending=inbox.upload(db,&guard,&grant,&raw,||Ok(()))?;
        assert_eq!(pending.status,"pending");
        assert_eq!(pending.batch_id,bid);
        assert_eq!(pending.digest,digest);
        assert!(ingest_ledger::history(db,&guard,None,10)?.is_empty());
        assert!(ingest_ledger::receipts(db,&guard,None,10)?.is_empty());
        assert!(!ingest_ledger::device_consumed(db,&scope(&grant)?)?);
        let pending_id=inbox.rows(&grant)?[0].pending_id.clone();
        let preview=inbox.review(&pending_id,&grant)?;
        assert_eq!(preview.events,vec![selected.clone()]);
        assert_eq!(preview.projections,projections);
        // Third native gate is AFTER the member IMMEDIATE transaction committed.
        // Deliberately close the window there: no committed reply may escape.
        let checkpoints=std::cell::Cell::new(0);
        let result=inbox.confirm(db,&guard,&grant,&actor,&pending_id,&preview.ticket,|| {
            checkpoints.set(checkpoints.get()+1);
            if checkpoints.get()==3 {win.close();}
            Ok(())
        });
        assert!(matches!(result,Err(ec::SESSION_LOCKED)));
        assert_eq!(checkpoints.get(),3);
        assert!(inbox.receipt(db,&grant,bid,&digest).is_err());
        let history=ingest_ledger::history(db,&guard,None,10)?;
        let receipts=ingest_ledger::receipts(db,&guard,None,10)?;
        assert_eq!(history.len(),1);
        assert_eq!(receipts.len(),1);
        assert_eq!(history[0].event,selected);
        assert_eq!(history[0].projection,projections[0]);
        assert_eq!(history[0].source_namespace,ingest_contract::MANUAL_WEIGHT);
        assert_eq!(history[0].source_instance,grant.source_instance);
        assert_eq!(history[0].version,1);
        assert!(history[0].device_bound && !history[0].submitter_verified);
        assert_eq!((receipts[0].inserted,receipts[0].revised,receipts[0].unchanged),(1,0,0));
        let tail=ingest_ledger::copy(db,None)?;
        assert!(ingest_ledger::device_consumed(db,&scope(&grant)?)?);
        let h=serde_json::to_value(history).storage()?;
        let r=serde_json::to_value(receipts).storage()?;
        // Full fixture Vault and inbox drop here, not just refreshing the view.
        (session.profile,session.token,grant,tail,h,r)
    };

    let mut reopened=crate::Vault::new(root)?;
    let session=reopened.unlock(Some(profile),pass)?;
    assert_ne!(session.token,old_token);
    assert!(reopened.operation_guard(&old_token).is_err());
    let guard=reopened.operation_guard(&session.token)?;
    let db=reopened.db(&session.token)?;
    let old=scope(&gr)?;
    let hit=ingest_ledger::device_counts(db,&old,&gr.source_namespace,&gr.source_instance,bid,&digest)?.unwrap();
    assert_eq!((hit.inserted,hit.revised,hit.unchanged,hit.replayed),(1,0,0,true));
    assert!(matches!(ingest_ledger::device_counts(db,&old,&gr.source_namespace,&gr.source_instance,bid,&"0".repeat(64)),
        Err(ec::OPERATION_CONFLICT)));
    for (ns,instance) in [("fixture.scale",gr.source_instance.as_str()),
                          (gr.source_namespace.as_str(),"h9-wrong-source")] {
        assert!(ingest_ledger::device_counts(db,&old,ns,instance,bid,&digest)?.is_none());
    }
    // These are synthetic historical lookup locators only, not issued grants.
    let changed_generation=historical_scope(&gr.account_id,&gr.member_id,&gr.binding_id,2)?;
    assert_eq!(old.partition,changed_generation.partition);
    assert!(ingest_ledger::device_consumed(db,&changed_generation)?);
    assert!(ingest_ledger::device_counts(db,&changed_generation,&gr.source_namespace,&gr.source_instance,bid,&digest)?.is_none());
    for origin in [
        historical_scope(&"1".repeat(32),&gr.member_id,&gr.binding_id,1)?,
        historical_scope(&gr.account_id,&"2".repeat(32),&gr.binding_id,1)?,
        historical_scope(&gr.account_id,&gr.member_id,&"3".repeat(32),1)?,
    ] {
        assert_ne!(origin.partition,old.partition);
        assert!(!ingest_ledger::device_consumed(db,&origin)?);
        assert!(ingest_ledger::device_counts(db,&origin,&gr.source_namespace,&gr.source_instance,bid,&digest)?.is_none());
    }

    let mut inbox=R3Inbox::default();
    // Historical counts must not be treated as a live window/response.
    assert!(matches!(inbox.receipt(db,&gr,bid,&digest),Err(ec::SESSION_LOCKED)));
    inbox.bind(R3Window::new(Duration::from_secs(60))?);
    // Existing R3 legacy exact replay on a synthetic window, not OD1 resend.
    let replay=inbox.upload(db,&guard,&gr,&raw,||Ok(()))?;
    assert_eq!(replay,reply("committed",bid,&digest));
    assert_eq!(inbox.receipt(db,&gr,bid,&digest)?,replay);
    let mut renewed=gr.clone();
    renewed.generation=2;
    assert!(inbox.receipt(db,&renewed,bid,&digest).is_err());
    assert!(matches!(inbox.upload(db,&guard,&renewed,&raw,||Ok(())),Err(ec::DEVICE_SCOPE_DENIED)));
    let mut new_batch=batch.clone();
    new_batch["batch_id"]=json!("h9-unproven-new-batch");
    assert!(matches!(inbox.upload(db,&guard,&gr,&ingest_contract::canonical_bytes(&new_batch),||Ok(())),
        Err(ec::DEVICE_SCOPE_DENIED)));
    assert!(inbox.rows(&gr)?.is_empty());
    assert_eq!(ingest_ledger::copy(db,None)?,tail);
    assert_eq!(serde_json::to_value(ingest_ledger::history(db,&guard,None,10)?).storage()?,original_history);
    assert_eq!(serde_json::to_value(ingest_ledger::receipts(db,&guard,None,10)?).storage()?,original_receipt);
    Ok(())
}
