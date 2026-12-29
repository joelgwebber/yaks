#!/tmp/ptyenv/bin/python
"""A fake terminal around a pty: runs a command on the slave, answers the terminal
queries a TUI makes (with a configurable one-way latency), sends keys, prints the screen.

usage: ptyharness.py [--lat MS] [--answer LIST] [--keys "t:key,t:key"] [--dur S] -- cmd...
"""
import os, pty, sys, time, select, fcntl, termios, struct, re, argparse, signal
import pyte

ap = argparse.ArgumentParser()
ap.add_argument("--lat", type=float, default=0, help="ms delay before each reply")
ap.add_argument("--answer", default="kbd,da1,dsr,cell,osc,kgfx",
                help="which queries get answered")
ap.add_argument("--keys", default="", help="t:keys,t:keys (seconds after start)")
ap.add_argument("--gap", type=float, default=0, help="ms extra between successive replies")
ap.add_argument("--dur", type=float, default=8)
ap.add_argument("--env", action="append", default=[])
ap.add_argument("--cwd", default=None)
ap.add_argument("--show", default="end", help="end|all")
ap.add_argument("cmd", nargs="+")
a = ap.parse_args()
answer = set(a.answer.split(","))

ROWS, COLS = 30, 100
pid, fd = pty.fork()
if pid == 0:
    env = dict(os.environ)
    for k in ("TERM_PROGRAM", "TERM_PROGRAM_VERSION", "TMUX", "WEZTERM_EXECUTABLE", "KITTY_WINDOW_ID",
              "ITERM_SESSION_ID", "COLORTERM", "COLORFGBG"):
        env.pop(k, None)
    env["TERM"] = "xterm-256color"
    env["SSH_TTY"] = "/dev/pts/0"
    env["SSH_CONNECTION"] = "1.2.3.4 5 6.7.8.9 22"
    env["YAKS_NO_AUTOSYNC"] = "1"
    for e in a.env:
        k, _, v = e.partition("=")
        env[k] = v
    if a.cwd:
        os.chdir(a.cwd)
    os.execvpe(a.cmd[0], a.cmd, env)

fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
screen = pyte.Screen(COLS, ROWS)
stream = pyte.ByteStream(screen)
t0 = time.time()
pending = []  # (due, bytes)
log = []

keys = []
for item in filter(None, a.keys.split(",")):
    t, _, k = item.partition(":")
    k = (k.replace("\\e", "\x1b").replace("\\r", "\r").replace("\\x03", "\x03"))
    keys.append((float(t), k))
keys.sort()

QUERIES = [
    (rb"\x1b\[\?u", "kbd", b"\x1b[?0u"),
    (rb"\x1b\[c", "da1", b"\x1b[?62;4;22c"),
    (rb"\x1b\[5n", "dsr", b"\x1b[0n"),
    (rb"\x1b\[16t", "cell", b"\x1b[6;20;10t"),
    (rb"\x1b\]10;\?(\x07|\x1b\\)", "osc", b"\x1b]10;rgb:cccc/cccc/cccc\x1b\\"),
    (rb"\x1b\]11;\?(\x07|\x1b\\)", "osc", b"\x1b]11;rgb:1111/1111/1111\x1b\\"),
    (rb"\x1b_G[^\x1b]*\x1b\\", "kgfx", b"\x1b_Gi=31;OK\x1b\\"),
]
buf = b""
stdin_closed = False
ended = False
while True:
    now = time.time() - t0
    if now > a.dur:
        break
    while keys and keys[0][0] <= now:
        _, k = keys.pop(0)
        os.write(fd, k.encode())
        log.append((now, "KEY", k))
    while pending and pending[0][0] <= now:
        _, b = pending.pop(0)
        os.write(fd, b)
        log.append((now, "REPLY", b))
    r, _, _ = select.select([fd], [], [], 0.01)
    if r:
        try:
            data = os.read(fd, 65536)
        except OSError:
            ended = True
            break
        if not data:
            ended = True
            break
        stream.feed(data)
        buf += data
        # replies, in the order the queries appear
        found = []
        for rx, name, rep in QUERIES:
            for m in re.finditer(rx, buf):
                found.append((m.start(), name, rep))
        if found:
            found.sort()
            for i, (_, name, rep) in enumerate(found):
                if name in answer:
                    pending.append((now + a.lat / 1000.0 + i * a.gap / 1000.0, rep))
                log.append((now, "QUERY", name))
            pending.sort(key=lambda x: x[0])
            # consume
            last = max(m.end() for rx, name, rep in QUERIES for m in re.finditer(rx, buf))
            buf = buf[last:]
        buf = buf[-200:]
        if a.show == "all":
            pass

print("\n".join(f"{t:6.2f}s {k:6} {v!r}" for t, k, v in log))
print("exited" if ended else "still running")
print("-" * COLS)
for y, line in enumerate(screen.display):
    mark = " "
    row = screen.buffer[y]
    bgs = {row[x].bg for x in range(COLS)} - {"default"}
    rev = any(row[x].reverse for x in range(COLS))
    if bgs or rev:
        mark = ">"
    print(mark + line.rstrip())
try:
    os.kill(pid, signal.SIGKILL)
except ProcessLookupError:
    pass
