import java.nio.file.Files;
import java.nio.file.Path;
import java.security.KeyFactory;
import java.security.Signature;
import java.security.spec.X509EncodedKeySpec;
import java.util.Base64;

// Host JVM only. No Android APIs or JSON policy checks.
class Verify {
    private static final String TEST_SPKI = "MCowBQYDK2VwAyEAeRNiCr+aoEl1W0ssqoo7EEUTE8aTakmYJf8bCNRTgjw=";

    public static void main(String[] args) throws Exception {
        var decode = Base64.getDecoder();
        var key = KeyFactory.getInstance("Ed25519").generatePublic(
                new X509EncodedKeySpec(decode.decode(TEST_SPKI)));
        var verifier = Signature.getInstance("Ed25519");
        var lines = Files.readAllLines(Path.of("trace.tsv"));
        if (lines.size() != 16) throw new AssertionError("wrong trace size");
        int rejected = 0;
        for (String line : lines.subList(1, lines.size())) {
            String[] fields = line.split("\t", -1);
            verifier.initVerify(key);
            verifier.update(decode.decode(fields[1]));
            boolean valid = verifier.verify(decode.decode(fields[2]));
            if (!valid) rejected++;
            if (!Boolean.toString(valid).equals(fields[3])) throw new AssertionError(fields[0]);
        }
        if (rejected != 2) throw new AssertionError("negative controls");
        System.out.println("Ed25519 15/15 (13 valid, 2 invalid)");
    }
}
