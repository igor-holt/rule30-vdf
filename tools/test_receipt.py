"""Functional and interoperability tests. All keys are ephemeral."""

import os
import subprocess
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import serialization as ser
from cryptography.hazmat.primitives.asymmetric import mldsa

import receipt as r


class Receipts(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.engine = Path(os.getenv("RULE30_ENGINE", r.ENGINE))
        cls.key = mldsa.MLDSA65PrivateKey.generate()
        cls.pub = cls.key.public_key()

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.db = self.root / "test.sqlite"
        self.token = r.request(self.db, self.pub, 32)
        self.packet = r.sign(self.engine, self.key, self.token)
        self.payload = self.packet[r.SIG_SIZE:]

    def check(self, packet):
        return r.verify(self.engine, self.db, self.pub, self.token, packet)

    def test_round_trip_and_replay(self):
        self.assertEqual(len(self.check(self.packet)), 64)
        with self.assertRaises(ValueError):
            self.check(self.packet)

    def test_concurrent_use(self):
        def attempt(_):
            try:
                self.check(self.packet)
                return 1
            except ValueError:
                return 0
        with ThreadPoolExecutor(max_workers=2) as pool:
            self.assertEqual(sum(pool.map(attempt, range(2))), 1)

    def test_wrong_key_and_context(self):
        other = mldsa.MLDSA65PrivateKey.generate()
        with self.assertRaises(ValueError):
            r.verify(self.engine, self.db, other.public_key(), self.token, self.packet)
        with self.assertRaises(InvalidSignature):
            self.check(other.sign(self.payload, r.CONTEXT) + self.payload)
        with self.assertRaises(InvalidSignature):
            self.check(self.key.sign(self.payload, b"wrong") + self.payload)
        with self.assertRaises(ValueError):
            r.sign(self.engine, mldsa.MLDSA44PrivateKey.generate(), self.token)

    def test_bad_packet_never_consumes_challenge(self):
        for packet in (b"", self.packet[:-1], self.packet + b"!", self.packet[1:],
                       b"x" * (r.MAX_PACKET + 1)):
            with self.assertRaises((InvalidSignature, ValueError)):
                self.check(packet)
        self.check(self.packet)

    def test_valid_signature_needs_correct_challenge_and_depth(self):
        for token in (r.request(self.db, self.pub, 32), r.request(self.db, self.pub, 64)):
            with self.assertRaises(subprocess.CalledProcessError):
                r.verify(self.engine, self.db, self.pub, token, self.packet)
        self.check(self.packet)

    def test_authenticated_bad_proof_is_rejected(self):
        # A correct signature alone must never be enough.
        altered = self.payload[:-1] + bytes([self.payload[-1] ^ 1])
        for data in (altered, self.payload + b"extra"):
            with self.assertRaises(subprocess.CalledProcessError):
                self.check(self.key.sign(data, r.CONTEXT) + data)
        self.check(self.packet)

    def test_invalid_requests(self):
        for size in (0, 7, 12, 131072):
            with self.assertRaises(ValueError):
                r.request(self.db, self.pub, size)

    def test_binary_format_and_seed(self):
        from hashlib import sha3_256
        nonce = bytes.fromhex(self.token[8:])
        digest = sha3_256(b"rule30/seed/v1\0" + nonce).digest()
        bits = bytes(int(x) for b in digest[:8] for x in f"{b:08b}")
        header = b"rule30/receipt/v1\0rule30-vdf/winterfell/sha3-256/v2\0"
        self.assertTrue(self.payload.startswith(header + bytes.fromhex(self.token) + bits))
        for _ in range(31):
            bits = bytes(bits[i-1] ^ (b | bits[(i+1) % 64]) for i, b in enumerate(bits))
        self.assertEqual(self.check(self.packet), bits)

    @unittest.skipUnless(os.getenv("RULE30_OPENSSL_TEST"), "requires OpenSSL 3.5+ CLI")
    def test_encrypted_openssl_key(self):
        from secrets import token_hex
        password = token_hex(32).encode()
        pem = subprocess.run(
            ["openssl", "genpkey", "-algorithm", "ML-DSA-65", "-provparam",
             "ml-dsa.output_formats=seed-only", "-aes-256-cbc", "-pass", "stdin"],
            input=password + b"\n", capture_output=True, check=True,
        ).stdout
        key = ser.load_pem_private_key(pem, password)
        token = r.request(self.db, key.public_key(), 16)
        packet = r.sign(self.engine, key, token)
        self.assertEqual(len(r.verify(self.engine, self.db, key.public_key(), token, packet)), 64)

    @unittest.skipUnless(os.getenv("RULE30_OPENSSL_TEST"), "requires OpenSSL 3.5+ CLI")
    def test_openssl_interoperability(self):
        pub, msg, sig = [self.root / name for name in ("pub", "msg", "sig")]
        pub.write_bytes(self.pub.public_bytes(ser.Encoding.PEM, ser.PublicFormat.SubjectPublicKeyInfo))
        msg.write_bytes(self.payload)
        sig.write_bytes(self.packet[:r.SIG_SIZE])
        cmd = ["openssl", "pkeyutl", "-rawin", "-pkeyopt",
               "context-string:" + r.CONTEXT.decode(), "-in", msg]
        subprocess.run(cmd + ["-verify", "-pubin", "-inkey", pub, "-sigfile", sig], check=True)
        key = self.key.private_bytes(ser.Encoding.PEM, ser.PrivateFormat.PKCS8, ser.NoEncryption())
        signed = subprocess.run(cmd + ["-sign", "-inkey", "/dev/stdin"], input=key,
                                stdout=subprocess.PIPE, check=True).stdout
        self.check(signed + self.payload)


if __name__ == "__main__":
    unittest.main()
