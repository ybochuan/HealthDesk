package org.healthdesk.contract

import com.fasterxml.jackson.core.StreamReadFeature
import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.json.JsonMapper
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant

class SharedVectorsTest {
    private val mapper = JsonMapper.builder().enable(StreamReadFeature.STRICT_DUPLICATE_DETECTION).build()
    private fun read(name: String): JsonNode =
        requireNotNull(javaClass.getResourceAsStream("/$name.json")).use { mapper.readTree(it) }

    @Test fun sharedErrorVocabulary() {
        val cases = read("scenarios")["invalid"].toList() + read("raw-cases").toList()
        assertEquals(44, cases.size)
        cases.map { it["expect"].asText() }.filterNot { it == "accepted" }.forEach {
            assertEquals(it, "input.invalid", Failure.r0(it).definition.code)
        }
        assertEquals("device.bindingDenied", Failure.http(401).definition.code)
        assertEquals("device.scopeDenied", Failure.http(403).definition.code)
        for (http in listOf(200, 202, 409, 504, 0))
            assertEquals("app.unexpected", Failure.http(http).definition.code)
    }

    @Test fun goldenFieldPrecision() {
        val batch = read("golden").single { it["id"].asText() == "weight" }["batch"]
        val event = batch["events"].single()
        val payload = event["payload"]
        val fixture = ScaleFixture(batch["source"]["instance"].asText(), batch["batch_id"].asText(),
            event["identity"]["external_id"].asText(), event["revision"].longValue(),
            payload["value"].asText(), payload["unit"].asText(), Instant.parse(payload["at"]["utc"].asText()), FixtureChannel.R0)
        assertEquals(batch, mapper.readTree(fixture.canonical()))
        assertEquals("4977a2dc5c7285277e2741ea871569551f377f293b695e179a6a9db128716ee3", fixture.digest())
    }
}
