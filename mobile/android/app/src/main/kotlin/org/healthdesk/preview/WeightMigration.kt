package org.healthdesk.preview

import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase

internal val weightMigration = object : Migration(1, 2) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("""
            CREATE TABLE weight_record (
                recordId TEXT NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL,
                currentRevision TEXT NOT NULL, pending INTEGER NOT NULL
            )
        """.trimIndent())
        db.execSQL("""
            CREATE TABLE weight_revision (
                revisionId TEXT NOT NULL PRIMARY KEY, recordId TEXT NOT NULL, spaceId TEXT NOT NULL,
                parentRevision TEXT, operationId TEXT NOT NULL, digest TEXT NOT NULL,
                schemaVersion INTEGER NOT NULL, action TEXT NOT NULL, reason TEXT NOT NULL,
                value TEXT NOT NULL, unit TEXT NOT NULL, scale INTEGER NOT NULL, day TEXT NOT NULL,
                time TEXT NOT NULL, zone TEXT NOT NULL, offsetMinutes INTEGER NOT NULL,
                instantMinute INTEGER NOT NULL, source TEXT NOT NULL, sourceInstance TEXT NOT NULL,
                savedAt INTEGER NOT NULL,
                FOREIGN KEY(recordId) REFERENCES weight_record(recordId)
                    ON UPDATE NO ACTION ON DELETE NO ACTION
            )
        """.trimIndent())
        db.execSQL("CREATE INDEX index_weight_revision_recordId ON weight_revision(recordId)")
        db.execSQL("CREATE UNIQUE INDEX index_weight_revision_operationId ON weight_revision(operationId)")
        db.execSQL("CREATE INDEX index_weight_revision_day_instantMinute ON weight_revision(day, instantMinute)")
        db.execSQL("""
            CREATE TABLE weight_draft (
                singleton INTEGER NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL, draftId TEXT NOT NULL,
                editVersion INTEGER NOT NULL, operationId TEXT NOT NULL, recordId TEXT NOT NULL,
                parentRevision TEXT, value TEXT NOT NULL, unit TEXT NOT NULL, day TEXT NOT NULL,
                time TEXT NOT NULL, zone TEXT NOT NULL, offsetMinutes INTEGER, reason TEXT NOT NULL,
                updatedAt INTEGER NOT NULL
            )
        """.trimIndent())
    }
}
