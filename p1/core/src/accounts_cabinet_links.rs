//! Current-member-only authority bridging the authenticated account cabinet and
//! the member-owned link ledger. Never issue this authority to an account menu.
use super::*;

impl Accounts {
    pub fn oral_lots(&mut self,token:&str)->Result<std::collections::BTreeMap<String,String>>{
        let authority=self.capture_member(token)?;
        let choices=shared_cabinet::active_link_choices(&self.signed()?.db,&authority.guard)?;
        self.revalidate_member(&authority)?;
        Ok(choices)
    }

    pub fn oral_records(&mut self,token:&str,change:Option<OralChange>)->Result<OralBook>{
        let authority=self.capture_member(token)?;
        let result={
            let s=self.signed()?;
            oral::access(s.vault.db(token)?,&s.db,&authority.account,&authority.member,&authority.guard,change)?
        };
        self.revalidate_member(&authority)?;
        Ok(result)
    }

    pub fn cabinet_links(&mut self,token:&str)->Result<CabinetLinks>{
        let authority=self.capture_member(token)?;
        let result={
            let s=self.signed()?;
            cabinet_links::read(s.vault.db(token)?,&s.db,&authority.account,&authority.member,&authority.guard)?
        };
        self.revalidate_member(&authority)?;
        Ok(result)
    }

    pub fn save_cabinet_link(&mut self,token:&str,change:CabinetLinkChange)->Result<CabinetLinks>{
        let authority=self.capture_member(token)?;
        let result={
            let s=self.signed()?;
            cabinet_links::save(s.vault.db(token)?,&s.db,&authority.account,&authority.member,
                &authority.actor,&authority.guard,change)?
        };
        self.revalidate_member(&authority)?;
        Ok(result)
    }
}
