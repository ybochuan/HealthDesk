//! Frozen display labels copied from current p1/web/src/messages.ts.
// They are a fixed bilingual dictionary, never caller-authored output headers.
use super::{Locale,Category};
impl Locale {
 pub(super) fn text(self,zh:&'static str,en:&'static str)->&'static str{match self{Self::Zh=>zh,Self::En=>en}}
 pub(super) fn headers(self,named:bool)->Vec<String>{
  let mut h=vec![
   self.text("编号","Ref"),self.text("日期","Date"),self.text("时间","Time"),
   self.text("时区","Time zone"),self.text("测量项目","Measurement"),self.text("读数或状态","Value or status"),
   self.text("原单位","Unit"),self.text("测量场景","Context"),self.text("来源","Source"),
   self.text("关联编号","Linked refs"),self.text("备注（可选）","Note (optional)")
  ];
  if named{h.push(self.text("成员称呼","Member name"))}
  h.into_iter().map(str::to_owned).collect()
 }
 pub(super) fn metric(self,c:Category)->(&'static str,&'static str){
  match c{
   Category::Bp=>(self.text("血压","Blood pressure"),"mmHg"),
   Category::Pulse=>(self.text("心率","Heart rate"),"bpm"),
   Category::Weight=>(self.text("体重","Weight"),"kg"),
   Category::Glucose=>(self.text("血糖","Glucose"),"mmol/L"),
   Category::Temp=>(self.text("体温","Temperature"),"°C"),
   _=>unreachable!("daily enum only")
  }
 }
 pub(super) fn context(self,c:&str)->&'static str{
  match c{
   ""=>"", "left"=>self.text("左臂","Left arm"),"right"=>self.text("右臂","Right arm"),
   "unknown"=>self.text("未注明","Unspecified"),"fasting"=>self.text("空腹","Fasting"),"after"=>self.text("餐后","After meal"),
   _=>unreachable!("validated daily context")
  }
 }
 pub(super) fn follow_state(self,state:&str)->&'static str {
  match state{"open"=>self.text("待复查","Pending"),"finish"=>self.text("已完成","Completed"),
  "dismiss"=>self.text("已忽略","Dismissed"),"review"=>self.text("需复核","Review needed"),_=>unreachable!("validated plan state")}
 }

 pub(super) fn sport(self,k:&str)->crate::Result<&'static str>{
  match k{
   "walk"=>Ok(self.text("步行","Walking")),"run"=>Ok(self.text("跑步","Running")),
   "cycle"=>Ok(self.text("骑行","Cycling")),"swim"=>Ok(self.text("游泳","Swimming")),
   "strength"=>Ok(self.text("力量训练","Strength training")),"other"=>Ok(self.text("其他运动","Other exercise")),
   _=>Err(crate::error_codes::INPUT_INVALID)
  }
 }
 pub(super) fn sport_level(self,k:&str)->crate::Result<&'static str>{
  match k{
   "unknown"=>Ok(self.text("未填写","Unspecified")),"light"=>Ok(self.text("轻度","Light")),
   "moderate"=>Ok(self.text("中等","Moderate")),"vigorous"=>Ok(self.text("高强度","Vigorous")),
   _=>Err(crate::error_codes::INPUT_INVALID)
  }
 }
}
