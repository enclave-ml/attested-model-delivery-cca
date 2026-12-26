"""Evidence verifiers, one per evidence format."""

import base64
from typing import Protocol

from cca_attestation import AttestationError, Policy, verify


class EvidenceRejected(Exception):
    """The evidence failed a check. The message names it."""


class Verifier(Protocol):
    format: str

    def verify(self, evidence: dict, challenge: bytes) -> None:
        """Raises EvidenceRejected unless `evidence` is acceptable and attests `challenge`."""


class CcaVerifier:
    """`cca-token`: a CCA attestation token, checked with cca-attestation."""

    format = "cca-token"

    def __init__(self, policy: Policy):
        self.policy = policy

    def verify(self, evidence: dict, challenge: bytes) -> None:
        token = evidence.get("token")
        if not isinstance(token, str):
            raise EvidenceRejected("token must be a base64 string")
        try:
            data = base64.b64decode(token, validate=True)
        except ValueError:
            raise EvidenceRejected("token is not valid base64")
        try:
            verify(data, challenge, self.policy)
        except AttestationError as error:
            raise EvidenceRejected(str(error)) from error
