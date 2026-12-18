#!/usr/bin/env python3
"""Isolated substitute processes for the Qt Quick integration test."""
import json
import os
from pathlib import Path
import sys

out = Path(os.environ["OTACON_FIXTURE_DIR"])
program = Path(sys.argv[0]).name
if program == "gtk-launch":
    (out / "launch").write_text(" ".join(sys.argv[1:]))
    sys.exit(0)
if program == "spectacle":
    assert "--region" in sys.argv and "--background" in sys.argv
    Path(sys.argv[-1]).write_bytes((out / "sample.png").read_bytes())
    sys.exit(0)

thread = "00000000-0000-4000-8000-000000000001"
turn = "turn-for-test"
flags = {sys.argv[i + 1]: False for i, a in enumerate(sys.argv) if a == "--disable"}
def emit(msg):
    print(json.dumps(msg), flush=True)

for line in sys.stdin:
    req = json.loads(line)
    method = req["method"]
    with (out / "actions").open("a") as log:
        print(method, file=log)
    if "id" not in req:
        continue
    result = {}
    if method == "config/read":
        result = {"config": {"approval_policy": "never", "sandbox_mode": "read-only", "web_search": "disabled", "features": flags}}
    elif method == "account/read":
        result = {"account": {"type": "chatgpt", "email":"test@example.invalid"}}
    elif method == "mcpServerStatus/list":
        result = {"data": [], "nextCursor": None}
    elif method in ("thread/start","thread/resume"):
        result = {"sandbox": {"type": "readOnly", "networkAccess": False}, "approvalPolicy": "never", "modelProvider":"openai", "thread":{"id":thread}}
    elif method == "turn/start":
        assert req["params"]["environments"] == []
        result = {"turn": {"id": turn}}
    emit({"id":req["id"],"result":result})
    if method == "turn/start":
        emit({"method":"item/agentMessage/delta","params":{"threadId":thread,"turnId":turn,"delta":"Sample response"}})
        if req["params"]["input"][0]["text"] == "Cancel this test":
            continue
        assert req["params"]["input"][1]["type"] == "localImage"
        assert Path(req["params"]["input"][1]["path"]).is_file()
    if method in ("turn/start","turn/interrupt"):
        status = "interrupted" if method == "turn/interrupt" else "completed"
        emit({"method":"turn/completed","params":{"threadId":thread,"turn":{"id":turn,"status":status}}})
