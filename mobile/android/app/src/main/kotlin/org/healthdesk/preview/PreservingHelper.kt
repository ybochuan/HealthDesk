package org.healthdesk.preview

import androidx.sqlite.db.SupportSQLiteOpenHelper
import net.zetetic.database.DatabaseErrorHandler
import net.zetetic.database.sqlcipher.SQLiteDatabase
import net.zetetic.database.sqlcipher.SQLiteOpenHelper

/** SQLCipher's default corruption handler may delete the file. Always preserve the original. */
internal class PreservingHelper(
    config: SupportSQLiteOpenHelper.Configuration,
    key: ByteArray,
    private val creating: Boolean
) : SQLiteOpenHelper(config.context, config.name, key, null, config.callback.version, 0,
    DatabaseErrorHandler { _, _ -> throw IllegalStateException() }, null, false) {
    private val room = config.callback
    override fun onConfigure(db: SQLiteDatabase) = room.onConfigure(db)
    override fun onOpen(db: SQLiteDatabase) = room.onOpen(db)
    override fun onCreate(db: SQLiteDatabase) {
        check(creating)
        room.onCreate(db)
    }
    override fun onUpgrade(db: SQLiteDatabase, old: Int, new: Int) = room.onUpgrade(db, old, new)
    override fun onDowngrade(db: SQLiteDatabase, old: Int, new: Int) = room.onDowngrade(db, old, new)
    override fun onBeforeDelete(db: SQLiteDatabase): Unit = throw IllegalStateException()
}
