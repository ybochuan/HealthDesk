"""Out-of-band synthetic fixture authority. No sockets, no exported phone key."""
import hashlib
import secrets
import subprocess
import threading
import time


def digest(data):
    return hashlib.sha256(data).hexdigest()


def ssl(root, command, data=b""):
    result = subprocess.run(["openssl", *command.split()], input=data, cwd=root, capture_output=True)
    if result.returncode:
        raise ValueError("lab verification failed")
    return result.stdout


class Lab:
    def __init__(self, root):
        if any(root.iterdir()):
            raise ValueError("fresh temporary directory required")
        self.root = root
        self.lock = threading.Lock()
        self.active = None
        self.deadline = 0
        self.attempts = 0
        self.used = set()
        ssl(root, "req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 1 "
            "-subj /CN=M4-Synthetic -keyout issuer.key -out issuer.pem "
            "-addext basicConstraints=critical,CA:TRUE,pathlen:0 -addext keyUsage=critical,keyCertSign")
        ssl(root, "x509 -in issuer.pem -outform DER -out ca.der")
        ssl(root, "req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes "
            "-keyout server.key -subj /CN=M4 -outform DER -out server.csr")
        ssl(root, "pkcs8 -topk8 -nocrypt -in server.key -outform DER -out server-key.der")
        self.server = digest(ssl(root, "pkey -in server.key -pubout -outform DER"))
        self.ca = digest((root / "ca.der").read_bytes())
        self._sign("server", "server", "IP:10.0.2.2")

    def _sign(self, name, purpose, san):
        (self.root / "profile").write_text(
            "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n"
            f"extendedKeyUsage={purpose}Auth\nsubjectAltName={san}\n", encoding="ascii")
        ssl(self.root, f"x509 -req -inform DER -in {name}.csr -CA issuer.pem -CAkey issuer.key "
            f"-set_serial 0x{secrets.token_hex(16)} -days 1 -sha256 -subj /CN=M4 "
            f"-extfile profile -outform DER -out {name}.der")

    def challenge(self, label):
        if label not in ("A", "B"):
            raise ValueError()
        with self.lock:
            if label in self.used:
                raise ValueError()
            self.active = label
            self.deadline = time.monotonic() + 300
            self.attempts = 0
            self.message = f"M4|{label}|{self.ca}|{self.server}|{secrets.token_hex(16)}".encode()
            return self.message

    def issue(self, label, csr, confirmed_pin, proof):
        with self.lock:
            self.attempts += 1
            if (self.active != label or label not in ("A", "B") or self.attempts > 5
                    or time.monotonic() >= self.deadline or not 1 <= len(csr) <= 1024
                    or not 1 <= len(proof) <= 80):
                raise ValueError()
            public = ssl(self.root, "req -inform DER -verify -pubkey -noout", csr)
            spki = ssl(self.root, "pkey -pubin -outform DER", public)
            if (len(spki) != 91 or not spki.startswith(bytes.fromhex("3059301306072a8648ce3d020106082a8648ce3d03010703420004"))
                    or digest(spki) != confirmed_pin or ssl(self.root, "req -inform DER -outform DER", csr) != csr):
                raise ValueError()
            (self.root / "phone.pem").write_bytes(public)
            (self.root / "proof").write_bytes(proof)
            ssl(self.root, "dgst -sha256 -verify phone.pem -signature proof", self.message)
            if time.monotonic() >= self.deadline:
                raise ValueError()
            self.active = None
            self.used.add(label)
            name = "client-" + label
            (self.root / (name + ".csr")).write_bytes(csr)
            self._sign(name, "client", "DNS:slot-" + label.lower() + ".invalid")
