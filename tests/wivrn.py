#!/usr/bin/python3
"""Drive the spatial settings applet against a private WiVRn 26.9 D-Bus service."""
import contextlib
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

from desktop import child, until

SERVICE = 'io.github.wivrn.Server'
PROPS = 'org.freedesktop.DBus.Properties'
OBJECT = '/io/github/wivrn/Server'


class Receiver(dbus.service.Object):
    def __init__(self, bus):
        super().__init__(bus, OBJECT)
        self.config = {'encoder': [{'encoder': 'vaapi'}, {'device': 'gpu'}, {'codec': 'h264'}],
                       'application': ['desktop']}
        self.props = {
            'HeadsetConnected': dbus.Boolean(True), 'SystemName': 'Test headset',
            'Bitrate': dbus.UInt32(38000000), 'PairingEnabled': dbus.Boolean(False), 'Pin': '',
            'SupportedCodecs': dbus.Array(['h264', 'h265'], signature='s'),
            'KnownKeys': dbus.Array([('Test headset', 'fixture-key', dbus.Int64(0))], signature='(ssx)'),
            'ClientTab': '',
        }

    @dbus.service.method(PROPS, in_signature='s', out_signature='a{sv}')
    def GetAll(self, interface):
        assert interface == SERVICE
        return {**self.props, 'JsonConfiguration': json.dumps(self.config)}

    @dbus.service.method(PROPS, in_signature='ss', out_signature='v')
    def Get(self, interface, name):
        return self.GetAll(interface)[name]

    @dbus.service.method(PROPS, in_signature='ssv')
    def Set(self, interface, name, value):
        assert interface == SERVICE and name == 'JsonConfiguration'
        self.config = json.loads(value)

    @dbus.service.method(SERVICE, in_signature='i', out_signature='s')
    def EnablePairing(self, timeout):
        assert timeout == 120
        self.props.update(PairingEnabled=dbus.Boolean(True), Pin='123456')
        return self.props['Pin']

    @dbus.service.method(SERVICE)
    def DisablePairing(self):
        self.props.update(PairingEnabled=dbus.Boolean(False), Pin='')

    @dbus.service.method(SERVICE, in_signature='s')
    def SetClientTab(self, tab):
        assert tab == 'settings'
        self.props['ClientTab'] = tab

    @dbus.service.method('org.openkylin.TestReceiver', in_signature='u')
    def ReportClientBitrate(self, rate):
        self.props['Bitrate'] = dbus.UInt32(rate)

    @dbus.service.method(SERVICE, in_signature='s')
    def RevokeKey(self, key):
        assert key == 'fixture-key'
        self.props['KnownKeys'] = dbus.Array([], signature='(ssx)')

    @dbus.service.method(SERVICE)
    def Disconnect(self):
        self.props['HeadsetConnected'] = dbus.Boolean(False)


def exercise(target, broker_binary):
    with tempfile.TemporaryDirectory() as tmp, contextlib.ExitStack() as stack:
        root = Path(tmp)
        wm_socket, settings = root/'wm.sock', root/'settings.sock'
        env = {**os.environ, 'XDG_RUNTIME_DIR': tmp, 'XDG_DATA_HOME': str(root/'data'),
               'PATH': str(target) + ':' + os.environ['PATH']}
        service = stack.enter_context(child(sys.executable, __file__, '--receiver', env=env,
                                           stdout=subprocess.PIPE, text=True))
        assert service.stdout.readline().strip() == 'ready'
        wm = stack.enter_context(child(target/'examples/cognitive_fixture', wm_socket, env=env,
                                       stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True))
        def wait_reply(expected):
            for line in wm.stdout:
                if line.strip() == expected:
                    return
            raise RuntimeError('WM exited before ' + expected)
        wait_reply('ready')
        stack.enter_context(child(broker_binary, '--wm', wm_socket, '--socket', settings,
                                  '--wivrn-bus', env['DBUS_SESSION_BUS_ADDRESS'], env=env))
        until(settings.exists)

        def query(action='state', value=None):
            with socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET) as peer:
                peer.settimeout(5)
                peer.connect(str(settings))
                peer.send(json.dumps(dict(action=action, value=value)).encode())
                return json.loads(peer.recv(65536))

        initial = query()['result']
        assert 'controllers' not in initial and 'brightness' not in initial['levels']
        assert not {'double_tap', 'passthrough'} & initial['controls'].keys()
        assert not query('controller_startup')['ok'] and not query('pair', 'left')['ok']
        assert initial['wivrn']['headset'] == 'Test headset'
        assert initial['wivrn']['bitrate_bps'] == 38000000
        ui = stack.enter_context(child(target/'xr-settings', '--controllers', '--wm', wm_socket,
                                       '--settings', settings, env=env))
        def panel():
            packet = subprocess.check_output([target/'xr-shellctl', '--socket', wm_socket,
                                              '--request', 'GetSnapshot'], env=env)
            return any(c.get('endpoint') == 'xr-settings' and c.get('node_count', 0) > 0
                       for c in json.loads(packet)['payload']['components'])
        until(panel)
        def tap(target_id):
            assert ui.poll() is None
            wm.stdin.write(f'click :{target_id}\n')
            wm.stdin.flush()
            wait_reply('ok')
            time.sleep(.18)
        def state():
            return query('wivrn')['result']
        tap('pair')
        until(lambda: state()['pin'] == '123456')
        tap('pair')
        until(lambda: state()['pin'] is None)
        tap('codec-h265')
        until(lambda: state()['codec'] == 'h265')
        actual = dbus.Interface(dbus.SessionBus().get_object(SERVICE, OBJECT), PROPS)
        config = json.loads(actual.Get(SERVICE, 'JsonConfiguration'))
        assert config == {'application':['desktop'], 'encoder': [
            {'encoder':'vaapi','codec':'h265'}, {'device':'gpu','codec':'h265'}, {'codec':'h264'}]}
        tap('codec-auto')
        until(lambda: state()['codec'] == 'auto')
        tap('bitrate-settings')
        until(lambda: actual.Get(SERVICE, 'ClientTab') == 'settings')
        assert state()['bitrate_bps'] == 38000000
        client = dbus.Interface(dbus.SessionBus().get_object(SERVICE, OBJECT), 'org.openkylin.TestReceiver')
        client.ReportClientBitrate(52000000)
        until(lambda: state()['bitrate_bps'] == 52000000)
        assert not query('wivrn_bitrate', 123)['ok']
        tap('page-next')
        tap('revoke-0')
        until(lambda: state()['paired'] == [])
        tap('page-prev')
        tap('disconnect')
        until(lambda: not state()['connected'])
        assert state()['bitrate_bps'] is None
        tap('close')
        assert ui.wait(timeout=4) == 0
        print('WiVRn private bus: PIN enable/cancel, stereo codec/auto, client bitrate 38 -> 52 Mb/s, revoke, disconnect, local controls hidden: PASS')


if __name__ == '__main__':
    if sys.argv[1:] == ['--receiver']:
        DBusGMainLoop(set_as_default=True)
        bus = dbus.SessionBus()
        receiver = Receiver(bus)
        name = dbus.service.BusName(SERVICE, bus)
        print('ready', flush=True)
        GLib.MainLoop().run()
    else:
        exercise(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
