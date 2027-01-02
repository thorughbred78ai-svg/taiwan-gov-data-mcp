# MIT License - Copyright (c) HHHuang
"""Langflow custom component. Calls a local/public API only; no embedded keys.
cannot_judge in responses never means safe/good."""
import json, urllib.request, urllib.parse
try:
    from lfx.custom.custom_component.component import Component
    from lfx.io import MessageTextInput, StrInput, DropdownInput, Output
    from lfx.schema import Data
except ImportError:  # Langflow < 1.7 import path
    from langflow.custom import Component
    from langflow.io import MessageTextInput, StrInput, DropdownInput, Output
    from langflow.schema import Data

def _get(base_url, path, params=None):
    url = base_url.rstrip("/") + path
    if params:
        url += "?" + urllib.parse.urlencode({k: v for k, v in params.items() if v})
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode("utf-8", "replace"))

def _post(base_url, path, payload):
    req = urllib.request.Request(base_url.rstrip("/") + path,
        data=json.dumps(payload).encode(), headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.loads(r.read().decode("utf-8", "replace"))

class TaiwanWaterDataComponent(Component):
    display_name = "Taiwan Water Data"
    description = "Taiwan Water Data via local API (MIT, HHHuang). Read-only; cannot_judge never means safe."
    icon = "database"
    name = "TaiwanWaterDataComponent"
    inputs = [
        StrInput(name="base_url", display_name="Base URL", value="http://127.0.0.1:8936"),
        DropdownInput(name="endpoint", display_name="Endpoint", options=['/api/wra-water', '/api/stats', '/api/sources', '/api/coverage/taiwan', '/api/drought/indices', '/api/health'], value="/api/wra-water"),
        MessageTextInput(name="query", display_name="Query (optional)", value=""),
    ]
    outputs = [Output(display_name="Data", name="data", method="build_data")]

    def build_data(self) -> Data:
        try:
            result = _get(self.base_url, self.endpoint, {"q": self.query} if self.query else None)
        except Exception as e:  # honest failure, never fabricated data
            result = {"status": "cannot_judge", "error": str(e),
                      "note": "API unreachable or error; cannot_judge never means safe."}
        data = Data(data=result if isinstance(result, dict) else {"result": result})
        self.status = data
        return data
