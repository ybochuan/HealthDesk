package org.healthdesk.contract

import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.json.JsonMapper
import java.time.Instant
import org.junit.Assert.*
import org.junit.Test

/** Same local golden projections as the desktop R0 oracle; no fixture becomes a production source. */
class SleepVectorsTest {
    @Test fun fourSleepPayloadsMatchDesktopGoldenProjections() {
        val cases=requireNotNull(javaClass.getResourceAsStream("/golden.json")).use {
            JsonMapper.builder().build().readTree(it)
        }.filter { it["id"].asText().startsWith("sleep") }
        assertEquals(4,cases.size)
        fun moment(n:JsonNode)=SleepMoment(Instant.parse(n["utc"].asText()),
            n["offset_min"].takeUnless {it.isNull}?.intValue(),n["zone"].takeUnless {it.isNull}?.asText())
        for(case in cases) {
            val raw=case["batch"]["events"].single()["payload"]
            val stages=raw["stages"].takeUnless {it.isNull}?.map { s ->
                SleepStage(s["kind"].asText(),Instant.parse(s["start"].asText()),Instant.parse(s["end"].asText()))
            }
            val view=SleepRules.evaluate(moment(raw["start"]),moment(raw["end"]),stages) as SleepAssessment.Valid
            val want=case["projection"]
            assertEquals(want["date"].takeUnless {it.isNull}?.asText(),view.wakeDate?.toString())
            assertEquals(want["elapsed_minutes"].asDouble(),view.elapsedMillis/60000.0,1e-12)
            val staged=want["staged_minutes"]
            if(staged.isNull) assertNull(view.stagedMillis) else
                assertEquals(staged.asDouble(),requireNotNull(view.stagedMillis)/60000.0,1e-12)
        }
    }
}
