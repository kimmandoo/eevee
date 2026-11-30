#!/usr/bin/env python3
"""Qualify managed runtime downloads and real /browser rendering without user state."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import subprocess
import tempfile
import threading

from session_smoke import Fixture
from workbench_smoke import wait_for


class LocalApp(BaseHTTPRequestHandler):
    def do_GET(self):
        data = b'''<!doctype html><title>Sandbox preview</title><body>
<script>document.body.append('Managed preview ' + (20 + 22))</script>'''
        self.send_response(200)
        self.send_header('Content-Type', 'text/html; charset=utf-8')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *_):
        pass


def run(binary, output):
    with tempfile.TemporaryDirectory(prefix='ev-browser-') as temp:
        f = Fixture(binary, output, Path(temp), (120, 36))
        f.environment.pop('EEVEE_CHROME', None)
        try:
            for options in (['--managed'], []):
                result = subprocess.run([str(binary), '--setup-browser', *options], cwd=f.project,
                    env=f.environment, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=600)
                print(result.stderr, result.stdout, flush=True)
                assert result.returncode == 0 and 'verified rendering' in result.stdout, 'browser setup failed'
                paths = [Path(line.split(': ', 1)[1]).resolve() for line in result.stdout.splitlines()
                         if line.startswith(('Node: ', 'Chromium: '))]
                assert len(paths) == 2 and all(p.is_file() and any(parent.samefile(f.home) for parent in p.parents) for p in paths), paths
                if options:
                    first = [(p, p.stat().st_mtime_ns) for p in paths]
                else:
                    assert first == [(p, p.stat().st_mtime_ns) for p in paths], 'setup replaced a qualified runtime'
                    assert 'Downloading' not in result.stderr, result.stderr
            with ThreadingHTTPServer(('127.0.0.1', 0), LocalApp) as server:
                thread = threading.Thread(target=server.serve_forever, daemon=True)
                thread.start()
                try:
                    s = f.launch('managed-preview', '--images', 'cells')
                    s.paste('Before suffix'); s.send('\x1b[D' * 6)
                    s.command('browser http://127.0.0.1:%d/' % server.server_port); s.send('\r')
                    wait_for(s, 'Managed preview 42', timeout=40)
                    wait_for(s, 'Preview'); s.capture('rendered-local-javascript')
                    s.send('\x1b'); s.paste('return '); f.quit()
                    draft = f.draft()
                    assert (draft['text'], draft['cursor']) == ('Before return suffix', len('Before return ')), draft
                    assert not any(f.state()['effects'].values()), 'unexpected provider or command dispatch'
                finally:
                    server.shutdown(); thread.join(timeout=5)
        finally:
            f.close()
    print('Managed setup, repeat reuse, actual JS preview and draft restoration passed.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    run(args.binary.resolve(), args.output.resolve())
