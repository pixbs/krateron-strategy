# python -I serve.py: the page on http://127.0.0.1:8812/source/races/squads/page/; what it posts to look/<name>.png or figure.json here is saved
import http.server, os, re
http.server.ThreadingHTTPServer.request_queue_size = 64      # the page asks for 20 files at once
class H(http.server.SimpleHTTPRequestHandler):
    def do_POST(self):
        name = self.path.lstrip('/')
        if not re.fullmatch(r'source/races/squads/(look/[a-z0-9-]+\.png|figure\.json)', name): self.send_error(403); return
        with open(name, 'wb') as f: f.write(self.rfile.read(int(self.headers['Content-Length'])))
        self.send_response(204); self.end_headers()
# the root is `art`: the page takes the planet from art/planet-js
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..')); http.server.ThreadingHTTPServer(('127.0.0.1', 8812), H).serve_forever()
