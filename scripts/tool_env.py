"""Keep build and GitHub credentials out of local test and packaging subprocesses."""
import os


CREDENTIAL_KEYS = (
    "GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN", "GITHUB_ENTERPRISE_TOKEN",
    "GIT_ASKPASS", "ACTIONS_RUNTIME_TOKEN", "ACTIONS_ID_TOKEN_REQUEST_TOKEN",
    "CARGO_REGISTRY_TOKEN",
)


def run_local(entry, *args):
    # Invoke only at CLI entry. Importing helpers (e.g. from the release
    # verifier that queries GitHub) must not modify the caller's environment.
    for key in CREDENTIAL_KEYS:
        os.environ.pop(key, None)
    return entry(*args)
