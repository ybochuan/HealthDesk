"""Reverse exactly seven anchored meal insertions for frozen B1/C1/C2/C4 comparisons."""
hooks={
    "ManualMeasurements.kt": [
        ("    val life by lazy { LifeRepository(room,space,slot) }\n",
         "    val meals by lazy { MealRepository(room,space,slot) }\n")],
    "ManualState.kt": [
        ("    val life=LifeState(LifeController(gate,epoch))\n","    val meals=MealState(MealController(gate,epoch))\n"),
        (" && !life.busy"," && !meals.busy"),
        (" || life.open"," || meals.open"),
        ("    fun back():Boolean {\n","        if(meals.open) return meals.back()\n")],
    "MeasurementUi.kt": [
        ("    if(state.life.open) { LifePanel(state.life);return }\n","    if(state.meals.open) { MealPanel(state.meals);return }\n"),
        ("    if(date==null) HdButton(stringResource(R.string.c4_title),state.ready) { state.life.show() }\n",
         "    if(date==null) HdButton(stringResource(R.string.c3_title),state.ready) { state.meals.show() }\n")]
}

def before_meals(path):
    import runpy
    data=runpy.run_path("docs/quality/06d1-f1-local/hooks.py")["before_episodes"](path)
    for anchor,added in hooks[path.name]:
        full=(anchor+added).encode()
        assert data.count(full)==1 and data.count(added.encode())==1, (path,added)
        data=data.replace(full,anchor.encode(),1)
    return data
