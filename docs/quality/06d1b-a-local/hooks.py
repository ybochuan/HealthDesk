"""Validate exact D1b-A insertions before comparing frozen D0 sources."""
hooks={
    "ManualMeasurements.kt": [
        ('    val reports by lazy { ReportSession(room,space,slot) }\n', '    val encounters by lazy { EncounterRepository(room,space,slot) }\n'),
    ],
    "ManualState.kt": [
        ('    val reports=ReportState(ReportController(gate,epoch))\n', '    val encounters=EncounterState(EncounterController(gate,epoch))\n'),
        (' && !reports.busy', ' && !encounters.busy'),
        (' || reports.open', ' || encounters.open'),
        ('        if(reports.open) return reports.back()\n', '        if(encounters.open) return encounters.back()\n'),
    ],
    "MeasurementUi.kt": [
        ('    if(state.reports.open) { ReportPanel(state.reports);return }\n', '    if(state.encounters.open) { EncounterPanel(state.encounters) { state.follow.show() };return }\n'),
        ('    if(date==null) HdButton(stringResource(R.string.d0_title),state.ready) { state.reports.show() }\n', '    if(date==null) HdButton(stringResource(R.string.vis_title),state.ready) { state.encounters.show() }\n'),
    ],
}

def before_encounters(path):
    data=path.read_bytes()
    for anchor,added in hooks[path.name]:
        full=(anchor+added).encode()
        assert data.count(full)==1 and data.count(added.encode())==1, (path,added)
        data=data.replace(full,anchor.encode(),1)
    return data

def added_paths(src,lab):
    files={str(src/("Encounter"+suffix+".kt")) for suffix in ("Repository","Panel","State")}
    files.update(str(lab/"res"/locale/"encounter.xml") for locale in ("values","values-zh"))
    files.add(str(src/"M6EncounterNativeTest.kt").replace("/m6Lab/","/m6Test/"))
    files.update("mobile/android/m6CareLab/src/"+name for name in (
        "main/kotlin/org/healthdesk/care/EncounterRules.kt",
        "main/kotlin/org/healthdesk/care/EncounterCodec.kt",
        "test/kotlin/org/healthdesk/care/EncounterContractTest.kt"))
    return files
