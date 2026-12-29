package org.healthdesk.hk3

internal class Labels(val en: Boolean) {
    private fun label(zh: String, english: String) = if (en) english else zh
    val home = label("知识库首页","Library home")
    val title = label("健康知识库","Health library")
    val intro = label("选择一个领域，开始阅读","Choose a topic to start reading")
    val preview = label("离线预览 · 不保存浏览记录","Offline preview · No reading history")
    val privacy = label("搜索仅在本机进行。离开应用后清空阅读页面。","Search stays on this device. Leaving the app clears the reading view.")
    val light = label("浅色","Light")
    val dark = label("深色","Dark")
    val search = label("搜索名称或别名","Search by name or alias")
    val planned = label("内容筹备中","In preparation")
    val sample = label("合成阅读样例","Synthetic reading fixture")
    val empty = label("没有匹配的条目","No matches")
    val unit = label("单位","Unit")
    val sources = label("关联来源","Linked sources")
    val pending = label("待审核，仅供工程核对，不用于个人判读。","Pending review. Engineering preview only. No personal interpretation.")
    val hold = label("正文待权利核对，暂不展示。","Text withheld pending rights review.")
    val blocked = label("未批准分发","Distribution blocked")
    val draft = label("原链接为征求意见稿","Consultation draft")
    val back = label("返回列表","Back to list")
    val withdrawn = label("知识包已撤回或不可用。","Package withdrawn or unavailable.")
    val useBase = label("切换到已核验的基础样包","Switch to verified base fixture")
    val failed = label("离线包校验或读取失败。","Offline package verification or reading failed.")
    fun stage(value: String) = when (value) {
        "initial" -> label("来源初核","Initial check")
        "title-only" -> label("仅核题名","Title only")
        else -> label("待核实","Unverified")
    }
}
