import socketserver
import threading


def handle_line(line):
    cmd, _, text = line.partition(" ")
    if cmd == "ECHO":
        return text
    if cmd == "UPPER":
        return text.upper()
    if cmd == "REV":
        return text[::-1]
    if cmd == "COUNT":
        return str(len(text.split()))
    return "ERR unknown command"


class _Handler(socketserver.StreamRequestHandler):
    def handle(self):
        for raw in self.rfile:
            line = raw.decode("utf-8").rstrip("\n").rstrip("\r")
            if line == "QUIT":
                self.wfile.write(b"BYE\n")
                self.wfile.flush()
                return
            self.wfile.write((handle_line(line) + "\n").encode("utf-8"))
            self.wfile.flush()


class _Server(socketserver.ThreadingTCPServer):
    daemon_threads = True
    allow_reuse_address = True


def start_server(port=0):
    srv = _Server(("127.0.0.1", port), _Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()

    def stop():
        srv.shutdown()
        srv.server_close()

    return srv.server_address[1], stop
