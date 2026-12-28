pub fn admission(_source:bool,_target:bool,_scope:bool,_known:bool,_wall:bool,_raw:&str)->String {"DENIED".into()}
pub fn target_cas(_target:&str,_source:i64,_approved:i64,_reviewed:i32,_actual:i32,_record:i32,_journal:i32,_parent:&str,_current:&str)->String{"DENIED".into()}
pub fn plan_capacity(_old:i32,_new:i32)->String{"DENIED".into()}
