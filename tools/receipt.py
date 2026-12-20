"""Optional ML-DSA-65 authentication for the Rule 30 receipt example."""

import argparse
import getpass
import secrets
import sqlite3
import subprocess
from contextlib import closing
from pathlib import Path

from cryptography.exceptions import InvalidSignature, UnsupportedAlgorithm
from cryptography.hazmat.primitives import serialization as ser
from cryptography.hazmat.primitives.asymmetric.mldsa import (
    MLDSA65PrivateKey, MLDSA65PublicKey,
)

CONTEXT = b"rule30-vdf/receipt/v1"
SIG_SIZE = 3309
MAX_PACKET = SIG_SIZE + (1 << 20)
ENGINE = Path(__file__).resolve().parents[1] / "target/release/examples/receipt"


def public_key(path):
    key = ser.load_pem_public_key(path.read_bytes())
    if not isinstance(key, MLDSA65PublicKey):
        raise ValueError("a pinned ML-DSA-65 public key is required")
    return key


def key_id(key):
    return key.public_bytes(ser.Encoding.DER, ser.PublicFormat.SubjectPublicKeyInfo)


def parse_request(token):
    if len(token) != 72 or bytes.fromhex(token).hex() != token:
        raise ValueError("invalid request token")
    rows = int(token[:8], 16)
    if not 8 <= rows <= 65536 or rows & (rows - 1):
        raise ValueError("rows must be a power of two from 8 to 65536")
    return str(rows), token[8:]


def request(db, key, rows):
    """Register the expected job and trusted key in verifier-controlled storage."""
    token = f"{rows:08x}" + secrets.token_hex(32)
    parse_request(token)
    with closing(sqlite3.connect(db)) as conn, conn:
        conn.execute("CREATE TABLE IF NOT EXISTS pending(token TEXT PRIMARY KEY, signer BLOB NOT NULL)")
        conn.execute("INSERT INTO pending VALUES (?, ?)", (token, key_id(key)))
    return token


def run_engine(engine, action, token, data=b""):
    result = subprocess.run(
        [str(engine.resolve(strict=True)), action, *parse_request(token)],
        input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=600,
    )
    return result.stdout


def sign(engine, key, token):
    if not isinstance(key, MLDSA65PrivateKey):
        raise ValueError("only ML-DSA-65 signing keys are accepted")
    # The helper creates and verifies the proof locally. No arbitrary file signing.
    payload = run_engine(engine, "emit", token)
    if not payload or len(payload) > MAX_PACKET - SIG_SIZE:
        raise ValueError("bad payload size")
    signature = key.sign(payload, CONTEXT)
    key.public_key().verify(signature, payload, CONTEXT)
    return signature + payload


def verify(engine, db, key, token, packet):
    """Return the 64 cells only after signature, proof and single-use checks pass."""
    parse_request(token)
    if not isinstance(key, MLDSA65PublicKey):
        raise ValueError("only ML-DSA-65 verification keys are accepted")
    if not SIG_SIZE < len(packet) <= MAX_PACKET:
        raise ValueError("invalid packet size")
    params = (token, key_id(key))
    where = " WHERE token=? AND signer=?"
    with closing(sqlite3.connect(db)) as conn, conn:
        if not conn.execute("SELECT 1 FROM pending" + where, params).fetchone():
            raise ValueError("unknown, mismatched or consumed request")
        payload = packet[SIG_SIZE:]
        key.verify(packet[:SIG_SIZE], payload, CONTEXT)
        result = run_engine(engine, "check", token, payload)
        end = bytes.fromhex(result.decode("ascii"))
        if len(end) != 64 or max(end) > 1:
            raise ValueError("invalid verifier output")
        # Only one concurrent consumer can commit a successful deletion.
        if conn.execute("DELETE FROM pending" + where, params).rowcount != 1:
            raise ValueError("request already consumed")
    return end


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--engine", type=Path, default=ENGINE, help="trusted Rust helper executable")
    commands = p.add_subparsers(dest="action", required=True)
    issue = commands.add_parser("request")
    issue.add_argument("--rows", required=True, type=int)
    create = commands.add_parser("sign")
    create.add_argument("--private", required=True, type=Path, help="encrypted seed-only ML-DSA-65 PKCS#8 PEM")
    create.add_argument("--out", required=True, type=Path)
    check = commands.add_parser("verify")
    check.add_argument("--packet", required=True, type=Path)
    for cmd in (issue, check):
        cmd.add_argument("--db", required=True, type=Path)
        cmd.add_argument("--public", required=True, type=Path)
    for cmd in (create, check):
        cmd.add_argument("--token", required=True)
    args = p.parse_args()
    try:
        if args.action == "request":
            print(request(args.db, public_key(args.public), args.rows))
        elif args.action == "sign":
            parse_request(args.token)
            pem = args.private.read_bytes()
            if not pem.startswith(b"-----BEGIN ENCRYPTED PRIVATE KEY-----"):
                raise ValueError("use encrypted seed-only PKCS#8 PEM")
            password = getpass.getpass("Signing key passphrase: ").encode()
            if not password:
                raise ValueError("empty signing key passphrase")
            key = ser.load_pem_private_key(pem, password)
            del password, pem
            packet = sign(args.engine, key, args.token)
            with args.out.open("xb") as f:
                f.write(packet)
        else:
            with args.packet.open("rb") as f:
                packet = f.read(MAX_PACKET + 1)
            end = verify(args.engine, args.db, public_key(args.public), args.token, packet)
            print("ML-DSA-65 signature and Rule 30 trace verified")
            print("Final cells", "".join(map(str, end)))
    except subprocess.CalledProcessError:
        p.exit(1, "Rust helper rejected the job or proof\n")
    except InvalidSignature:
        p.exit(1, "Rejected ML-DSA-65 signature\n")
    except (OSError, EOFError, TypeError, ValueError, UnsupportedAlgorithm,
            subprocess.SubprocessError, sqlite3.Error) as error:
        p.exit(1, f"Receipt operation failed — {error}\n")


if __name__ == "__main__":
    main()
