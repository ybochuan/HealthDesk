"""Check seven unique D1a insertions and recover the exact C3 parent bytes."""
hooks={
    "ManualMeasurements.kt": [
        ('    val meals by lazy { MealRepository(room,space,slot) }\n', '    val episodes by lazy { EpisodeRepository(room,space,slot) }\n'),
    ],
    "ManualState.kt": [
        ('    val meals=MealState(MealController(gate,epoch))\n', '    val episodes=EpisodeState(EpisodeController(gate,epoch))\n'),
        (' && !meals.busy', ' && !episodes.busy'),
        (' || meals.open', ' || episodes.open'),
        ('        if(meals.open) return meals.back()\n', '        if(episodes.open) return episodes.back()\n'),
    ],
    "MeasurementUi.kt": [
        ('    if(state.meals.open) { MealPanel(state.meals);return }\n', '    if(state.episodes.open) { EpisodePanel(state.episodes);return }\n'),
        ('    if(date==null) HdButton(stringResource(R.string.c3_title),state.ready) { state.meals.show() }\n', '    if(date==null) HdButton(stringResource(R.string.d1_title),state.ready) { state.episodes.show() }\n'),
    ],
}

def before_episodes(path):
    import runpy
    data=runpy.run_path("docs/quality/06d-f1-local/hooks.py")["before_reports"](path)
    for anchor,added in hooks[path.name]:
        full=(anchor+added).encode()
        assert data.count(full)==1 and data.count(added.encode())==1, (path,added)
        data=data.replace(full,anchor.encode(),1)
    return data
