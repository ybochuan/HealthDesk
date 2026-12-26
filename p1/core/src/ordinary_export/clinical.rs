//! Native current clinical facts, selected optional originals and typed associations.
use super::*;
use crate::{episode,encounter,medication};

fn linked_id(domain:&str,id:&str,rev:usize)->String{format!("{domain}:{id}@{rev}")}
fn in_range(day:&str,s:&OrdinaryExportSelectionV1)->bool{day>=s.from.as_str()&&day<=s.to.as_str()}
pub(super) fn episode_facts(session:&Session,s:&OrdinaryExportSelectionV1)->Result<Vec<Fact>>{
    let locale=s.locale;
    let mut out=Vec::new();
    for c in episode::ordinary_export_records(&session.episodes)?{
        let episode::Episode::Course{name,source,start,end,note}=c.course.row else{return Err(ec::INPUT_INVALID)};
        if start.as_str()>s.to.as_str()||end.as_ref().is_some_and(|d|d.as_str()<s.from.as_str()){continue}
        let id=linked_id("episode",c.course.id,c.course.revision);
        out.push(Fact{row_ref:RowRef::Episode{id:Id::of(c.course.id),revision:revision(c.course.revision)?},
            category:Category::Episode,date:if start.as_str()<s.from.as_str(){s.from.as_str().into()}else{start.clone()},
            time:String::new(),zone:String::new(),offset:None,metric:name.clone(),
            value:if let Some(end)=end.as_ref().filter(|d|d.as_str()<=s.to.as_str()){format!("{} {end}",locale.text("已结束","Ended"))}else{locale.text("持续中","Ongoing").into()},
            unit:String::new(),context:if start.as_str()<s.from.as_str(){locale.text("从范围前延续","Started before range")}else{locale.text("发病","Onset")}.into(),
            source:match source.as_str(){"self"=>locale.text("个人自述","Self-reported"),"visit"=>locale.text("就诊记录","Visit record"),_=>return Err(ec::INPUT_INVALID)}.into(),
            optional:field(OptionalField::Note,note),links:vec![],link_id:id.clone()});
        for p in c.points{
            let episode::Episode::Symptom{name,date,time,zone,offset,level,note,..}=p.row else{return Err(ec::INPUT_INVALID)};
            if !in_range(date,s){continue}
            out.push(Fact{row_ref:RowRef::Symptom{id:Id::of(p.id),revision:revision(p.revision)?},category:Category::Episode,
                date:date.clone(),time:time.clone(),zone:zone.clone(),offset:Some(*offset),metric:name.clone(),
                value:match level.as_str(){"unknown"=>locale.text("未注明","Unspecified"),"mild"=>locale.text("轻微","Mild"),
                    "moderate"=>locale.text("中等","Moderate"),"severe"=>locale.text("明显","Pronounced"),"gone"=>locale.text("已缓解","Resolved"),_=>return Err(ec::INPUT_INVALID)}.into(),
                unit:String::new(),context:locale.text("症状","Symptom").into(),source:locale.text("个人自述","Self-reported").into(),
                optional:field(OptionalField::Note,note),links:vec![id.clone()],link_id:linked_id("symptom",p.id,p.revision)});
        }
    }
    Ok(out)
}
fn optional_label(fields:&mut Vec<(OptionalField,String)>,field:OptionalField,label:&str,raw:&str){
    if !raw.is_empty(){fields.push((field,format!("{label} · {raw}")))}
}
pub(super) fn encounter_and_medication_facts(session:&Session,rows:&mut Vec<Fact>,s:&OrdinaryExportSelectionV1)->Result<()>{
    let locale=s.locale;
    // Build domain-specific current references before collecting associations.
    // Identical opaque IDs in independent domain tables must not alias.
    let mut relations:HashMap<String,Vec<(usize,String)>>=HashMap::new();
    let mut med_links=HashMap::<String,String>::new();
    for (idx,f) in rows.iter().enumerate(){
        let key=match &f.row_ref{
            RowRef::Episode{id,..}=>format!("episode:{}",id.as_str()),
            RowRef::Symptom{id,..}=>format!("symptom:{}",id.as_str()),
            RowRef::Lab{report_id,..}=>format!("report:{}",report_id.as_str()),
            RowRef::Follow{id,..}=>format!("plan:{}",id.as_str()),
            _=>continue,
        };
        if matches!(f.row_ref,RowRef::Episode{..}|RowRef::Symptom{..}){med_links.insert(key.clone(),f.link_id.clone());}
        relations.entry(key).or_default().push((idx,f.link_id.clone()));
    }
    for view in encounter::ordinary_export_records(&session.encounters)?{
        let r=view.row;
        let id=linked_id("encounter",view.id,view.revision);
        let mut matched=r.links.iter().filter_map(|k|relations.get(k)).flatten().collect::<Vec<_>>();
        matched.sort_by_key(|(i,_)|*i);
        let links=matched.into_iter().map(|(_,target)|target.clone()).collect();
        let mut optional=Vec::new();
        for (key,label,raw) in [
            (OptionalField::Doctor,locale.text("医生","Clinician"),r.doctor.as_str()),
            (OptionalField::Diagnosis,locale.text("诊断原文","Diagnosis as written"),r.diagnosis.as_str()),
            (OptionalField::Advice,locale.text("医嘱原文","Instructions as written"),r.advice.as_str()),
            (OptionalField::Revisit,locale.text("复诊安排","Follow-up instructions"),r.revisit.as_str()),
            (OptionalField::Note,locale.text("备注","Notes"),r.note.as_str()),
        ]{optional_label(&mut optional,key,label,raw)}
        if !r.advice.trim().is_empty(){
            med_links.insert(format!("encounter:{}@{}",view.id,view.body_operation),id.clone());
        }
        rows.push(Fact{row_ref:RowRef::Encounter{id:Id::of(view.id),revision:revision(view.revision)?},category:Category::Encounter,
            date:r.date.clone(),time:String::new(),zone:String::new(),offset:None,metric:r.hospital.clone(),value:r.reason.clone(),
            unit:String::new(),context:r.department.clone(),source:locale.text("就诊记录","Visits").into(),optional,links,link_id:id});
    }
    let meds=medication::ordinary_export_records(&session.medications)?;
    for v in &meds{
        if v.row.kind=="medication"{
            med_links.insert(format!("medication:{}",v.id),linked_id("medication",v.id,v.revision));
        }
    }
    for view in meds{
        let r=view.row;
        let (category,row_ref)=match r.kind.as_str(){
            "medication"=>(Category::Medication,RowRef::Medication{id:Id::of(view.id),revision:revision(view.revision)?}),
            "reaction"=>(Category::Reaction,RowRef::Reaction{id:Id::of(view.id),revision:revision(view.revision)?}),
            _=>return Err(ec::INPUT_INVALID)
        };
        let mut optional=Vec::new();
        optional_label(&mut optional,OptionalField::Frequency,locale.text("频次原文","Frequency as recorded"),&r.frequency);
        if matches!(r.adherence.as_str(),"yes"|"no"){
            optional_label(&mut optional,OptionalField::Adherence,locale.text("是否按医嘱服用","Taken as prescribed"),
                if r.adherence=="yes"{locale.text("是","Yes")}else{locale.text("否","No")});
        }
        if in_range(&r.start,s){optional_label(&mut optional,OptionalField::Start,locale.text("开始用药日期","Course start"),&r.start);}
        if in_range(&r.end,s){
            optional_label(&mut optional,OptionalField::End,locale.text("停药日期","Course end"),&r.end);
            optional_label(&mut optional,OptionalField::Stop,locale.text("停药原因","Reason for stopping"),&r.stop);
        }
        optional_label(&mut optional,OptionalField::Note,locale.text("备注","Notes"),&r.note);
        let links=r.links.iter().filter_map(|key|med_links.get(key).cloned()).collect();
        rows.push(Fact{row_ref,category,date:r.date.clone(),time:r.time.clone(),zone:r.zone.clone(),offset:Some(r.offset),
            metric:if category==Category::Medication{locale.text("实际用药","Medication taken")}else{locale.text("不良反应","Reported reaction")}.into(),
            value:r.name.clone(),unit:String::new(),context:if category==Category::Medication{r.dose.clone()}else{locale.text("仅记录观察，不推断因果","Observation only, no cause inferred").into()},
            source:locale.text("手动记录","Manual entry").into(),optional,links,link_id:linked_id(&r.kind,view.id,view.revision)});
    }
    Ok(())
}
