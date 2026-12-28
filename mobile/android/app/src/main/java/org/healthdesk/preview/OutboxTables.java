package org.healthdesk.preview;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.room.Dao;
import androidx.room.Entity;
import androidx.room.ForeignKey;
import androidx.room.Index;
import androidx.room.Insert;
import androidx.room.PrimaryKey;
import androidx.room.Query;
import java.util.List;

final class OutboxTables {
    @Entity(tableName = "weight_outbox",
        foreignKeys = @ForeignKey(entity = WeightTables.Revision.class, parentColumns = "revisionId",
            childColumns = "revisionId"), indices = @Index("revisionId"))
    public static class Batch {
        @PrimaryKey @NonNull public String batchId = "";
        @NonNull public String spaceId = "";
        @NonNull public String slot = "";
        @NonNull public String slotId = "";
        @NonNull public String binding = "";
        public long generation;
        @NonNull public String scopeStart = "";
        @NonNull public String scopeEnd = "";
        public boolean once;
        @NonNull @androidx.room.ColumnInfo(defaultValue = "''") public String scopeDigest = "";
        @NonNull @androidx.room.ColumnInfo(defaultValue = "''") public String anchor = "";
        @NonNull public String recordId = "";
        @NonNull public String revisionId = "";
        public long sequence;
        @NonNull public String digest = "";
        @Nullable public byte[] body;
        @NonNull public String state = "";
        @NonNull public String task = "";
        public boolean paused;
        public int retryBoot;
        public long retryUntil;
    }

    public static class TransferHeader {
        @NonNull public String batchId="",spaceId="",slot="",slotId="",binding="",scopeStart="",scopeEnd="",
            digest="",state="",task="",scopeDigest="",anchor="";
        public long generation;
        public boolean once,paused;
    }

    @Dao
    public interface Access {
        @Insert void insert(Batch row);

        @Query("SELECT * FROM weight_outbox WHERE batchId=:id")
        Batch get(String id);

        @Query("SELECT batchId FROM weight_outbox WHERE spaceId=:space AND binding=:binding AND generation=:generation ORDER BY rowid")
        List<String> ids(String space, String binding, long generation);

        @Query("SELECT batchId,spaceId,slot,slotId,binding,scopeStart,scopeEnd,digest,state,task,scopeDigest,anchor,generation,once,paused " +
            "FROM weight_outbox WHERE spaceId=:space AND (state IN ('FROZEN','IN_FLIGHT','PENDING','UNKNOWN') " +
            "OR (scopeDigest=:scope AND :scope!='' AND state!='CANCELLED')) ORDER BY rowid DESC LIMIT 101")
        List<TransferHeader> current(String space,String scope);

        @Query("SELECT COUNT(*) FROM weight_outbox")
        int count();

        @Query("SELECT COUNT(*) FROM weight_outbox WHERE body IS NOT NULL")
        int unresolved();

        @Query("SELECT COALESCE(SUM(length(body)), 0) FROM weight_outbox")
        long bytes();

        @Query("SELECT EXISTS(SELECT 1 FROM weight_outbox WHERE recordId=:record AND (body IS NOT NULL OR (revisionId=:revision AND state != 'CANCELLED')))")
        boolean blocked(String record, String revision);

        @Query("SELECT EXISTS(SELECT 1 FROM weight_outbox WHERE binding=:binding AND (state IN ('IN_FLIGHT','PENDING','UNKNOWN') OR (once=1 AND state='COMMITTED')))")
        boolean busy(String binding);

        @Query("UPDATE weight_outbox SET state=:next, task=:token, paused=:paused, body=CASE WHEN :clear THEN NULL ELSE body END WHERE batchId=:id AND state=:prior AND task=:expected")
        int transition(String id, String prior, String expected, String next, String token, boolean paused, boolean clear);

        @Query("UPDATE weight_outbox SET retryBoot=:boot, retryUntil=:until WHERE batchId=:id")
        int cooldown(String id, int boot, long until);

        @Query("SELECT EXISTS(SELECT 1 FROM weight_outbox WHERE binding=:binding AND retryUntil>0 AND ( (retryBoot=:boot AND retryUntil>:now) OR (retryBoot!=:boot AND :now<60000) ))")
        boolean cooling(String binding, int boot, long now);

        @Query("UPDATE weight_record SET pending=0 WHERE spaceId=:space AND recordId=:record AND currentRevision=:revision")
        int acknowledge(String space, String record, String revision);

        @Query("UPDATE weight_outbox SET state='UNKNOWN', task='' WHERE spaceId=:space AND (state='IN_FLIGHT' OR task!='')")
        int recover(String space);
    }

    private OutboxTables() {}
}
