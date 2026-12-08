"""Run a command with a wall-clock timeout: run-with-timeout.py SECONDS COMMAND...

Kills the whole process group when the time is up and exits 124.
"""
import os
import signal
import subprocess
import sys

seconds = int(sys.argv[1])
process = subprocess.Popen(sys.argv[2:], start_new_session=True)
try:
    sys.exit(process.wait(timeout=seconds))
except subprocess.TimeoutExpired:
    os.killpg(process.pid, signal.SIGKILL)
    print("TIMEOUT after %d seconds" % seconds)
    sys.exit(124)
