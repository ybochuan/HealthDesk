"""Recover frozen D1a bytes only after checking every D0 insertion."""
hooks={
    "ManualMeasurements.kt": [
        ('    val episodes by lazy { EpisodeRepository(room,space,slot) }\n', '    val reports by lazy { ReportSession(room,space,slot) }\n'),
    ],
    "ManualState.kt": [
        ('    val episodes=EpisodeState(EpisodeController(gate,epoch))\n', '    val reports=ReportState(ReportController(gate,epoch))\n'),
        (' && !episodes.busy', ' && !reports.busy'),
        (' || episodes.open', ' || reports.open'),
        ('        if(episodes.open) return episodes.back()\n', '        if(reports.open) return reports.back()\n'),
    ],
    "MeasurementUi.kt": [
        ('    if(state.episodes.open) { EpisodePanel(state.episodes);return }\n', '    if(state.reports.open) { ReportPanel(state.reports);return }\n'),
        ('    if(date==null) HdButton(stringResource(R.string.d1_title),state.ready) { state.episodes.show() }\n', '    if(date==null) HdButton(stringResource(R.string.d0_title),state.ready) { state.reports.show() }\n'),
    ],
}

def before_reports(path):
    import runpy
    data=runpy.run_path("docs/quality/06d1b-a-local/hooks.py")["before_encounters"](path)
    for anchor,added in hooks[path.name]:
        full=(anchor+added).encode()
        assert data.count(full)==1 and data.count(added.encode())==1, (path,added)
        data=data.replace(full,anchor.encode(),1)
    return data
