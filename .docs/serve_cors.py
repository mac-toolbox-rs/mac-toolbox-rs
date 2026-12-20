"""`mkdocs serve` only: the headers the Run buttons need from the docs' server.

- `Access-Control-Allow-Origin: *`, as GitHub Pages sends: the emulator's page
  (another origin: our Infinite Mac at 127.0.0.1:3127) reads the example disks in
  docs/run/ with fetch. MkDocs' development server sends no CORS headers. It does not
  answer byte ranges either, so the emulator downloads a whole disk (800K).
- `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy:
  credentialless`: they make the page cross-origin isolated, so the emulator in its
  frame (`allow="cross-origin-isolated"`) has SharedArrayBuffer. Without it Infinite
  Mac falls back to a service worker for the screen and input, which the dev server's
  worker could not provide here (the frame stayed black). `credentialless` lets the
  page keep loading fonts and images from other sites. GitHub Pages cannot send these
  two headers; see playground/README.md.

`mkdocs build` is not affected.
"""

HEADERS = [
    ("Access-Control-Allow-Origin", "*"),
    ("Cross-Origin-Resource-Policy", "cross-origin"),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("Cross-Origin-Embedder-Policy", "credentialless"),
]


def on_serve(server, config, builder):
    serve = server._serve_request

    def serve_with_headers(environ, start_response):
        def start(status, headers, exc_info=None):
            return start_response(status, headers + HEADERS, exc_info)

        return serve(environ, start)

    server._serve_request = serve_with_headers
    return server
