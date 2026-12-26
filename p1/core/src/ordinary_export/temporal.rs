//! Native current temporal facts. Never read original CSV/TCX payload names.
use super::*;
use crate::{sleep,activity,routine};
fn moment_range(start:&sleep::Moment,end:&sleep::Moment)->String{
    format!("{} {} → {} {}",start.date,start.time,end.date,end.time)
}
pub(super) fn activity_facts(session:&Session,locale:Locale)->Result<Vec<Fact>>{
    activity::ordinary_export_records(&session.activities)?.into_iter().map(|a|{
        let mut context=format!("{} · {}",moment_range(a.start,a.end),locale.sport_level(a.intensity)?);
        if !a.distance.is_empty(){context.push_str(&format!(" · {} km",a.distance))}
        if !a.steps.is_empty(){context.push_str(&format!(" · {} {}",a.steps,locale.text("运动步数","Exercise steps")))}
        Ok(Fact{row_ref:RowRef::Activity{id:Id::of(a.id),revision:revision(a.revision)?},category:Category::Activity,
            date:a.start.date.clone(),time:a.start.time.clone(),zone:a.start.zone.clone(),offset:Some(a.start.offset),
            metric:locale.sport(a.kind)?.into(),value:a.minutes.to_string(),unit:locale.text("分钟","min").into(),context,
            source:if a.source_imported{"TCX"}else{locale.text("手动记录","Manual entry")}.into(),
            optional:field(OptionalField::Note,a.note),links:vec![],link_id:format!("activity:{}@{}",a.id,a.revision)})
    }).collect()
}
pub(super) fn sleep_and_routine_facts(session:&Session,locale:Locale)->Result<Vec<Fact>>{
    let nights=sleep::ordinary_export_records(&session.sleeps)?;
    let schedule=routine::ordinary_export_records(&session.routines,&nights)?;
    let mut out=Vec::new();
    for day in schedule{
        let source=nights.get(day.source_index).ok_or(ec::RECORD_STATE_CONFLICT)?;
        out.push(Fact{row_ref:RowRef::Routine{day:Day::from_native(day.day)?,plan_operation:Id::of(day.plan_operation),plan_revision:revision(day.plan_revision)?,
            sleep_id:Id::of(source.id),sleep_revision:revision(source.revision)?,
            selection_operation:day.selection.map(|(id,_)|Id::of(id)),
            selection_revision:day.selection.map(|(_,v)|revision(v)).transpose()?},
            category:Category::Routine,date:day.day.into(),time:source.end.time.clone(),zone:source.end.zone.clone(),offset:Some(source.end.offset),
            metric:locale.text("作息","Routine").into(),value:if day.within{locale.text("窗口内","Within window")}else{locale.text("窗口外","Outside window")}.into(),
            unit:String::new(),context:format!("{} → {} ±{} {} · {}",day.bed,day.wake,day.window,locale.text("分钟","min"),moment_range(source.start,source.end)),
            source:locale.text("睡眠","Sleep").into(),optional:vec![],links:vec![format!("sleep:{}",source.id)],link_id:format!("routine:{}",day.day)});
    }
    for s in nights{
        out.push(Fact{row_ref:RowRef::Sleep{id:Id::of(s.id),revision:revision(s.revision)?},category:Category::Sleep,
            date:s.end.date.clone(),time:s.end.time.clone(),zone:s.end.zone.clone(),offset:Some(s.end.offset),
            metric:match s.kind{"night"=>locale.text("主睡眠","Main sleep"),"nap"=>locale.text("午睡","Nap"),_=>return Err(ec::INPUT_INVALID)}.into(),
            value:s.minutes.to_string(),unit:locale.text("分钟","min").into(),context:moment_range(s.start,s.end),
            source:if s.source_imported{"CSV"}else{locale.text("手动记录","Manual entry")}.into(),
            optional:field(OptionalField::Note,s.note),links:vec![],link_id:format!("sleep:{}",s.id)});
    }
    Ok(out)
}
