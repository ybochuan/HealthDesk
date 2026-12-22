const labels:Record<string,[string,string]>={
 importRecord_raw:['文件中记录','As recorded in the file'],importRecord_projection:['原生只读换算','Read-only native projection'],
 importRecord_weight:['体重','Weight'],importRecord_sleep_session:['睡眠时段','Sleep session'],importRecord_daily_steps:['自然日步数','Daily step total'],
 importRecord_unavailable:['未提供','Not provided'],importRecord_missing:['缺测','Not measured'],importRecord_unknownType:['无法显示此种记录','Record type unavailable'],
 importRecord_rawValue:['原始数值','Original value'],importRecord_unit:['原单位','Original unit'],importRecord_recordDate:['归属日期','Local record date'],
 importRecord_at:['测量时间','Measurement time'],importRecord_start:['开始','Start'],importRecord_end:['结束','End'],importRecord_tz:['时区','Time zone'],
 importRecord_offset:['UTC 偏移（分钟）','UTC offset (min)'],importRecord_utc:['时间（UTC）','Time (UTC)'],
 importRecord_kilograms:['换算体重（kg）','Weight (kg)'],importRecord_count:['步数（步）','Steps (count)'],
 importRecord_elapsedMinutes:['经过时间（分钟）','Elapsed time (min)'],importRecord_stagedMinutes:['已标注分期（分钟，非净睡眠）','Annotated stages (min, not net sleep)'],
 importRecord_elapsedMs:['经过时间（毫秒）','Elapsed time (ms)'],importRecord_stagedMs:['已标注分期（毫秒）','Annotated time (ms)'],
 importRecord_meta:['记录来源与修订','Provenance and revision'],importRecord_sourceRevision:['来源修订号','Source revision'],
 importRecord_sourceModified:['来源修改时间（UTC）','Source modified (UTC)'],importRecord_sourceApp:['原 App（文件声明）','Origin app (file claim)'],
 importRecord_sourceDevice:['原设备（文件声明）','Origin device (file claim)'],importRecord_sourceId:['来源记录 ID','Source record ID'],importRecord_fileHash:['来源文件摘要','Source file digest'],
 importRecord_sourceLocator:['文件内定位','Locator within file'],importRecord_projectionVersion:['换算规则版本','Projection version'],importRecord_tzdb:['时区规则版本','Time-zone database'],
 importRecord_stages:['查看睡眠分期','Sleep stages'],importRecord_noStages:['此记录未提供睡眠分期。','No stage data was provided for this session.'],
 importRecord_stage_deep:['深睡','Deep'],importRecord_stage_light:['浅睡','Light'],importRecord_stage_awake:['清醒','Awake'],importRecord_stage_rem:['快速眼动','REM'],importRecord_stage_unknown:['未分类','Unclassified'],
}
export default labels
