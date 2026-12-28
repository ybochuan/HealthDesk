package org.healthdesk.synthetic.hc05e;

import java.nio.charset.StandardCharsets;
import java.util.List;

// Tests exact actual Seed decoder; this does not start a subprocess or touch an emulator.
public final class SeedGuestNameJvm {
    public static void main(String[] args) {
        for (String name : List.of("HD05eSynthetic","HD05eFinal4K","HD05eFinal16K"))
            if (!name.equals(Seed.decodeGuestName((name+"\n").getBytes(StandardCharsets.US_ASCII))))
                throw new AssertionError("valid guest rejected");
        for (String bad : List.of("", "\n", "HD05eFinal4K", "HD05eFinal4K \n", " HD05eFinal4K\n",
                "HD05eUiGrantSynthetic\n", "HD05eFinal4K\nHD05eFinal16K\n", "HD05eFinal16K\r\n",
                "Permission denied\n", "x".repeat(65)+"\n"))
            if (Seed.decodeGuestName(bad.getBytes(StandardCharsets.US_ASCII))!=null)
                throw new AssertionError("invalid guest accepted");
        if (Seed.decodeGuestName(new byte[] {(byte)0xff,10})!=null)
            throw new AssertionError("non-ASCII guest accepted");
        System.out.println("M5 writer exact guest output guard 14/14");
    }
}
