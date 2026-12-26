"""Shared test fixtures: a packaged model, an owner key and a sample realm key."""

import base64

import pytest
from cca_attestation import Policy
from cca_attestation.signature import key_hash
from cca_attestation.testing import SAMPLE_KEY, SAMPLE_REALM, realm_claims, sample_token
from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric import ec
from fastapi.testclient import TestClient
from model_delivery import package_model

from model_delivery_server.app import bound_challenge, create_app
from model_delivery_server.package import load_package
from model_delivery_server.verifiers import CcaVerifier

MODEL = {"model_id": "test-model", "version": 3}
POLICY = Policy((SAMPLE_REALM,), frozenset({key_hash(SAMPLE_KEY.public_key())}))


class Tee:
    """Plays the TEE: a fresh key and a CCA-shaped token over SHA-256(N || e_pub)."""

    def __init__(self, nonce: bytes, **claim_options):
        self.private_key = ec.generate_private_key(ec.SECP256R1())
        self.public_key = self.private_key.public_key().public_bytes(
            serialization.Encoding.X962, serialization.PublicFormat.UncompressedPoint)
        self.token = sample_token(realm_claims(bound_challenge(nonce, self.public_key), **claim_options))

    def request(self, session_id: str) -> dict:
        return {
            "session_id": session_id,
            "evidence": {"format": "cca-token", "token": base64.b64encode(self.token).decode()},
            "ephemeral_public_key": base64.b64encode(self.public_key).decode(),
        }


@pytest.fixture
def signing_key():
    return ec.generate_private_key(ec.SECP256R1())


@pytest.fixture
def package(tmp_path, signing_key):
    model = tmp_path / "model.gguf"
    model.write_bytes(bytes(range(256)) * 600)
    package_model(model, tmp_path / "package", "test-model", 3, signing_key)
    return load_package(tmp_path / "package", signing_key)


@pytest.fixture
def make_client(package, signing_key):
    def make(debug_errors=False, policy=POLICY, evidence_dir=None):
        return TestClient(create_app(package, signing_key, [CcaVerifier(policy)], debug_errors, evidence_dir))
    return make


@pytest.fixture
def client(make_client):
    return make_client()


def open_session(client) -> tuple[str, bytes]:
    body = client.post("/challenge", json=MODEL).json()
    return body["session_id"], base64.b64decode(body["nonce"])
