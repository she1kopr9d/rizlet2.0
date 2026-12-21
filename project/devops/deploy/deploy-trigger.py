#!/usr/bin/env python3
import os
import socket
import subprocess

path = os.path.join(os.environ["XDG_RUNTIME_DIR"], "rizlet-deploy-trigger.sock")
try:
    os.unlink(path)
except FileNotFoundError:
    pass

with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as server:
    server.bind(path)
    os.chmod(path, 0o666)
    server.listen(8)
    while True:
        connection, _ = server.accept()
        with connection:
            if connection.recv(64).strip() == b"DEPLOY":
                subprocess.run(
                    ["systemctl", "--user", "start", "--no-block", "rizlet-deploy.service"],
                    check=False,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                connection.sendall(b"accepted\n")
