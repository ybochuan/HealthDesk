package org.healthdesk.preview;

import androidx.annotation.NonNull;
import androidx.room.Dao;
import androidx.room.Database;
import androidx.room.Entity;
import androidx.room.Insert;
import androidx.room.PrimaryKey;
import androidx.room.Query;
import androidx.room.RoomDatabase;
import androidx.room.Transaction;

@Database(entities = {MemberDatabase.Member.class, WeightTables.Record.class,
    WeightTables.Revision.class, WeightTables.Draft.class, HomeTables.Layout.class,
    HomeTables.Item.class, HomeTables.Receipt.class, OutboxTables.Batch.class}, version = 4, exportSchema = true)
public abstract class MemberDatabase extends RoomDatabase {
    @Entity(tableName = "member")
    public static class Member {
        @PrimaryKey public int singleton = 1;
        @NonNull public String spaceId = "";
        public long createdAt;
        public long revision;
    }

    @Dao
    public abstract static class Members {
        @Query("SELECT * FROM member WHERE singleton = 1")
        public abstract Member read();

        @Insert
        abstract void insert(Member member);

        @Query("SELECT COUNT(*) FROM member")
        abstract int count();

        @Transaction
        public Member verify(String id, boolean creating) {
            if (creating) {
                Member initial = new Member();
                initial.spaceId = id;
                initial.createdAt = System.currentTimeMillis();
                initial.revision = 1;
                insert(initial);
            }
            Member stored = read();
            if (count() != 1 || stored == null || !id.equals(stored.spaceId)
                    || stored.createdAt <= 0 || stored.revision < 1) {
                throw new IllegalStateException("Invalid local space");
            }
            return stored;
        }
    }
    public abstract Members members();
    abstract WeightTables.Access weight();
    abstract HomeTables.Access home();
    abstract OutboxTables.Access outbox();
}
