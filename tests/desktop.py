#!/usr/bin/python3
"""Exercise actual spatial controls via the WM fixture's private simulated seat."""
import argparse
import contextlib
import json
import os
from pathlib import Path
import selectors
import socket
import subprocess
import tempfile
import time


def until(probe, timeout=8):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if probe():
            return
        time.sleep(.025)
    raise RuntimeError('expected session state timed out')


@contextlib.contextmanager
def child(*cmd, **kwargs):
    proc = subprocess.Popen(cmd, **kwargs)
    try:
        yield proc
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=5)


def run(target, broker_binary):
    with tempfile.TemporaryDirectory() as tmp, contextlib.ExitStack() as stack:
        base = Path(tmp)
        wm_socket, settings = base/'desktop.sock', base/'settings.sock'
        env = {**os.environ, 'XDG_RUNTIME_DIR': tmp, 'XDG_DATA_HOME': str(base/'data'),
               'PATH': str(target) + os.pathsep + os.environ['PATH']}
        wm = stack.enter_context(child(target/'examples/cognitive_fixture', wm_socket,
                                 env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0))
        def reply():
            with selectors.DefaultSelector() as selector:
                selector.register(wm.stdout, selectors.EVENT_READ)
                if not selector.select(5):
                    raise RuntimeError('WM did not reply')
            line = wm.stdout.readline().decode().strip()
            if not line:
                raise RuntimeError("WM exited")
            return line
        until(lambda: reply() == 'ready')
        def command(line):
            wm.stdin.write((line + '\n').encode())
            wm.stdin.flush()
            while True:
                response = reply()
                if response.startswith("{") or response == "ok":
                    return response
        baseline = json.loads(command('state'))
        stack.enter_context(child(broker_binary, '--wm', wm_socket, '--socket', settings, env=env))
        until(settings.exists)
        def query(action='state', value=None):
            with socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET) as ch:
                ch.settimeout(35)
                ch.connect(str(settings))
                ch.send(json.dumps(dict(action=action, value=value)).encode())
                return json.loads(ch.recv(65536))
        for name in ('qingkong', 'liuxia', 'xingye', 'lingtou', 'jingtou'):
            assert query('preset', name)['ok']
            assert query()['result']['active_theme'] == name
        for name in ('origami_sky_bird','porcelain_spirit','light_only','optical_crystal_core'):
            assert query('skin', name)['ok']
            assert query()['result']['skin'] == name
        assert not query('restore', 'missing')['ok']
        ui = stack.enter_context(child(target/'xr-settings', '--wm', wm_socket, '--settings', settings, env=env))
        def state():
            return query()['result']
        def tap(x, y):
            assert ui.poll() is None
            assert command(f'tap :background {x} {y}') == 'ok'
            time.sleep(.15)
        until(lambda: json.loads(command('state'))['peers'] > baseline['peers'])
        # Wait for the first scene transaction, including the physical panel geometry.
        def has_panel():
            msg = subprocess.run([target/'xr-shellctl','--socket',wm_socket,'--request','GetSnapshot'],
                                 capture_output=True,check=True,text=True)
            peers = json.loads(msg.stdout)['payload']['components']
            return any(c.get('endpoint') == 'xr-settings' and c.get('node_count', 0) > 0
                       for c in peers)
        until(has_panel)
        tap(480,155)
        until(lambda: state()['active_theme'] == 'liuxia')
        tap(360,462)
        until(lambda: 'aether.liuxia' in state()['saved'])
        assert query('preset','xingye')['ok']
        assert query('restore','aether.liuxia')['ok']
        assert state()['active_theme'] == 'liuxia'
        tap(480,306)
        until(lambda: state()['skin'] == 'origami_sky_bird')
        tap(792,393)
        until(lambda: not state()['fullscreen_convergence'])
        tap(114,468)
        tap(800, 207 if "power_saver" in state()["controls"] else 135)
        until(lambda: not state()['snapshot_access'])
        assert not query('shell', 'rejected')['ok']
        tap(828,42)
        assert ui.wait(4) == 0
        until(lambda: json.loads(command('state'))['peers'] == baseline['peers'])
        final = json.loads(command('state'))
        assert final['fds'] == baseline['fds']
        print(json.dumps(dict(presets=len(state()['presets']), theme='liuxia', saved=True,
              skins_verified=4, saved_restore=True, skin='origami_sky_bird', fullscreen_convergence=False, snapshot_access=False,
              frontend_exited=True, wm_fd_delta=final['fds']-baseline['fds'],
              wm_peer_delta=final['peers']-baseline['peers'])))

if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('release_dir', type=Path)
    p.add_argument('settingsd', type=Path)
    args = p.parse_args()
    run(args.release_dir.resolve(), args.settingsd.resolve())
