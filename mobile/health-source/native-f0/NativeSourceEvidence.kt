package org.healthdesk.preview

import org.healthdesk.source.SourceMomentV1
import org.healthdesk.source.SourceIntervalTimeV1

/** F0 candidate only: synchronous observation, not Body, Change, storage,
 * authority, wire, or an admitted medical observation. The raw history is
 * still owned by HcLedger; no member ID or receipt is minted here. */
internal sealed interface CurrentSourceEvidence {
    data object NotCurrent : CurrentSourceEvidence
    data object NoRecord : CurrentSourceEvidence
    data object AggregateGap : CurrentSourceEvidence
    data object SourcesIncomplete : CurrentSourceEvidence
    data object NeedsReview : CurrentSourceEvidence
    /** Reuse native immutable identity, including unknown/nonportable revision. */
    class Weight(val identity:HcLocalFact.Identity,val rawGrams:String,val time:SourceMomentV1):CurrentSourceEvidence {
        val unit get()="g"
    }
    /** Endpoints only; existing native summary does not expose original stages. */
    class Sleep(val identity:HcLocalFact.Identity,val interval:SourceIntervalTimeV1):CurrentSourceEvidence
}

private fun matches(key:HcLocalKey, kind:HcKind, identity:HcLocalFact.Identity):Boolean =
    key is HcLocalKey.Record && key.kind==kind &&
        key.origin==identity.origin && key.id==identity.recordId &&
        (identity.clientId==null || identity.clientId.isNotBlank()) &&
        (identity.revision==null || sdkComparableVersion(identity.clientId,identity.revision)==identity.revision)

/** Called only within the existing checked native consumption callback.
 * Do not reinterpret the source's quality, synthesize original time/zone,
 * parse raw history a second time, or infer a portable version. */
private fun observe(key:HcLocalKey,fact:HcLocalFact):CurrentSourceEvidence {
    return when(fact) {
        is HcLocalFact.Weight -> {
            if (!matches(key,HcKind.WEIGHT,fact.identity) ||
                fact.time.zoneId!=null || fact.time.offsetMinutes==null) return CurrentSourceEvidence.NeedsReview
            // Existing real decoder validated the raw gram literal against the SDK sidecar.
            val time=SourceMomentV1.fromMoment(fact.time) ?: return CurrentSourceEvidence.NeedsReview
            CurrentSourceEvidence.Weight(fact.identity,fact.grams,time)
        }
        is HcLocalFact.Sleep -> {
            if (!matches(key,HcKind.SLEEP,fact.identity) ||
                fact.start.zoneId!=null || fact.end.zoneId!=null) return CurrentSourceEvidence.NeedsReview
            val interval=SourceIntervalTimeV1.fromMoments(fact.start,fact.end) ?: return CurrentSourceEvidence.NeedsReview
            CurrentSourceEvidence.Sleep(fact.identity,interval)
        }
        HcLocalFact.NotCurrent -> if(key is HcLocalKey.Record) CurrentSourceEvidence.NotCurrent else CurrentSourceEvidence.NeedsReview
        HcLocalFact.NoRecord -> if(key is HcLocalKey.Day) CurrentSourceEvidence.NoRecord else CurrentSourceEvidence.NeedsReview
        HcLocalFact.AggregateGap -> if(key is HcLocalKey.Day) CurrentSourceEvidence.AggregateGap else CurrentSourceEvidence.NeedsReview
        HcLocalFact.SourcesIncomplete -> if(key is HcLocalKey.Day) CurrentSourceEvidence.SourcesIncomplete else CurrentSourceEvidence.NeedsReview
        HcLocalFact.NeedsReview -> CurrentSourceEvidence.NeedsReview
    }
}

/** Synthetic handoff candidate at the *existing* native SELECT/consumption
 * boundary, not another source adapter. On actual integration its read and
 * checkScope must come from HcPlatform's native owner and current cursor.
 * Never return/cache a selected observation outside the authorized callback. */
internal suspend fun withCurrentSourceEvidence(lease:MemberGate.ExperimentLease,refresh:suspend ()->Unit,
    checkScope:()->Unit,key:HcLocalKey,read:()->HcLocalFact,consume:(CurrentSourceEvidence)->Unit) {
    withVerifiedSdkFact(lease,refresh,checkScope,read) { fact ->
        val evidence=observe(key,fact)
        checkScope()
        check(lease.live())
        consume(evidence)
    }
}
