import subprocess, os, time, re, statistics, pathlib, sqlite3
from datetime import datetime

env = dict(os.environ)
env.update({"GDK_BACKEND": "broadway", "BROADWAY_DISPLAY": ":5",
            "MAGNOA_PROFILE_DIR": "/tmp/opencode/magnoa-bench-profile"})
pathlib.Path("/tmp/opencode/magnoa-bench-profile").mkdir(parents=True, exist_ok=True)

def launch():
    return subprocess.Popen(["./target/release/magnoa"], env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

dbpath = "/tmp/opencode/magnoa-bench-profile/magnoa.sqlite3"
if not pathlib.Path(dbpath).exists():
    p = launch(); time.sleep(4); p.kill(); p.wait()
    db = sqlite3.connect(dbpath)
    db.execute("insert into settings(key,value) values('homepage','http://127.0.0.1:8765/') on conflict(key) do update set value=excluded.value")
    db.execute("delete from session_snapshots"); db.commit(); db.close()

results = []
for i in range(5):
    db = sqlite3.connect(dbpath)
    db.execute("delete from session_snapshots"); db.commit(); db.close()
    t0 = time.time()
    p = launch()
    start_ts = finish_ts = None
    deadline = t0 + 25
    while time.time() < deadline:
        line = p.stdout.readline()
        if not line:
            break
        clean = re.sub(r'\x1b\[[0-9;]*m', '', line)
        m = re.search(r'(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d+)Z', clean)
        if 'magnoa starting' in clean and m and start_ts is None:
            start_ts = m.group(1)
        if 'page load' in clean and 'Finished' in clean and m:
            finish_ts = m.group(1)
            break
    wall = time.time() - t0
    try:
        out = subprocess.check_output(
            ["bash", "-c", "pgrep -x magnoa; pgrep -x WebKitWebProcess; pgrep -x WebKitNetworkProcess"],
            text=True).split()
    except subprocess.CalledProcessError:
        out = []
    rss_kb = pss_kb = 0
    for pid in out:
        try:
            for l in open(f"/proc/{pid}/status"):
                if l.startswith("VmRSS:"):
                    rss_kb += int(l.split()[1])
        except Exception:
            pass
        try:
            for l in open(f"/proc/{pid}/smaps_rollup"):
                if l.startswith("Pss:"):
                    pss_kb += int(l.split()[1])
        except Exception:
            pass
    p.kill(); p.wait(timeout=5)
    dur = None
    if start_ts and finish_ts:
        dur = (datetime.fromisoformat(finish_ts) - datetime.fromisoformat(start_ts)).total_seconds()
    print(f"run{i+1}: wall={wall:.2f}s startup_log_delta={dur} RSS={rss_kb/1024:.1f}MB PSS={pss_kb/1024:.1f}MB procs={len(out)}", flush=True)
    if dur:
        results.append(dur)
    time.sleep(1)

if results:
    print(f"MEDIAN startup->page-finished = {statistics.median(results):.3f}s (min={min(results):.3f} max={max(results):.3f} n={len(results)})")
