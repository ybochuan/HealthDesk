package org.healthdesk.preview

import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase

// Existing v4 receipts have no authority metadata. They remain retained, but
// cannot become a new UI-approved experiment transfer.
// Never retroactively authorize a v4/v5 row in another receive window.
internal val anchorMigration = object : Migration(5, 6) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("ALTER TABLE weight_outbox ADD COLUMN anchor TEXT NOT NULL DEFAULT ''")
    }
}

internal val approvalMigration = object : Migration(4, 5) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("ALTER TABLE weight_outbox ADD COLUMN scopeDigest TEXT NOT NULL DEFAULT ''")
    }
}

internal val outboxMigration = object : Migration(3, 4) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL("""
            CREATE TABLE weight_outbox (
                batchId TEXT NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL, slot TEXT NOT NULL,
                slotId TEXT NOT NULL, binding TEXT NOT NULL, generation INTEGER NOT NULL,
                scopeStart TEXT NOT NULL, scopeEnd TEXT NOT NULL, once INTEGER NOT NULL,
                recordId TEXT NOT NULL, revisionId TEXT NOT NULL, sequence INTEGER NOT NULL,
                digest TEXT NOT NULL, body BLOB, state TEXT NOT NULL, task TEXT NOT NULL,
                paused INTEGER NOT NULL, retryBoot INTEGER NOT NULL, retryUntil INTEGER NOT NULL,
                FOREIGN KEY(revisionId) REFERENCES weight_revision(revisionId)
            )
        """.trimIndent())
        db.execSQL("CREATE INDEX index_weight_outbox_revisionId ON weight_outbox(revisionId)")
    }
}
