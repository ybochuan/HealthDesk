package org.healthdesk.care

import org.healthdesk.care.LifeAction.*

fun main() {
    for(kind in LifeKind.entries) {
        val k=kind.name.lowercase()
        val b=seed(kind)
        val values=when(kind) {
            LifeKind.QUANTITY -> listOf("0.00","0.100000","0.200000","999999999999.999999",null)
            LifeKind.DURATION -> listOf("90","0",null)
            else -> listOf("A","B",null)
        }
        val cases=listOf(emptyList(),List(500){row.copy(value="0")},List(501){row.copy(value="0")},listOf(row.copy(value="0",date="2023-02-29")),
            listOf(row.copy(value="0",time="24:00")),listOf(row.copy(value="0",note="x".repeat(501))),
            listOf(row.copy(date="2024-03-01",time="01:01",value=null)))+
            listOf(""," ","1234567890123","0.0000001","1441","91","1440","0","0.00",null,"A").map {
                listOf(row.copy(value=it))
            }
        for((i,rs) in cases.withIndex()) {
            val valid=try { b.runChange(b.batch(rs));true } catch(e:CareRejection) {
                check(e.code=="input.invalid");false
            }
            println("$k|$i|$valid")
        }
        val rows=values.map { row.copy(value=it) }
        var book=b.runChange(b.batch(rows))
        check(book.events.last().change.rows==rows)
        for(stage in listOf("import","undo","restore")) {
            if(stage=="undo") book=book.runChange(book.undo())
            if(stage=="restore") book=book.runChange(book.command(id(4),RESTORE,"$op-0",reason="x"))
            for((key,r) in book.visibleRows()) {
                val e=book.entries.getValue(key)
                val source=if(e.batch!=null) "CSV" else "manual"
                println(listOf(k,stage,key,r.date,r.time,r.value ?: "?",r.note,book.templates.getValue(e.metric).unit,source).joinToString("|"))
            }
            for(d in book.trend(metric,now.toLocalDate(),2))
                println(listOf(k,stage,d.date,d.value ?: "?",d.unknown,d.values.joinToString(",")).joinToString("|"))
        }
    }
}
