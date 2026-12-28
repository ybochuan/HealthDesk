package org.healthdesk.preview

import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase

internal val homeMigration = object : Migration(2, 3) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("""
            CREATE TABLE home_layout (
                lane TEXT NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL, layoutVersion INTEGER NOT NULL,
                revision INTEGER NOT NULL, expectedRevision INTEGER NOT NULL,
                draftId TEXT NOT NULL, operationId TEXT NOT NULL
            )
        """.trimIndent())
        db.execSQL("""
            CREATE TABLE home_layout_item (
                lane TEXT NOT NULL, cardId TEXT NOT NULL, position INTEGER NOT NULL, visible INTEGER NOT NULL,
                pinned INTEGER NOT NULL, density TEXT NOT NULL, PRIMARY KEY(lane, cardId)
            )
        """.trimIndent())
        db.execSQL("""
            CREATE TABLE home_layout_receipt (
                operationId TEXT NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL,
                digest TEXT NOT NULL, revision INTEGER NOT NULL
            )
        """.trimIndent())
    }
}
