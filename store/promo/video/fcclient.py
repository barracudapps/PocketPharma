"""Minimal client for the headless FilmCraft engine (`filmcraft-cli mcp`, JSON-RPC over stdio).

`filmcraft-cli run` executes a whole script at once; the edit needs the ids each command returns
(clips, items, sequences), so it drives the engine interactively through its MCP server and logs
every command it sends: the log is a `filmcraft-cli run` script that replays the edit.
"""
import json
import subprocess


class FilmCraftError(RuntimeError):
    pass


class FilmCraft:
    def __init__(self, log_path=None, base=None):
        self.base = str(base).rstrip('/') + '/' if base else None
        self.p = subprocess.Popen(['filmcraft-cli', 'mcp'], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  text=True, bufsize=1)
        self.n = 0
        self.log = open(log_path, 'w') if log_path else None
        self._rpc('initialize', {'protocolVersion': '2024-11-05', 'capabilities': {},
                                 'clientInfo': {'name': 'pocketpharma-video', 'version': '1'}})
        self._send({'jsonrpc': '2.0', 'method': 'notifications/initialized'})

    def _send(self, msg):
        self.p.stdin.write(json.dumps(msg, ensure_ascii=False) + '\n')
        self.p.stdin.flush()

    def _rpc(self, method, params):
        self.n += 1
        self._send({'jsonrpc': '2.0', 'id': self.n, 'method': method, 'params': params})
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise FilmCraftError('filmcraft-cli mcp exited')
            msg = json.loads(line)
            if msg.get('id') == self.n:
                if 'error' in msg:
                    raise FilmCraftError(msg['error'])
                return msg['result']

    def tool(self, name, **args):
        res = self._rpc('tools/call', {'name': name, 'arguments': args})
        text = ''.join(c.get('text', '') for c in res.get('content', []) if c.get('type') == 'text')
        if res.get('isError'):
            raise FilmCraftError(f'{name} {json.dumps(args, ensure_ascii=False)[:400]}: {text[:1500]}')
        try:
            return json.loads(text)
        except ValueError:
            return text

    def __call__(self, cmd, **params):
        """Runs one engine command and returns its result."""
        if self.log:
            line = json.dumps({'id': cmd, 'params': params}, ensure_ascii=False)
            if self.base:  # paths relative to the folder the replay runs from
                line = line.replace(self.base, '')
            self.log.write(line + '\n')
        return self.tool('command_run', id=cmd, params=params)

    def close(self):
        if self.log:
            self.log.close()
        self.p.stdin.close()
        self.p.wait(timeout=60)
