package org.healthdesk.synthetic.hc05e;

import android.app.Instrumentation;
import android.health.connect.*;
import android.health.connect.datatypes.*;
import android.health.connect.datatypes.Record;
import android.health.connect.datatypes.units.Mass;
import android.os.*;
import java.time.*;
import java.util.*;
import java.util.concurrent.*;

// Standalone instrumentation APK. No links to HealthDesk, no read permissions or arbitrary payloads.
public final class Seed extends Instrumentation {
    private String mode;
    private static final Instant NOON = LocalDate.now(ZoneOffset.UTC).minusDays(1)
            .atTime(12, 0).toInstant(ZoneOffset.UTC);
    private static Metadata meta(String id, int version) {
        return new Metadata.Builder().setClientRecordId(id).setClientRecordVersion(version)
                .setRecordingMethod(Metadata.RECORDING_METHOD_AUTOMATICALLY_RECORDED)
                .setDevice(new Device.Builder().setManufacturer("Synthetic").setModel("Emulator05e")
                    .setType(Device.DEVICE_TYPE_WATCH).build()).build();
    }
    private static WeightRecord weight(int index, int version) {
        return new WeightRecord.Builder(meta("mass-" + index, version), NOON.plusSeconds(index),
                Mass.fromGrams(62001 + index + (version - 1) * 1000)).setZoneOffset(ZoneOffset.UTC).build();
    }
    private static StepsRecord steps(int days, int count) {
        Instant start = NOON.minusSeconds(days * 86400L);
        return new StepsRecord.Builder(meta("walk-" + days, 1), start, start.plusSeconds(3600), count)
            .setStartZoneOffset(ZoneOffset.UTC).setEndZoneOffset(ZoneOffset.UTC).build();
    }
    private static SleepSessionRecord sleep() {
        Instant start = NOON.minusSeconds(13 * 3600), end = NOON.minusSeconds(5 * 3600);
        return new SleepSessionRecord.Builder(meta("night", 1), start, end)
            .setStartZoneOffset(ZoneOffset.UTC).setEndZoneOffset(ZoneOffset.UTC)
            .setStages(List.of(new SleepSessionRecord.Stage(start, start.plusSeconds(1200),
                    SleepSessionRecord.StageType.STAGE_TYPE_SLEEPING_LIGHT),
                new SleepSessionRecord.Stage(start.plusSeconds(1200), end,
                    SleepSessionRecord.StageType.STAGE_TYPE_SLEEPING_DEEP))).build();
    }
    @Override public void onCreate(Bundle args) {
        mode = args.getString("mode");
        start();
    }
    private static final class Result<T> extends CompletableFuture<T>
            implements OutcomeReceiver<T, HealthConnectException> {
        @Override public void onResult(T result) { complete(result); }
        @Override public void onError(HealthConnectException e) { completeExceptionally(e); }
    }
    @Override public void onStart() {
        Bundle result = new Bundle();
        try {
            if (Build.VERSION.SDK_INT != 36 || !Build.HARDWARE.equals("ranchu")
                    || !Build.SUPPORTED_ABIS[0].equals("x86_64")
                    || !Build.MODEL.equals("sdk_gphone64_x86_64")) throw new IllegalStateException();
            HealthConnectManager hc = getTargetContext().getSystemService(HealthConnectManager.class);
            List<Record> rows = new ArrayList<>();
            if ("initial".equals(mode)) {
                for (int i = 0; i < 105; i++) rows.add(weight(i, 1));
                rows.add(sleep());
                rows.add(steps(0, 1234));
                rows.add(steps(1, 0));
            } else if ("delta".equals(mode)) {
                rows.add(weight(0, 2));
            } else throw new IllegalArgumentException();
            Result<InsertRecordsResponse> inserted = new Result<>();
            hc.insertRecords(rows, Runnable::run, inserted);
            if (inserted.get(20, TimeUnit.SECONDS).getRecords().size() != rows.size())
                throw new IllegalStateException();
            if ("delta".equals(mode)) {
                Result<Void> deleted = new Result<>();
                hc.deleteRecords(List.of(RecordIdFilter.fromClientRecordId(WeightRecord.class, "mass-1")),
                        Runnable::run, deleted);
                deleted.get(20, TimeUnit.SECONDS);
            }
            result.putString("fixture", mode + "-ok");
            finish(-1, result);
        } catch (Exception e) {
            Throwable problem = e.getCause() == null ? e : e.getCause();
            result.putString("fixture", problem.getClass().getSimpleName() +
                (problem instanceof HealthConnectException hc ? "-" + hc.getErrorCode() : ""));
            finish(0, result);
        }
    }
}
