#!/usr/bin/env python3
"""Magnoa v0.1.1 reproducible benchmark suite (Linux/Wayland).

Prerequisites:
  - standalone AppImage (preferred), or another standalone custom-protocol
    build. Plain cargo release binaries are not standalone and are rejected.

Scenarios (own throwaway HTTP server + temp profiles, nothing of the
user's real profile is touched):
  startup   5 runs, median of (log "magnoa starting" -> first page Finished)
  tabs      RSS/PSS totals (main process + descendants) at 1 / 5 / 10 / 20 tabs
  suspend   5 tabs with 30 s suspension timeout: PSS series until the
            suspension pass destroys idle webviews, then resume one tab
  cpu       idle CPU over 60 s (utime+stime deltas, % of one core)

Usage: python3 tests/benchmark/validation_bench.py [path-to-magnoa-binary]
"""
import os
import pathlib
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from queue import Queue, Empty

_DEFAULT_APPIMAGE = "./target/release/bundle/appimage/Magnoa_0.1.1_amd64.AppImage"
BIN = sys.argv[1] if len(sys.argv) > 1 else (
    _DEFAULT_APPIMAGE if os.path.isfile(_DEFAULT_APPIMAGE) else "./target/release/magnoa"
)

PAGE = b"<!doctype html><title>Bench Page</title><h1>Magnoa bench page</h1>"


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        if self.path in ("/404", "/500"):
            status = 404 if self.path == "/404" else 500
            body = f"<title>{status}</title><h1>{status} benchmark response</h1>".encode()
            self.send_response(status)
            self.send_header("Content-Type", "text/html")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(PAGE)))
        self.end_headers()
        self.wfile.write(PAGE)


server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
PORT = server.server_address[1]
threading.Thread(target=server.serve_forever, daemon=True).start()
BASE = f"http://127.0.0.1:{PORT}/"


def descendants(root_pid):
    children = {}
    for p in pathlib.Path("/proc").glob("[0-9]*"):
        try:
            stat = (p / "stat").read_text().split()
            ppid = int(stat[3])
            children.setdefault(ppid, []).append(int(p.name))
        except Exception:
            continue
    out, stack = [root_pid], [root_pid]
    while stack:
        cur = stack.pop()
        for ch in children.get(cur, []):
            out.append(ch)
            stack.append(ch)
    return out


def mem_snapshot(root_pid):
    rss = pss = 0
    pids = descendants(root_pid)
    for pid in pids:
        try:
            for line in open(f"/proc/{pid}/status"):
                if line.startswith("VmRSS:"):
                    rss += int(line.split()[1])
        except Exception:
            pass
        try:
            for line in open(f"/proc/{pid}/smaps_rollup"):
                if line.startswith("Pss:"):
                    pss += int(line.split()[1])
        except Exception:
            pass
    return rss / 1024, pss / 1024, len(pids)


def cpu_jiffies(root_pid):
    total = 0
    for pid in descendants(root_pid):
        try:
            f = open(f"/proc/{pid}/stat").read().split()
            total += int(f[13]) + int(f[14])  # utime + stime
        except Exception:
            pass
    return total


class AppRun:
    def __init__(self, profile, extra_env):
        self.profile = profile
        env = dict(os.environ)
        env["MAGNOA_PROFILE_DIR"] = profile
        env.update(extra_env)
        self.proc = subprocess.Popen(
            [BIN], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, bufsize=1)
        self.lines = Queue()
        self.thread = threading.Thread(target=self._pump, daemon=True)
        self.thread.start()

    def _pump(self):
        try:
            for line in self.proc.stdout:
                self.lines.put(re.sub(r"\x1b\[[0-9;]*m", "", line))
        except Exception:
            pass

    def wait_for(self, needle, timeout=30):
        deadline = time.time() + timeout
        seen = []
        while time.time() < deadline:
            try:
                line = self.lines.get(timeout=max(0.1, deadline - time.time()))
            except Empty:
                break
            seen.append(line)
            if needle in line:
                return line, seen
        return None, seen

    def wait_finished_count(self, n, timeout=30):
        deadline = time.time() + timeout
        count = 0
        events = []
        while time.time() < deadline and count < n:
            try:
                line = self.lines.get(timeout=max(0.1, deadline - time.time()))
            except Empty:
                break
            events.append(line)
            if "page load" in line and "Finished" in line:
                count += 1
        return count, events

    def stop(self):
        try:
            self.proc.kill()
            self.proc.wait(timeout=5)
        except Exception:
            pass


def seed_profile(profile, settings, extra_env=None):
    env = dict(os.environ)
    env["MAGNOA_PROFILE_DIR"] = profile
    env.update(extra_env or {})
    p = subprocess.Popen([BIN], env=env, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)
    time.sleep(4)
    p.kill()
    p.wait()
    db = sqlite3.connect(f"{profile}/magnoa.sqlite3")
    for k, v in settings.items():
        db.execute(
            "insert into settings(key,value) values(?,?) "
            "on conflict(key) do update set value=excluded.value", (k, v))
    db.execute("delete from session_snapshots")
    db.commit()
    db.close()


def fresh_profile(tag):
    d = tempfile.mkdtemp(prefix=f"magnoa-bench-{tag}-")
    return d


def scenario_shell_only():
    profile = fresh_profile("shell")
    seed_profile(profile, {"homepage": BASE}, {"MAGNOA_VALIDATION_SHELL_ONLY": "1"})
    run = AppRun(profile, {"MAGNOA_VALIDATION_SHELL_ONLY": "1"})
    time.sleep(5)
    rss, pss, nproc = mem_snapshot(run.proc.pid)
    print(f"SHELL_ONLY RSS={rss:.1f}MB PSS={pss:.1f}MB procs={nproc}")
    run.stop()
    shutil.rmtree(profile, ignore_errors=True)
    return rss, pss


def scenario_startup():
    profile = fresh_profile("startup")
    seed_profile(profile, {"homepage": BASE})
    deltas = []
    for i in range(5):
        db = sqlite3.connect(f"{profile}/magnoa.sqlite3")
        db.execute("delete from session_snapshots")
        db.commit()
        db.close()
        run = AppRun(profile, {})
        t_start = t_finish = None
        deadline = time.time() + 25
        while time.time() < deadline and t_finish is None:
            try:
                line = run.lines.get(timeout=max(0.1, deadline - time.time()))
            except Empty:
                break
            m = re.search(r"(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d+)Z", line)
            if m and "magnoa starting" in line and t_start is None:
                t_start = m.group(1)
            if m and "page load" in line and "Finished" in line:
                t_finish = m.group(1)
        run.stop()
        if t_start and t_finish:
            d = (datetime.fromisoformat(t_finish) - datetime.fromisoformat(t_start)).total_seconds()
            deltas.append(d)
            print(f"  startup run{i+1}: {d:.3f}s", flush=True)
        time.sleep(1)
    if deltas:
        print(f"STARTUP median={statistics.median(deltas):.3f}s min={min(deltas):.3f} "
              f"max={max(deltas):.3f} n={len(deltas)}")
    shutil.rmtree(profile, ignore_errors=True)


def scenario_tabs(n):
    profile = fresh_profile(f"tabs{n}")
    seed_profile(profile, {"homepage": BASE})
    env = {"MAGNOA_VALIDATION_TABS": str(n), "MAGNOA_VALIDATION_URL": BASE}
    run = AppRun(profile, env)
    count, _ = run.wait_finished_count(n, timeout=30)
    time.sleep(5)
    rss, pss, nproc = mem_snapshot(run.proc.pid)
    print(f"TABS n={n} loaded={count} RSS={rss:.1f}MB PSS={pss:.1f}MB procs={nproc}")
    run.stop()
    shutil.rmtree(profile, ignore_errors=True)
    return rss, pss


def scenario_suspend_and_cpu():
    profile = fresh_profile("suspend")
    seed_profile(profile, {"homepage": BASE, "suspend_timeout_secs": "30"})
    env = {
        "MAGNOA_VALIDATION_TABS": "5",
        "MAGNOA_VALIDATION_URL": BASE,
        "MAGNOA_VALIDATION_RESUME_SECS": "100",
    }
    run = AppRun(profile, env)
    count, _ = run.wait_finished_count(5, timeout=30)
    time.sleep(5)
    rss0, pss0, np0 = mem_snapshot(run.proc.pid)
    print(f"SUSPEND baseline tabs=5 loaded={count} RSS={rss0:.1f}MB PSS={pss0:.1f}MB procs={np0}")
    # CPU idle sample while loaded, pre-suspension (tabs idle but live)
    j0 = cpu_jiffies(run.proc.pid)
    t0 = time.time()
    time.sleep(20)
    j1 = cpu_jiffies(run.proc.pid)
    dt = time.time() - t0
    hz = os.sysconf("SC_CLK_TCK")
    cpu_pct_1core = (j1 - j0) / hz / dt * 100
    print(f"CPU idle-ish (20s, tabs live) = {cpu_pct_1core:.2f}% of one core")
    # Poll PSS until suspension pass (30s tick, 30s timeout -> by ~70s) + resume at 100s
    resumed = False
    series = []
    deadline = time.time() + 110
    while time.time() < deadline:
        time.sleep(10)
        rss, pss, np_ = mem_snapshot(run.proc.pid)
        series.append((round(time.time() - t0), round(pss)))
        print(f"  t+{int(time.time()-t0)}s RSS={rss:.1f}MB PSS={pss:.1f}MB procs={np_}", flush=True)
        if not resumed:
            # drain queue non-blocking, look for resume log
            try:
                while True:
                    line = run.lines.get_nowait()
                    if "suspended tab resumed" in line:
                        resumed = True
            except Empty:
                pass
        if resumed and len(series) > 12:
            break
    rss1, pss1, np1 = mem_snapshot(run.proc.pid)
    print(f"SUSPEND+RESUME final RSS={rss1:.1f}MB PSS={pss1:.1f}MB procs={np1} resumed={resumed}")
    print(f"SUSPEND PSS baseline={pss0:.1f}MB final={pss1:.1f}MB series={series}")
    run.stop()
    shutil.rmtree(profile, ignore_errors=True)


if __name__ == "__main__":
    print(f"Magnoa validation benchmark — binary={BIN} testserver={BASE}")
    print(f"host: {os.uname().sysname} {os.uname().release} x86_64")
    scenario_shell_only()
    scenario_startup()
    for n in (1, 5, 10, 20):
        scenario_tabs(n)
    scenario_suspend_and_cpu()
    server.shutdown()
    print("DONE")
