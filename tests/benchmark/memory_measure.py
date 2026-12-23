import subprocess, os, time, re, pathlib
env = dict(os.environ)
env.update({"GDK_BACKEND": "broadway", "BROADWAY_DISPLAY": ":5",
            "MAGNOA_PROFILE_DIR": "/tmp/opencode/magnoa-bench-profile"})
p = subprocess.Popen(["./target/release/magnoa"], env=env,
                     stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
deadline = time.time() + 25
while time.time() < deadline:
    line = p.stdout.readline()
    if not line:
        break
    if 'page load' in line and 'Finished' in line:
        break
time.sleep(2)  # settle toward idle (not full 60s PRD settle)
out = subprocess.check_output(
    ["bash", "-c", "pgrep -f 'target/release/magnoa'; pgrep -f WebKitWebProcess; pgrep -f WebKitNetworkProcess"],
    text=True).split()
rss = pss = 0
detail = []
for pid in out:
    try:
        name = open(f"/proc/{pid}/comm").read().strip()
    except Exception:
        name = "?"
    r = s = 0
    try:
        for l in open(f"/proc/{pid}/status"):
            if l.startswith("VmRSS:"):
                r = int(l.split()[1])
    except Exception:
        pass
    try:
        for l in open(f"/proc/{pid}/smaps_rollup"):
            if l.startswith("Pss:"):
                s = int(l.split()[1])
    except Exception:
        pass
    rss += r; pss += s
    detail.append(f"{name}({pid}) RSS={r/1024:.1f}MB PSS={s/1024:.1f}MB")
print("\n".join(detail))
print(f"TOTAL RSS={rss/1024:.1f}MB PSS={pss/1024:.1f}MB procs={len(out)}")
p.kill(); p.wait(timeout=5)
