#!/usr/bin/python3
"""Exercise actual spatial controls via the WM fixture's private simulated seat."""
import argparse
import contextlib
import json
import os
import platform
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
        (base / 'xr').mkdir()
        (base / 'xr/environments').symlink_to(Path(__file__).resolve().parents[2] / 'xr-environments/environments')
        env = {**os.environ, 'XDG_RUNTIME_DIR': tmp, 'XDG_DATA_DIRS': tmp + ':/usr/share', 'XDG_DATA_HOME': str(base/'data'), 'XDG_CONFIG_HOME': str(base/'config'),
               'PATH': str(target) + os.pathsep + os.environ['PATH']}
        env.update(XDG_CACHE_HOME=str(base/'cache'),GSETTINGS_BACKEND='memory',
                   DBUS_SESSION_BUS_ADDRESS='unix:path='+str(base/'absent-bus'))
        entries = base/'data/applications'
        entries.mkdir(parents=True)
        app_id = 'example-settings.desktop'
        (entries/app_id).write_text('[Desktop Entry]\nType=Application\nName=000 Settings Test\n'
                                   'Exec=/usr/bin/true %U\nMimeType=application/pdf;\n')
        subprocess.run(['update-desktop-database', entries], check=True)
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
        def tap(target_id):
            assert ui.poll() is None
            assert command(f'click :{target_id}') == 'ok'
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
        facts = query('overview')['result']
        assert facts['arch'] == os.uname().machine and os.uname().release.startswith(facts['kernel'])
        assert facts['distribution_version'] == platform.freedesktop_os_release()['VERSION_ID']
        memory = next(int(line.split()[1])*1024 for line in Path('/proc/meminfo').read_text().splitlines()
                      if line.startswith('MemTotal:'))
        assert facts['memory'] == memory
        fs = os.statvfs(Path.home())
        assert facts['storage']['total'] == fs.f_frsize * fs.f_blocks
        assert query('versions')['ok']
        assert not query('preferences', {'size':'invalid'})['ok']
        assert not query('preferences', {'start':True,'id':'../app.desktop'})['ok']
        assert not query('applications', {'id':app_id,'type':'web','set':True})['ok']
        # The same large frame must fit the narrow viewport and keep outer
        # controls reachable. Aim through the WM at the actual scene nodes.
        for view in ('narrow', 'wide'):
            assert command(view) == 'ok'
            tap('system-card')
            tap('about-13')
            tap('settings-back')
            tap('settings-back')
        tap('system-card')  # About, components, hardware and nested Back
        tap('about-14')
        tap('settings-back')
        tap('about-13')
        tap('settings-back')
        tap('settings-back')
        tap('storage-card')
        tap('scan')
        until(lambda: 'totals' in query('storage','poll').get('result',{}))
        tap('settings-back')
        tap('shortcut-1')
        assert query('applications',{})['result']['items'][0]['id'] == app_id
        tap('row-0')
        tap('setting-startup-switch')
        until(lambda: app_id in query('preferences')['result']['startup'])
        tap('setting-startup-switch')
        until(lambda: not query('preferences')['result']['startup'])
        tap('tab-10')
        tap('row-1')
        tap('row-4')
        tap('row-0')
        until(lambda: query('applications',{'type':'pdf'})['result']['items'][0]['selected'])
        tap('tab-7')
        tap('shortcut-0')
        tap('preview-2')
        until(lambda: query('preferences')['result']['size'] == 'large')
        tap('preview-1')
        until(lambda: query('preferences')['result']['size'] == 'standard')
        tap('mode-1')
        until(lambda: state()['taskbar'] == 'follow')
        tap('mode-0')
        until(lambda: state()['taskbar'] == 'fixed')
        def manage(section, **args):
            return query('management', {'section':section,**args})['result']
        notices = manage('notifications')
        if isinstance(notices.get('banners'), bool):
            tap('tab-3')
            tap('notifications')
            tap('row-0')
            until(lambda: manage('notifications')['banners'] != notices['banners'])
            tap('row-0')
            until(lambda: manage('notifications') == notices)
        assert not query('management',{'section':'experience','field':'zone','value':'../../etc'})['ok']
        tap('tab-8')
        tap('row-2')
        tap('font-2')
        until(lambda:manage('experience')['font']=='large')
        tap('distance-0')
        until(lambda:manage('experience')['distance']=='near')
        tap('distance-1')
        tap('motion-1')
        until(lambda:manage('experience')['motion']=='reduced')
        tap('settings-back')
        tap('row-3')
        tap('shortcuts-2')
        until(lambda:manage('experience')['shortcut']=='system')
        tap('tab-7')
        tap('shortcut-2')
        tap('clock-1')
        until(lambda:manage('experience')['clock']=='12h')
        tap('row-0')
        tap('row-2')
        until(lambda:manage('experience')['zone']=='UTC')
        tap('tab-11')
        tap('row-7')
        tap('reset-0')
        tap('confirm-0')
        assert manage('experience')['font']=='large'
        tap('reset-0')
        tap('confirm-1')
        until(lambda:manage('experience')['shortcut']=='work')
        assert manage('experience')['zone']=='system'
        tap('tab-8')
        tap('row-0')
        tap('theme-liuxia')
        until(lambda: state()['active_theme'] == 'liuxia')
        tap('save')
        until(lambda: 'aether.liuxia' in state()['saved'])
        assert query('preset','xingye')['ok']
        assert query('restore','aether.liuxia')['ok']
        assert state()['active_theme'] == 'liuxia'
        tap('skin-1')
        until(lambda: state()['skin'] == 'origami_sky_bird')
        tap('setting-convergence-switch')
        until(lambda: not state()['fullscreen_convergence'])
        tap('tab-10')
        tap('row-2')
        tap('setting-snapshot_access-switch')
        until(lambda: not state()['snapshot_access'])
        assert not query('shell', 'rejected')['ok']
        tap('tab-7')
        tap('shortcut-2')
        tap('z-provider-1')
        tap('z-model')
        tap('z-save')
        assistant = query('zhiwei', {'op':'status'})['result']
        assert assistant['provider'] == 'openai' and assistant['model'] == 'gpt-4.1'
        tap('z-scope')
        tap('z-model')
        tap('z-save')
        active = query('zhiwei', {'op':'status'})['result']
        assert active['scope'] == 'session' and active['model'] == 'gpt-5-mini'
        assert active['default']['model'] == 'gpt-4.1'
        tap('z-check')
        until(lambda: query('zhiwei', {'op':'status'})['result']['runtime']['status'] != 'idle')
        # Route a real spatial keyboard tap through the isolated system UI.
        with child('dbus-daemon', '--session', '--nofork', '--print-address=1', env=env, stdout=subprocess.PIPE, text=True) as bus:
            isolated = dict(env, DBUS_SESSION_BUS_ADDRESS=bus.stdout.readline().strip(),
                            XR_SYSTEM_UI_ISOLATED_BUS='1', DBUS_SYSTEM_BUS_ADDRESS='unix:path='+tmp+'/no-system')
            with child(target/'xr-system-ui', 'run', '--socket', wm_socket,
                       '--isolated-notifications', '--start-collapsed', env=isolated) as keyboard:
                until(lambda: json.loads(command('state'))['peers'] >= baseline['peers'] + 2)
                time.sleep(.4)
                tap('entry')
                time.sleep(.35)
                assert keyboard.poll() is None
                assert command('tap :keyboard-panel-background 185 230') == 'ok'
                time.sleep(.2)
                tap('z-save')
                encrypted = base / 'config/credstore.encrypted/openai.key'
                until(encrypted.is_file)
                assert subprocess.check_output(['systemd-creds','--user','--name=openai.key',
                                                'decrypt',str(encrypted),'-']) == b'a'
                tap('z-clear')
                tap('confirm-accept')
                until(lambda: not encrypted.exists())
        tap('close')
        assert ui.wait(4) == 0
        until(lambda: json.loads(command('state'))['peers'] == baseline['peers'])
        final = json.loads(command('state'))
        assert final['fds'] == baseline['fds']
        print(json.dumps(dict(system_readback=True, layout=True, apps=True, defaults=True, presets=len(state()['presets']), theme='liuxia', saved=True,
              skins_verified=4, saved_restore=True, skin='origami_sky_bird', fullscreen_convergence=False, snapshot_access=False,
              spatial_key_entry=True, credential_deleted=True, frontend_exited=True, wm_fd_delta=final['fds']-baseline['fds'],
              wm_peer_delta=final['peers']-baseline['peers'])))

if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('release_dir', type=Path)
    p.add_argument('settingsd', type=Path)
    args = p.parse_args()
    run(args.release_dir.resolve(), args.settingsd.resolve())
