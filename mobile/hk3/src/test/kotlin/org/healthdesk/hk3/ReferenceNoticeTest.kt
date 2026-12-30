package org.healthdesk.hk3

import org.junit.Assert.assertEquals
import org.junit.Test

class ReferenceNoticeTest {
    @Test fun referenceWordingIsBilingual() {
        val zh = Labels(false)
        val en = Labels(true)
        assertEquals("仅供健康科普与资料查阅参考，不替代专业医疗意见。", zh.referenceShort)
        assertEquals("For general health education and reference only; does not replace professional medical advice.", en.referenceShort)
        assertEquals("本知识库仅供健康科普与资料查阅参考，不作为权威医学结论、诊断或治疗依据，不能替代专业医疗意见。如对健康状况、检查结果或内容有疑问，请咨询合格的专业人员或医疗机构。", zh.referenceFull)
        assertEquals("This library is for general health education and reference only. It is not an authoritative medical conclusion, a diagnosis, or a basis for treatment, and it does not replace professional medical advice. If you have questions about your health, test results, or the content, consult a qualified health professional or healthcare institution.", en.referenceFull)
    }

    @Test fun sourceNotesDistinguishVersionUncertaintyAndStage() {
        val zh = Labels(false)
        val en = Labels(true)
        assertEquals("原始日期待核实", zh.originalDateNote)
        assertEquals("Original date not yet verified", en.originalDateNote)
        assertEquals("核查日期待核实", zh.checkDateNote)
        assertEquals("Check date not yet verified", en.checkDateNote)
        assertEquals("来源待核实（暂无关联来源）", zh.sourceMissing)
        assertEquals("Source not yet verified (no linked source)", en.sourceMissing)
        for (stage in listOf("", "unknown", "unverified")) {
            assertEquals("来源待核实", zh.stage(stage))
            assertEquals("Source not yet verified", en.stage(stage))
        }
        assertEquals("来源初核", zh.stage("initial"))
        assertEquals("Initial check", en.stage("initial"))
        assertEquals("仅核题名", zh.stage("title-only"))
        assertEquals("Title only", en.stage("title-only"))
        assertEquals("未批准分发", zh.blocked)
        assertEquals("Distribution blocked", en.blocked)
    }
}
