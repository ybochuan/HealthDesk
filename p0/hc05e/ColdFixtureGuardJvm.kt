package org.healthdesk.preview

fun main() {
    fun matches(name: String, page: Long, model: String, sdk: Int = 36,
                hardware: String = "ranchu", abi: String = "x86_64",
                pkg: String = "org.healthdesk.preview.m5hc") =
        coldFixtureMatches(sdk, hardware, abi, model, page, name, pkg)
    val m4 = "sdk_gphone64_x86_64"
    val m16 = "sdk_gphone16k_x86_64"
    check(matches("HD05eSynthetic", 4096, m4))
    check(matches("HD05eFinal4K", 4096, m4))
    check(matches("HD05eFinal16K", 16384, m16))
    for ((n, p, m) in listOf(Triple("HD05eFinal4K", 16384L, m16),
            Triple("HD05eFinal16K", 4096L, m4), Triple("HD05eFinal16K", 16384L, m4),
            Triple("HD05eFinal16K", 4096L, m16), Triple("HD05eFinal4K", 8192L, m4),
            Triple("HD05eUiGrantSynthetic", 4096L, m4), Triple("user-emulator", 16384L, m16)))
        check(!matches(n,p,m))
    check(!matches("HD05eFinal16K",16384,m16,sdk=35))
    check(!matches("HD05eFinal16K",16384,m16,hardware="qcom"))
    check(!matches("HD05eFinal16K",16384,m16,abi="arm64-v8a"))
    check(!matches("HD05eFinal16K",16384,m16,pkg="org.healthdesk"))
    for (name in listOf("HD05eSynthetic","HD05eFinal4K","HD05eFinal16K"))
        check(decodeColdGuestName((name+"\n").toByteArray()) == name)
    for (bad in listOf("", "\n", "HD05eFinal4K", "HD05eFinal4K \n", " HD05eFinal4K\n",
        "HD05eUiGrantSynthetic\n", "HD05eFinal4K\nHD05eFinal16K\n", "HD05eFinal16K\r\n",
        "Permission denied\n", "x".repeat(65)+"\n"))
        check(decodeColdGuestName(bad.toByteArray()) == null)
    check(decodeColdGuestName(byteArrayOf(0xff.toByte(),10)) == null)
    println("M5 SDK cold guard 28/28 (14 identity + 14 exact guest output)")
}
