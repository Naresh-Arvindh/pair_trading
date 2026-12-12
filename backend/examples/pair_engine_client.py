"""Tiny standard-library client for the Pair Engine developer toolkit."""
import json
from urllib.request import Request, urlopen


class PairEngine:
    def __init__(self, base_url="http://127.0.0.1:8080", timeout=180):
        self.base_url = base_url.rstrip("/")
        self.timeout = timeout

    def get(self, path):
        with urlopen(self.base_url + path, timeout=self.timeout) as response:
            return json.load(response)

    def post(self, path, payload):
        request = Request(
            self.base_url + path,
            data=json.dumps(payload).encode(),
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urlopen(request, timeout=self.timeout) as response:
            return json.load(response)


if __name__ == "__main__":
    engine = PairEngine()
    print("Health:", engine.get("/api/v1/health"))
    print("India candidate count:", engine.get("/api/v1/benchmark/candidates?market=india")["candidate_count"])
    # Network-backed historical benchmark; may take a while and Yahoo can rate-limit.
    # print(engine.post("/api/v1/benchmark/pairs", {"market": "india"}))
    # Use independently reviewed labels for risk evaluation; these are examples only.
    # print(engine.post("/api/v1/benchmark/risk", {"cases": [
    #     {"id": "case-1", "pair": "PEP-KO", "headline": "...", "expected": "REVIEW"}
    # ]}))
