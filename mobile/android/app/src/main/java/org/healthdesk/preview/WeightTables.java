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

final class WeightTables {
    @Entity(tableName = "weight_record")
    public static class Record {
        @PrimaryKey @NonNull public String recordId = "";
        @NonNull public String spaceId = "";
        @NonNull public String currentRevision = "";
        public boolean pending;
    }

    @Entity(tableName = "weight_revision",
        foreignKeys = @ForeignKey(entity = Record.class, parentColumns = "recordId",
            childColumns = "recordId"),
        indices = {@Index("recordId"), @Index(value = "operationId", unique = true),
            @Index(value = {"day", "instantMinute"})})
    public static class Revision {
        @PrimaryKey @NonNull public String revisionId = "";
        @NonNull public String recordId = "";
        @NonNull public String spaceId = "";
        @Nullable public String parentRevision;
        @NonNull public String operationId = "";
        @NonNull public String digest = "";
        public int schemaVersion;
        @NonNull public String action = "";
        @NonNull public String reason = "";
        @NonNull public String value = "";
        @NonNull public String unit = "";
        public int scale;
        @NonNull public String day = "";
        @NonNull public String time = "";
        @NonNull public String zone = "";
        public int offsetMinutes;
        public long instantMinute;
        @NonNull public String source = "";
        @NonNull public String sourceInstance = "";
        public long savedAt;
    }

    // One resumable editor per space. The raw, bounded fields may be incomplete.
    @Entity(tableName = "weight_draft")
    public static class Draft {
        @PrimaryKey public int singleton = 1;
        @NonNull public String spaceId = "";
        @NonNull public String draftId = "";
        public long editVersion;
        @NonNull public String operationId = "";
        @NonNull public String recordId = "";
        @Nullable public String parentRevision;
        @NonNull public String value = "";
        @NonNull public String unit = "";
        @NonNull public String day = "";
        @NonNull public String time = "";
        @NonNull public String zone = "";
        @Nullable public Integer offsetMinutes;
        @NonNull public String reason = "";
        public long updatedAt;
    }

    @Dao
    public interface Access {
        @Insert void insertRecord(Record row);
        @Insert void insertRevision(Revision row);
        @Insert void insertDraft(Draft row);

        @Query("UPDATE weight_record SET currentRevision=:next, pending=1 WHERE spaceId=:space AND recordId=:id AND currentRevision=:prior")
        int advance(String space, String id, String prior, String next);

        @Query("SELECT * FROM weight_record WHERE spaceId=:space AND recordId=:id")
        Record record(String space, String id);

        @Query("SELECT * FROM weight_revision WHERE spaceId=:space AND revisionId=:id")
        Revision revision(String space, String id);

        @Query("SELECT * FROM weight_revision WHERE spaceId=:space AND operationId=:id")
        Revision operation(String space, String id);

        @Query("SELECT v.* FROM weight_revision v JOIN weight_record r ON v.revisionId=r.currentRevision AND v.recordId=r.recordId AND v.spaceId=r.spaceId WHERE r.spaceId=:space AND v.day BETWEEN :from AND :through AND (:voids OR v.action != 'VOID') ORDER BY v.day DESC, v.instantMinute DESC, v.savedAt ASC, v.recordId")
        List<Revision> rows(String space, String from, String through, boolean voids);

        @Query("SELECT * FROM weight_revision WHERE spaceId=:space AND recordId=:id ORDER BY rowid DESC")
        List<Revision> history(String space, String id);

        @Query("SELECT * FROM weight_draft WHERE singleton=1 AND spaceId=:space")
        Draft draft(String space);

        @Query("DELETE FROM weight_draft WHERE singleton=1 AND spaceId=:space AND draftId=:id AND editVersion=:version")
        int removeDraft(String space, String id, long version);

        @Query("SELECT (SELECT COUNT(*) FROM weight_record) + (SELECT COUNT(*) FROM weight_revision) + (SELECT COUNT(*) FROM weight_draft)")
        int occupancy();
    }

    private WeightTables() {}
}
