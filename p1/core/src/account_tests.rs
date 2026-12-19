#[test]
fn account_and_member_boundaries()->Result<()>{
 let dir=folder();
 let mut a=Accounts::new(dir.0.clone())?;
 let family=a.authenticate("林晓",PASS,true)?;
 assert_eq!(family.members.len(),1);
 let me=&family.members[0].id;
 let s=a.enter(&family.token,me)?;
 let entry=sample();
 a.current()?.add(&s.token,entry.clone())?;
 let menu=a.leave(&s.token)?;
 assert!(a.current()?.add(&s.token,sample()).is_err());
 assert!(a.enter(&family.token,me).is_err());
 let updated=a.add_member(&menu.token,"小明","child","", "")?;
 assert_eq!(updated.members.len(),2);
 assert!(a.add_member(&updated.token,"小明","child","","").is_err());
 let child=a.enter(&updated.token,&updated.members[1].id)?;
 assert!(child.entries.is_empty());
 assert!(a.current()?.add(&s.token,sample()).is_err());
 a.logout();
 assert!(a.enter(&updated.token,me).is_err());
 assert!(a.authenticate("林晓",PASS,true).is_err());
 assert!(a.authenticate("林晓",BK,false).is_err());
 let other=a.authenticate("Alice",PASS,true)?;
 assert!(a.enter(&other.token,me).is_err());
 a.logout();
 assert!(a.authenticate("ALICE",PASS,true).is_err());
 let mut a=Accounts::new(dir.0.clone())?;
 let f=a.authenticate("林晓",PASS,false)?;
 assert_eq!(f.members.len(),2);
 assert_eq!(a.enter(&f.token,me)?.entries,vec![entry]);
 Ok(())
}
#[test]
fn old_profile_import_is_a_copy()->Result<()>{
 let dir=folder();
 let mut old=Vault::new(dir.0.clone())?;
 let s=old.unlock(None,PASS)?;
 let e=sample();
 old.add(&s.token,e.clone())?;
 old.lock();
 let path=old.path(&s.profile,false)?;
 let before=fs::read(&path).unwrap();
 let mut a=Accounts::new(dir.0.clone())?;
 let f=a.authenticate("Tester",BK,true)?;
 assert!(a.add_member(&f.token,"A","legacy",&s.profile,BK).is_err());
 let f=a.add_member(&f.token,"A","legacy",&s.profile,PASS)?;
 assert_eq!(a.enter(&f.token,&f.members[1].id)?.entries,vec![e]);
 assert_eq!(fs::read(path).unwrap(),before);
 Ok(())
}
