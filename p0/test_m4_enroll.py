"""Disposable lab, never a product certificate authority."""
import tempfile
import unittest
from pathlib import Path
from m4_enroll import Lab, ssl, digest


class Enrollment(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.lab = Lab(self.root)
        self.challenge = self.lab.challenge("A")
        ssl(self.root, "req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout phone.key -subj /CN=M4 -outform DER -out phone.csr")
        self.csr = (self.root / "phone.csr").read_bytes()
        self.pin = digest(ssl(self.root, "pkey -in phone.key -pubout -outform DER"))
        self.proof = ssl(self.root, "dgst -sha256 -sign phone.key", self.challenge)

    def test_once(self):
        self.lab.issue("A", self.csr, self.pin, self.proof)
        self.assertTrue((self.root / "client-A.der").exists())
        with self.assertRaises(ValueError):
            self.lab.issue("A", self.csr, self.pin, self.proof)

    def test_substitution(self):
        for args in [("B",self.csr,self.pin,self.proof), ("A",self.csr,"f"*64,self.proof),
                     ("A",self.csr[:-1]+bytes([self.csr[-1]^1]),self.pin,self.proof),
                     ("A",self.csr,self.pin,self.proof[:-1])]:
            with self.assertRaises(ValueError):
                self.lab.issue(*args)
        self.assertFalse((self.root / "client-A.der").exists())

    def test_expired(self):
        self.lab.deadline = 0
        with self.assertRaises(ValueError):
            self.lab.issue("A", self.csr, self.pin, self.proof)


if __name__ == "__main__":
    unittest.main()
