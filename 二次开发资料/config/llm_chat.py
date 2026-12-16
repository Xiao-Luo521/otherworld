# -*- coding: utf-8 -*-
"""系统面板的大模型后端：从 stdin 读 JSON 请求体，输出回复正文。

用 urllib 并显式禁用代理，绕开 curl 在游戏子进程里解析代理失败（退出码 5）的问题。
密钥只从 llm.toml 读取，不打印、不写日志。
"""
import json
import os
import sys
import time
import traceback
import urllib.request

CONFIG = r"E:\weword-data\system-realm\config\llm.toml"
DEBUG_LOG = r"E:\weword-data\system-realm\config\llm_debug.log"


def dbg(msg):
    """全程诊断日志：脚本是否被执行、走到哪一步、环境变量、异常。"""
    try:
        with open(DEBUG_LOG, "a", encoding="utf-8") as f:
            f.write("%s [pid=%s] %s\n" % (
                time.strftime("%H:%M:%S"), os.getpid(), msg))
    except Exception:
        pass


dbg("=== script start argv=%r ver=%s cwd=%s ===" % (sys.argv, sys.version.split()[0], os.getcwd()))
dbg("proxy env: http=%r https=%r all=%r NO_PROXY=%r" % (
    os.environ.get("http_proxy"), os.environ.get("https_proxy"),
    os.environ.get("all_proxy"), os.environ.get("NO_PROXY")))


def load_config():
    cfg = {}
    with open(CONFIG, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#") or line.startswith("["):
                continue
            if "=" in line:
                k, v = line.split("=", 1)
                cfg[k.strip()] = v.strip().strip('"').strip("'")
    for key in ("base_url", "model", "api_key"):
        if not cfg.get(key):
            raise RuntimeError("配置缺少 " + key)
    return cfg


def main():
    dbg("main enter")
    cfg = load_config()
    dbg("config loaded, base=%r" % cfg["base_url"])
    url = cfg["base_url"].rstrip("/") + "/v1/chat/completions"
    body = sys.stdin.buffer.read()
    dbg("body read, len=%d" % len(body))

    # 显式禁用一切代理：ProxyHandler({}) 让 urllib 不走环境变量里的代理
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    req = urllib.request.Request(
        url,
        data=body,
        headers={
            "Content-Type": "application/json",
            "Authorization": "Bearer " + cfg["api_key"],
        },
        method="POST",
    )
    try:
        dbg("opening request")
        resp = opener.open(req, timeout=45)
        dbg("got response status=%s" % resp.status)
        data = resp.read().decode("utf-8", "replace")
        dbg("response len=%d head=%r" % (len(data), data[:80]))
        obj = json.loads(data)
        content = obj["choices"][0]["message"].get("content") or ""
        dbg("content extracted len=%d" % len(content))
        sys.stdout.write(content)
        sys.stdout.flush()
        dbg("done ok")
    except Exception as exc:  # noqa: BLE001
        dbg("EXCEPTION: %r\n%s" % (exc, traceback.format_exc()))
        sys.stderr.write("LLM_ERROR: " + repr(exc))
        sys.exit(1)


if __name__ == "__main__":
    main()
