package org.healthdesk.preview;

import androidx.annotation.NonNull;
import androidx.room.Dao;
import androidx.room.Entity;
import androidx.room.Insert;
import androidx.room.PrimaryKey;
import androidx.room.Query;
import java.util.List;

final class HomeTables {
    @Entity(tableName = "home_layout")
    public static class Layout {
        @PrimaryKey @NonNull public String lane = "";
        @NonNull public String spaceId = "";
        public int layoutVersion;
        public long revision;
        public long expectedRevision;
        @NonNull public String draftId = "";
        @NonNull public String operationId = "";
    }

    @Entity(tableName = "home_layout_item", primaryKeys = {"lane", "cardId"})
    public static class Item {
        @NonNull public String lane = "";
        @NonNull public String cardId = "";
        public int position;
        public boolean visible;
        public boolean pinned;
        @NonNull public String density = "";
    }

    @Entity(tableName = "home_layout_receipt")
    public static class Receipt {
        @PrimaryKey @NonNull public String operationId = "";
        @NonNull public String spaceId = "";
        @NonNull public String digest = "";
        public long revision;
    }

    @Dao
    public interface Access {
        @Query("SELECT * FROM home_layout WHERE lane=:lane")
        Layout layout(String lane);

        @Query("SELECT * FROM home_layout_item WHERE lane=:lane ORDER BY position")
        List<Item> items(String lane);

        @Insert void insertLayout(Layout layout);
        @Insert void insertItems(List<Item> items);
        @Insert void insertReceipt(Receipt receipt);

        @Query("DELETE FROM home_layout WHERE lane=:lane")
        void clearLayout(String lane);

        @Query("DELETE FROM home_layout_item WHERE lane=:lane")
        void clearItems(String lane);

        @Query("SELECT * FROM home_layout_receipt WHERE operationId=:operation")
        Receipt receipt(String operation);

        @Query("SELECT (SELECT COUNT(*) FROM home_layout) + (SELECT COUNT(*) FROM home_layout_item) + (SELECT COUNT(*) FROM home_layout_receipt)")
        int occupancy();
    }

    private HomeTables() {}
}
