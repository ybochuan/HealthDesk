//! Member-owned cycle, lifestyle, oral and meal records. Household stock is an independent account domain.
use super::*;
use crate::error_codes::{INPUT_INVALID as INVALID, RECORD_STATE_CONFLICT as CONFLICT};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};

const SQL: &str = "CREATE TABLE member_records(seq INTEGER PRIMARY KEY, operation TEXT NOT NULL UNIQUE, payload TEXT NOT NULL, original BLOB)";

// Preserve the member record format marker to avoid silently dropping cycle history.
pub(crate) fn base_version(db: &Connection) -> Result<i64> {
    let v: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).storage()?;
    Ok(if matches!(v,11..=15|111..=115|211..=215|311..=315|411..=415|511..=515|611..=615|711..=715|1211..=1215|1311..=1315|1411..=1415|2811..=2815|3011..=3015|1511..=1515|2911..=2915|3111..=3115){v % 100}else{v})
}
pub(crate) fn check_schema(db: &Connection, v: i64) -> Result<()> {
    let present:bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='member_records' AND type='table')",[],|r|r.get(0)).storage()?;
    if present != matches!(v,111..=115|311..=315|511..=515|711..=715|1311..=1315|1511..=1515|2911..=2915|3111..=3115) { return Err(INVALID); }
    Ok(())
}
pub(crate) fn set_base(db: &Connection, v: i64) -> Result<()> {
    let present:bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='member_records' AND type='table')",[],|r|r.get(0)).storage()?;
    let raw:i64=db.query_row("PRAGMA user_version",[],|r|r.get(0)).storage()?;
    db.pragma_update(None,"user_version",v + (if present {100} else {0}) + (if cabinet_links::marked(raw){200}else{0}) + (if ingest_ledger::marked(raw){400}else{0}) + (if ingest_ledger::device_marked(raw){800}else{0}) + (if ingest_ledger::manual_marked(raw){1600}else{0})).storage()
}
pub(super) fn ensure(db: &Connection) -> Result<()> {
    let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).storage()?;
    if !matches!(version,111..=115|311..=315|511..=515|711..=715|1311..=1315|1511..=1515|2911..=2915|3111..=3115) { let base=base_version(db)?;db.execute_batch(SQL).storage()?; set_base(db, base)?; }
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Collection { Cycle }

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Gap { Complete, Missing, Uncertain }
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
struct Period {
    start: String,
    end: Option<String>,
    confirmed: bool,
    gap: Gap,
    notes: String,
    summary: String,
}
impl Period {
    fn valid(&self) -> bool {
        let date = |s: &str| s.len() == 10 && !s.starts_with("0000")
            && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok_and(|v| v.to_string() == s);
        date(&self.start) && self.end.as_ref().is_none_or(|end| date(end) && end >= &self.start)
            && [&self.notes,&self.summary].iter().all(|s| s.chars().count()<=1000 && !s.contains('\0'))
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.end.as_ref().is_none_or(|end| end >= &other.start)
            && other.end.as_ref().is_none_or(|end| end >= &self.start)
    }
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
enum Action { Create, Edit, Void, Restore, Link, Unlink }

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct RecordChange {
    collection: Collection,
    operation: String,
    id: String,
    expected: usize,
    action: Action,
    reason: String,
    // Existing cycle rows serialized these as null. Reject any actual former
    // cabinet content, rather than dropping a private old inventory on recovery.
    lot: Option<serde_json::Value>,
    period: Option<Period>,
    movement: Option<serde_json::Value>,
    target: Option<String>,
    name: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Event { edit: RecordChange, at: String, digest: Option<String> }
#[derive(Clone, Serialize, Default)]
struct Item {
    id: String,
    period: Option<Period>,
    voided: bool,
    links: Vec<String>,
    history: Vec<Event>,
}
#[derive(Serialize, Default)]
pub struct RecordBook { items: Vec<Item>, targets: BTreeMap<String,String> }

fn targets(db: &Connection) -> Result<BTreeMap<String,String>> {
    let mut values=BTreeMap::new();
    for (id,label) in medication::linked_dose_labels(db)? { values.insert(format!("dose:{id}"),label); }
    for (id,label) in episode::symptom_labels(db)? { values.insert(format!("symptom:{id}"),label); }
    for (id,label) in encounter::encounter_labels(db)? { values.insert(format!("encounter:{id}"),label); }
    Ok(values)
}

impl RecordBook {
    fn push(&mut self,event:Event)->Result<()> {
        use Action::*;
        let c=&event.edit;
        let creating=c.action==Create;
        let metadata=matches!(c.action,Create|Edit);
        if !is_id(&c.id)||!is_id(&c.operation)||c.reason.chars().count()>200
            ||c.reason.chars().any(char::is_control)
            || if creating { !c.reason.is_empty() } else { c.reason.trim().is_empty() }
            ||c.period.is_some()!=metadata||c.lot.is_some()||c.movement.is_some()||c.name.is_some()
            ||event.digest.is_some()||c.target.is_some()!=matches!(c.action,Link|Unlink)
            ||chrono::DateTime::parse_from_rfc3339(&event.at).is_err() {
            return Err(INVALID);
        }
        let pos=self.items.iter().position(|r|r.id==c.id);
        if creating==pos.is_some() {return Err(CONFLICT);}
        // Replay and mutation each own a fresh projection; a failed push discards
        // that projection and transaction. Taking the item avoids quadratic
        // history cloning on long member ledgers.
        let mut item=pos.map(|i|std::mem::take(&mut self.items[i])).unwrap_or_else(||Item{id:c.id.clone(),..Default::default()});
        if item.history.len()!=c.expected {return Err(error_codes::RECORD_REVISION_CONFLICT);}
        if item.voided!=(c.action==Restore) {return Err(CONFLICT);}
        match c.action {
            Create|Edit=>{
                let period=c.period.as_ref().ok_or(INVALID)?;
                if !period.valid()||item.period.as_ref()==Some(period) {return Err(INVALID);}
                item.period=Some(period.clone());
            }
            Void=>item.voided=true,
            Restore=>item.voided=false,
            Link|Unlink=>{
                let key=c.target.as_ref().ok_or(INVALID)?;
                let (prefix,id)=key.split_once(':').ok_or(INVALID)?;
                if !is_id(id)||!matches!(prefix,"dose"|"symptom"|"encounter") {return Err(INVALID);}
                if item.links.contains(key)!=(c.action==Unlink) {return Err(CONFLICT);}
                if c.action==Link {item.links.push(key.clone());}
                else {item.links.retain(|v|v!=key);}
            }
        }
        // An edit/restore compares with other active records, not itself.
        if matches!(c.action,Create|Edit|Restore)&&self.items.iter().enumerate().any(|(index,v)|
            Some(index)!=pos&&!v.voided&&v.period.as_ref().zip(item.period.as_ref()).is_some_and(|(a,b)|a.overlaps(b))) {
            return Err(CONFLICT);
        }
        item.history.push(event);
        if let Some(i)=pos {self.items[i]=item;} else {self.items.push(item);}
        Ok(())
    }
}
fn insert(db:&Connection,event:&Event)->Result<()> {
    db.execute("INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
        params![event.edit.operation,serde_json::to_string(event).storage()?]).storage()?;
    Ok(())
}
pub(super) fn insert_life(db:&Connection,event:&lifestyle::LifeEvent)->Result<()> {
    db.execute("INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
        params![event.life.operation,serde_json::to_string(event).storage()?]).storage()?;
    Ok(())
}
// Each payload has its own required field and rejects unknown fields.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredRecord {
    Cycle(Event),
    Lifestyle(lifestyle::LifeEvent),
    Oral(oral::OralEvent),
    Meal(meals::Event),
    Body(body_links::Event),
    Workspace(workspace_preferences::Event),
}
pub(super) fn read_ledger(db:&Connection,dest:Option<&Connection>)->Result<(RecordBook,[u8;32],LifeBook,oral::Ledger,MealBook,BodyLinks,WorkspacePreferences)> {
    let mut body=BodyLinks::default();
    let mut workspace=WorkspacePreferences::default();
    let mut meals=MealBook::default();
    let mut oral=oral::Ledger::default();
    let mut life=LifeBook::default();
    let mut book=RecordBook::default();
    let version:i64=db.query_row("PRAGMA user_version",[],|r|r.get(0)).storage()?;
    if !matches!(version,111..=115|311..=315|511..=515|711..=715|1311..=1315|1511..=1515|2911..=2915|3111..=3115) {return Ok((book,[0;32],life,oral,meals,body,workspace));}
    if let Some(out)=dest {ensure(out)?;}
    let mut seen=HashSet::new();
    let mut hash=Sha256::new();
    let mut q=db.prepare("SELECT operation,payload,original FROM member_records ORDER BY seq").storage()?;
    let mut rows=q.query([]).storage()?;
    while let Some(row)=rows.next().storage()? {
        let raw:String=row.get(1).storage()?;
        let operation:String=row.get(0).storage()?;
        if !seen.insert(operation.clone()) || row.get::<_,Option<Vec<u8>>>(2).storage()?.is_some() {return Err(INVALID);}
        match serde_json::from_str::<StoredRecord>(&raw).map_err(|_|INVALID)? {
            StoredRecord::Cycle(event) => {
                if operation!=event.edit.operation || event.digest.is_some() {return Err(INVALID);}
                hash.update(serde_json::to_vec(&event).storage()?);
                book.push(event.clone())?;
                if let Some(out)=dest {insert(out,&event)?;}
            }
            StoredRecord::Lifestyle(entry) => {
                if operation!=entry.life.operation {return Err(INVALID);}
                hash.update(serde_json::to_vec(&entry).storage()?);
                life.push(entry.clone(),None)?;
                if let Some(out)=dest {insert_life(out,&entry)?;}
            }
            StoredRecord::Oral(event) => {
                if operation!=event.oral.operation {return Err(INVALID);}
                hash.update(serde_json::to_vec(&event).storage()?);
                oral.push(event.clone(),None)?;
                if let Some(out)=dest {oral::insert(out,&event)?;}
            }
            StoredRecord::Body(event) => {
                if operation!=event.body.operation {return Err(INVALID);}
                hash.update(serde_json::to_vec(&event).storage()?);
                body.push(event.clone())?;
                if let Some(out)=dest {body_links::insert(out,&event)?;}
            }
            StoredRecord::Workspace(event) => {
                if operation!=event.workspace.operation {return Err(INVALID);}
                hash.update(serde_json::to_vec(&event).storage()?);
                workspace.push(event.clone())?;
                if let Some(out)=dest {workspace_preferences::insert(out,&event)?;}
            }
            StoredRecord::Meal(event) => {
                if operation!=event.food.operation {return Err(INVALID);}
                hash.update(serde_json::to_vec(&event).storage()?);
                meals.push(event.clone(),None)?;
                if let Some(out)=dest {meals::insert(out,&event)?;}
            }
        }
    }
    Ok((book,hash.finalize().into(),life,oral,meals,body,workspace))
}
pub(crate) fn copy(db:&Connection,dest:Option<&Connection>)->Result<[u8;32]> {
    Ok(read_ledger(db,dest)?.1)
}
impl Vault {
    pub fn member_book(&mut self,token:&str,_kind:Collection)->Result<RecordBook> {
        let guard=self.operation_guard(token)?;
        let db=self.db(token)?;
        let mut book=read_ledger(db,None)?.0;
        book.targets=targets(db)?;
        guard.check()?;
        Ok(book)
    }
    pub fn save_member_record(&mut self,token:&str,change:RecordChange,data:Option<String>)->Result<RecordBook> {
        let guard=self.operation_guard(token)?;
        if data.is_some() {return Err(INVALID);}
        let db=self.db(token)?;
        let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).storage()?;
        let mut book=read_ledger(&tx,None)?.0;
        if let Some(old)=book.items.iter().flat_map(|i|&i.history).find(|e|e.edit.operation==change.operation) {
            if serde_json::to_vec(&old.edit).storage()?!=serde_json::to_vec(&change).storage()? {
                return Err(error_codes::OPERATION_CONFLICT);
            }
            book.targets=targets(&tx)?;
            guard.check()?;
            return Ok(book);
        }
        let today=chrono::Local::now().date_naive().to_string();
        if change.period.as_ref().is_some_and(|p|p.start>today||p.end.as_ref().is_some_and(|d|d>&today))
            ||change.action==Action::Link&&!targets(&tx)?.contains_key(change.target.as_ref().ok_or(INVALID)?) {
            return Err(INVALID);
        }
        let event=Event{edit:change,at:chrono::Utc::now().to_rfc3339(),digest:None};
        book.push(event.clone())?;
        ensure(&tx)?;
        insert(&tx,&event)?;
        book.targets=targets(&tx)?;
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(book)
    }
}

#[cfg(test)]
mod domain_boundary_tests {
    use super::*;

    #[test]
    fn member_record_contract_refuses_old_personal_cabinet() {
        assert!(serde_json::from_str::<Collection>("\"cabinet\"").is_err());
        let row=serde_json::json!({
            "collection":"cabinet","operation":"11111111111111111111111111111111",
            "id":"22222222222222222222222222222222","expected":0,
            "action":"create","reason":"","lot":{
                "category":"medicine","name":"Synthetic Medicine","owner":"Family",
                "batch":"A","purchased":"2026-01-01","opened":"","expires":"2027-12-01",
                "location":"Shelf","unit":"tablet","balance":"4"
            },"period":null,"movement":null,"target":null,"name":null
        });
        assert!(serde_json::from_value::<RecordChange>(row).is_err());
    }

    #[test]
    fn member_cycle_ledger_rejects_old_cabinet_payload() -> Result<()> {
        let db=Connection::open_in_memory().storage()?;
        db.pragma_update(None,"user_version",111).storage()?;
        db.execute_batch(SQL).storage()?;
        let edit=serde_json::json!({
            "collection":"cabinet","operation":"11111111111111111111111111111111",
            "id":"22222222222222222222222222222222","expected":0,"action":"create","reason":"",
            "lot":{"category":"medicine","name":"Synthetic Medicine","owner":"Family","batch":"A",
                "purchased":"2026-01-01","opened":"","expires":"2027-12-01","location":"Shelf","unit":"tablet","balance":"4"},
            "period":null,"movement":null,"target":null,"name":null
        });
        let event=serde_json::json!({"edit":edit,"at":"2026-12-22T00:00:00Z","digest":null});
        db.execute("INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
                   params!["11111111111111111111111111111111",event.to_string()]).storage()?;
        assert!(copy(&db,None).is_err());
        Ok(())
    }

    #[test]
    fn cycle_crud_replay_and_member_backup_stay_separate() -> Result<()> {
        let root=std::env::temp_dir().join(format!("hd-cycle-synthetic-{}",id()?));
        let result=(||{
            let mut vault=Vault::new(root.clone())?;
            let session=vault.unlock(None,"Synthetic pass 123!")?;
            let token=&session.token;
            let create=RecordChange{
                collection:Collection::Cycle,operation:id()?,id:id()?,expected:0,
                action:Action::Create,reason:String::new(),lot:None,movement:None,target:None,name:None,
                period:Some(Period{start:"2001-01-01".into(),end:Some("2001-01-04".into()),
                    confirmed:true,gap:Gap::Complete,notes:"synthetic".into(),summary:String::new()})
            };
            let first=vault.save_member_record(token,create.clone(),None)?;
            assert_eq!(first.items.len(),1);
            assert_eq!(vault.save_member_record(token,create.clone(),None)?.items[0].history.len(),1);
            let mut edit=create.clone();
            edit.action=Action::Edit;edit.operation=id()?;edit.expected=1;edit.reason="corrected".into();
            edit.period.as_mut().unwrap().end=Some("2001-01-05".into());
            let next=vault.save_member_record(token,edit,None)?;
            assert_eq!(next.items[0].history.len(),2);
            let mut forbidden=create.clone();
            forbidden.lot=Some(serde_json::json!({"balance":"1"}));
            forbidden.operation=id()?;
            assert_eq!(vault.save_member_record(token,forbidden,None).err(),Some(INVALID));
            let backup=vault.backup(token,"Synthetic backup 123!")?;
            vault.lock();
            let target=vault.restore(&backup,"Synthetic backup 123!","Synthetic pass 123!")?;
            let restored=vault.unlock(Some(target),"Synthetic pass 123!")?;
            let actual=vault.member_book(&restored.token,Collection::Cycle)?;
            assert_eq!(serde_json::to_value(actual.items).unwrap(),serde_json::to_value(next.items).unwrap());
            Ok(())
        })();
        let _=fs::remove_dir_all(root);
        result
    }

}
