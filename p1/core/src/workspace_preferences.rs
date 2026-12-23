//! Member-owned UI preferences, not health data or authorization. Same verified
//! ledger/backup path as other member domains; no new schema objects or global cache.
use super::*;
use std::collections::{BTreeMap,HashSet};
#[derive(Clone,Copy,Serialize,Deserialize,PartialEq,Eq,Hash)]
#[serde(rename_all="camelCase")]
enum Card { Bp, Pulse, Weight, Glucose, Temp }
#[derive(Clone,Copy,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase")]
enum View { Trend, Body, Activity }
#[derive(Clone,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorkspacePreferenceChange {
    pub(super) operation:String,
    expected:usize,
    view:View,
    cards:Vec<Card>,
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Event { pub workspace:WorkspacePreferenceChange, at:String }
#[derive(Serialize)]
pub struct WorkspacePreferences {
    revision:usize,
    view:View,
    cards:Vec<Card>,
    #[serde(skip)]
    events:BTreeMap<String,WorkspacePreferenceChange>,
}
impl Default for WorkspacePreferences {
    fn default()->Self {
        Self{revision:0,view:View::Trend,cards:vec![Card::Bp,Card::Pulse,Card::Weight,Card::Glucose],events:BTreeMap::new()}
    }
}
impl WorkspacePreferences {
    pub(super) fn push(&mut self,event:Event)->Result<()> {
        let c=event.workspace;
        if !is_id(&c.operation)||chrono::DateTime::parse_from_rfc3339(&event.at).is_err()
            ||!(4..=6).contains(&c.cards.len())||c.cards.iter().collect::<HashSet<_>>().len()!=c.cards.len()
            ||self.events.contains_key(&c.operation) {
            return Err(error_codes::INPUT_INVALID);
        }
        if c.expected!=self.revision{return Err(error_codes::RECORD_REVISION_CONFLICT);}
        self.view=c.view;self.cards=c.cards.clone();
        self.revision+=1;self.events.insert(c.operation.clone(),c);
        Ok(())
    }
}
pub(super) fn insert(db:&Connection,e:&Event)->Result<()> {
    db.execute("INSERT INTO member_records(operation,payload,original) VALUES(?,?,NULL)",
        params![e.workspace.operation,serde_json::to_string(e).storage()?]).storage()?;
    Ok(())
}
impl Vault {
    pub fn workspace_preferences(&mut self,token:&str,change:Option<WorkspacePreferenceChange>)->Result<WorkspacePreferences>{
        let guard=self.operation_guard(token)?;
        let tx=self.db(token)?.transaction_with_behavior(if change.is_some(){
            rusqlite::TransactionBehavior::Immediate
        }else{rusqlite::TransactionBehavior::Deferred}).storage()?;
        let mut state=member_records::read_ledger(&tx,None)?.6;
        if let Some(c)=change{
            if let Some(prior)=state.events.get(&c.operation){
                if prior!=&c{return Err(error_codes::OPERATION_CONFLICT);}
            }else{
                let e=Event{workspace:c,at:chrono::Utc::now().to_rfc3339()};
                state.push(e.clone())?;
                member_records::ensure(&tx)?;
                insert(&tx,&e)?;
            }
        }
        guard.check()?;
        tx.commit().storage()?;
        guard.check()?;
        Ok(state)
    }
}
